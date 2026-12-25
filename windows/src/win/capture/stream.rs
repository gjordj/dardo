//! One open capture of Windows.Graphics.Capture, and its pixels off the graphics
//! card (a D3D11 staging texture).

use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use dardo_picture::Picture;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{
    Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
    D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING, D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext,
    ID3D11Multithread, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::core::{IInspectable, Interface};

use super::err;
use crate::frame;

const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;

const FIRST_FRAME_WAIT: Duration = Duration::from_secs(2);

/// One is read, one waits to be, and Windows writes the next one into the third.
const BUFFERS: i32 = 3;

pub(super) struct D3d {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    winrt: IDirect3DDevice,
}

impl D3d {
    pub(super) fn new() -> Result<D3d, String> {
        let mut device: Option<ID3D11Device> = None;
        let mut context: Option<ID3D11DeviceContext> = None;
        // SAFETY: out pointers are valid for the call.
        unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
        }
        .map_err(err("D3D11 device"))?;
        let device = device.ok_or("capture: no D3D11 device")?;
        let context = context.ok_or("capture: no D3D11 context")?;
        // The frame pools are free-threaded: Windows uses this device from its
        // capture thread while ours copies and maps on the immediate context.
        // The immediate context is not thread-safe on its own.
        let guard: ID3D11Multithread = context.cast().map_err(err("D3D11 multithread"))?;
        // SAFETY: a valid context; the call only sets a flag.
        let _ = unsafe { guard.SetMultithreadProtected(true) };
        let dxgi: IDXGIDevice = device.cast().map_err(err("DXGI device"))?;
        // SAFETY: a valid DXGI device.
        let winrt: IDirect3DDevice = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi) }
            .and_then(|i| i.cast())
            .map_err(err("WinRT device"))?;
        Ok(D3d { device, context, winrt })
    }

    fn read(&self, texture: &ID3D11Texture2D, size: SizeInt32) -> Result<Picture, String> {
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: valid out pointer; the staging texture is created, copied,
        // mapped and unmapped on this thread, and read only while mapped.
        unsafe {
            texture.GetDesc(&mut desc);
            desc.Usage = D3D11_USAGE_STAGING;
            desc.BindFlags = 0;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            desc.MiscFlags = 0;
            let mut staging: Option<ID3D11Texture2D> = None;
            self.device
                .CreateTexture2D(&desc, None, Some(&mut staging))
                .map_err(err("staging texture"))?;
            let staging = staging.ok_or("capture: no staging texture")?;
            self.context.CopyResource(&staging, texture);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .map_err(err("map"))?;
            let w = (size.Width.max(1) as u32).min(desc.Width) as usize;
            let h = (size.Height.max(1) as u32).min(desc.Height) as usize;
            let pitch = mapped.RowPitch as usize;
            // D3D11 guarantees `pitch` bytes per row except the last, which
            // may end right after its pixels: never claim more than that.
            let length = match mapped.pData.is_null() {
                true => 0,
                false => pitch * h.saturating_sub(1) + pitch.min(w * 4),
            };
            let rows = match length {
                0 => &[],
                _ => std::slice::from_raw_parts(mapped.pData as *const u8, length),
            };
            let picture = Picture::from_rows(w, h, pitch, rows, |[blue, green, red, _]| [*red, *green, *blue]);
            self.context.Unmap(&staging, 0);
            picture.map_err(|why| format!("capture: {why}"))
        }
    }
}

/// The newest frame that nobody has read yet. Once all buffers are full Windows
/// sends no more: where something moves, a look would show what was there right
/// after the look before. So each frame is taken when it comes.
#[derive(Default)]
struct Newest(Mutex<Option<Direct3D11CaptureFrame>>);

impl Newest {
    /// Takes what has come. In one go, or an older one could end up as the newest.
    fn keep(&self, pool: &Direct3D11CaptureFramePool) {
        let mut newest = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        while let Ok(next) = pool.TryGetNextFrame() {
            // A minimized or mid-resize window sends an empty frame, and what it
            // showed before is still the last that there is to see.
            let has_pixels = |size: SizeInt32| frame::has_pixels(size.Width, size.Height);
            let over = match next.ContentSize().is_ok_and(has_pixels) {
                true => newest.replace(next),
                false => Some(next),
            };
            // Its buffer is free then.
            if let Some(over) = over {
                let _ = over.Close();
            }
        }
    }

    fn take(&self, pool: &Direct3D11CaptureFramePool) -> Option<Direct3D11CaptureFrame> {
        self.keep(pool);
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

/// One open capture: an item (monitor or window), its frame pool and session,
/// and the last frame (Windows only sends a frame when something changed).
pub(super) struct Stream {
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    newest: Arc<Newest>,
    /// Of the handler that keeps it.
    arrivals: i64,
    size: SizeInt32,
    last: Option<Picture>,
}

impl Stream {
    pub(super) fn open(d3d: &D3d, item: GraphicsCaptureItem) -> Result<Stream, String> {
        let size = item.Size().map_err(err("item size"))?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&d3d.winrt, FORMAT, BUFFERS, size)
            .map_err(err("frame pool"))?;
        let newest = Arc::<Newest>::default();
        let keeps = newest.clone();
        let arrived = TypedEventHandler::<Direct3D11CaptureFramePool, IInspectable>::new(move |pool, _| {
            keeps.keep(pool.ok()?);
            Ok(())
        });
        let arrivals = pool.FrameArrived(&arrived).map_err(err("frames"))?;
        let session = pool.CreateCaptureSession(&item).map_err(err("session"))?;
        session.StartCapture().map_err(err("start"))?;
        Ok(Stream {
            pool,
            session,
            newest,
            arrivals,
            size,
            last: None,
        })
    }

    /// What is there now. Waits for the first frame; later, an unchanged screen
    /// reuses the previous one.
    pub(super) fn latest(&mut self, d3d: &D3d) -> Result<&Picture, String> {
        let deadline = Instant::now()
            + if self.last.is_none() {
                FIRST_FRAME_WAIT
            } else {
                Duration::ZERO
            };
        loop {
            if let Some(newest) = self.newest.take(&self.pool) {
                self.read(d3d, &newest)?;
            }
            if self.last.is_some() || Instant::now() >= deadline {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        self.last
            .as_ref()
            .ok_or_else(|| "capture: Windows.Graphics.Capture sent no frame".into())
    }

    fn read(&mut self, d3d: &D3d, frame: &Direct3D11CaptureFrame) -> Result<(), String> {
        let content = frame.ContentSize().map_err(err("content size"))?;
        let surface = frame.Surface().map_err(err("surface"))?;
        let access: IDirect3DDxgiInterfaceAccess = surface.cast().map_err(err("surface access"))?;
        // SAFETY: the surface wraps a D3D11 texture on our device.
        let texture: ID3D11Texture2D = unsafe { access.GetInterface() }.map_err(err("texture"))?;
        let picture = d3d.read(&texture, content);
        let _ = frame.Close();
        if content.Width != self.size.Width || content.Height != self.size.Height {
            // The window or monitor changed size: new buffers for the next frames.
            self.pool
                .Recreate(&d3d.winrt, FORMAT, BUFFERS, content)
                .map_err(err("recreate"))?;
            self.size = content;
        }
        self.last = Some(picture?);
        Ok(())
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        let _ = self.pool.RemoveFrameArrived(self.arrivals);
        let _ = self.session.Close();
        if let Some(unread) = self.newest.take(&self.pool) {
            let _ = unread.Close();
        }
        let _ = self.pool.Close();
    }
}
