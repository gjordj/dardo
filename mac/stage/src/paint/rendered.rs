//! Layers as the screen shows them, without a screen: Core Animation itself paints them into
//! memory. Core Graphics, which makes the other pictures, knows nothing of what turns in depth
//! or moves by itself.

use std::ffi::c_void;
use std::ptr::{NonNull, null_mut};

use dardo_system::Rect;
use objc2::encode::{Encode, Encoding, RefEncode};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, class, msg_send};
use objc2_app_kit::NSBitmapImageRep;
use objc2_core_foundation::CGPoint;
use objc2_core_graphics::{CGBitmapContextGetBytesPerRow, CGBitmapContextGetData, CGColorSpace, kCGColorSpaceSRGB};
use objc2_foundation::{NSData, NSDictionary, NSString};
use objc2_quartz_core::{CACurrentMediaTime, CALayer, CAMediaTiming, CATransaction};

use super::bitmap::bitmap;
use super::picture::png;
use super::place::{grown, rect};
use crate::geometry::Size;

#[link(name = "Metal", kind = "framework")]
unsafe extern "C" {
    fn MTLCreateSystemDefaultDevice() -> *mut AnyObject;
}

#[link(name = "QuartzCore", kind = "framework")]
unsafe extern "C" {
    static kCARendererColorSpace: &'static NSString;
    static kCARendererMetalCommandQueue: &'static NSString;
}

/// Blue, green, red and how much is covered, a byte each. Then what a picture is for, and who
/// can read it: Metal paints on it, and so does this program.
const PIXELS: usize = 80;
const PAINTED: usize = 0x5;
const SHARED: usize = 0;

/// A part of a picture, as Metal takes it.
#[repr(C)]
struct Region {
    from: [usize; 3],
    size: [usize; 3],
}

const THREE: [Encoding; 3] = [usize::ENCODING; 3];

// SAFETY: this is how Metal lays it out.
unsafe impl Encode for Region {
    const ENCODING: Encoding = Encoding::Struct("?", &[Encoding::Struct("?", &THREE), Encoding::Struct("?", &THREE)]);
}

/// A sheet that is painted again and again, on a clock of its own.
pub(crate) struct Sheet {
    root: Retained<CALayer>,
    /// The lowest of all.
    under: Retained<CALayer>,
    renderer: Retained<AnyObject>,
    queue: Retained<AnyObject>,
    texture: Retained<AnyObject>,
    size: Size,
    scale: f64,
}

impl Sheet {
    /// `layer` lies on it, from its lower left corner.
    pub fn new(layer: &CALayer, size: Size, scale: f64) -> Sheet {
        let [wide, high] = [size.w, size.h].map(|points| (points * scale).round() as usize);
        let root = CALayer::layer();
        root.setAnchorPoint(CGPoint::new(0.0, 0.0));
        root.setFrame(rect(size.at(0.0, 0.0)));
        root.setAffineTransform(grown(scale));
        // It goes on only when it is told to.
        root.setSpeed(0.0);
        let under = CALayer::layer();
        under.setFrame(rect(size.at(0.0, 0.0)));
        layer.insertSublayer_atIndex(&under, 0);
        root.addSublayer(layer);
        // SAFETY: these are the documented calls of Metal and of a renderer of Core Animation,
        // with what they take. The texture and the queue live as long as this does.
        unsafe {
            let device = Retained::from_raw(MTLCreateSystemDefaultDevice()).expect("this Mac has no Metal");
            let queue: Retained<AnyObject> = msg_send![&*device, newCommandQueue];
            let about: Retained<AnyObject> = msg_send![
                class!(MTLTextureDescriptor),
                texture2DDescriptorWithPixelFormat: PIXELS,
                width: wide,
                height: high,
                mipmapped: false
            ];
            let _: () = msg_send![&*about, setUsage: PAINTED];
            let _: () = msg_send![&*about, setStorageMode: SHARED];
            let texture: Retained<AnyObject> = msg_send![&*device, newTextureWithDescriptor: &*about];
            let space = CGColorSpace::with_name(Some(kCGColorSpaceSRGB)).expect("every Mac has sRGB");
            let space: &AnyObject = (*space).as_ref();
            let how: Retained<NSDictionary<NSString, AnyObject>> = NSDictionary::from_slices(
                &[kCARendererColorSpace, kCARendererMetalCommandQueue],
                &[space, &*queue],
            );
            let renderer: Retained<AnyObject> =
                msg_send![class!(CARenderer), rendererWithMTLTexture: &*texture, options: &*how];
            let _: () = msg_send![&*renderer, setLayer: &*root];
            let _: () = msg_send![&*renderer, setBounds: rect(Rect::new(0.0, 0.0, wide as f64, high as f64))];
            Sheet {
                root,
                under,
                renderer,
                queue,
                texture,
                size,
                scale,
            }
        }
    }

    /// A picture file under all of it.
    pub fn lies_on(&self, file: &[u8]) {
        let read = NSBitmapImageRep::initWithData(NSBitmapImageRep::alloc(), &NSData::with_bytes(file));
        let image = read.and_then(|read| read.CGImage()).expect("this is no picture");
        let image: &AnyObject = (*image).as_ref();
        // SAFETY: an image can be the contents of a layer.
        unsafe { self.under.setContents(Some(image)) };
    }

    /// So many seconds have passed: what moves by itself begins from there.
    pub fn passed(&self, seconds: f64) {
        self.root.setTimeOffset(seconds);
        CATransaction::flush();
    }

    /// The bytes of a PNG.
    pub fn picture(&self) -> Vec<u8> {
        CATransaction::flush();
        let [wide, high] = [self.size.w, self.size.h].map(|points| (points * self.scale).round() as usize);
        let all = rect(Rect::new(0.0, 0.0, wide as f64, high as f64));
        // SAFETY: as above. The memory is that of the bitmap, which is as large as the texture.
        unsafe {
            let none: *mut Stamp = null_mut();
            let _: () = msg_send![&*self.renderer, beginFrameAtTime: CACurrentMediaTime(), timeStamp: none];
            let _: () = msg_send![&*self.renderer, addUpdateRect: all];
            let _: () = msg_send![&*self.renderer, render];
            let _: () = msg_send![&*self.renderer, endFrame];
            let last: Retained<AnyObject> = msg_send![&*self.queue, commandBuffer];
            let _: () = msg_send![&*last, commit];
            let _: () = msg_send![&*last, waitUntilCompleted];

            // Its first row is the lowest one, and that of a bitmap the highest.
            let context = bitmap(self.size, self.scale);
            let row = CGBitmapContextGetBytesPerRow(Some(&context));
            let data = CGBitmapContextGetData(Some(&context)).cast::<u8>();
            for y in 0..high {
                let region = Region {
                    from: [0, high - 1 - y, 0],
                    size: [wide, 1, 1],
                };
                let to: NonNull<c_void> = NonNull::new(data.add(y * row)).expect("no memory for a picture").cast();
                let _: () = msg_send![
                    &*self.texture,
                    getBytes: to,
                    bytesPerRow: row,
                    fromRegion: region,
                    mipmapLevel: 0_usize
                ];
            }
            png(&context)
        }
    }
}

/// A time stamp of Core Video. None is ever made: it is only where a renderer asks for one.
enum Stamp {}

const SMPTE: Encoding = Encoding::Struct(
    "CVSMPTETime",
    &[
        Encoding::Short,
        Encoding::Short,
        Encoding::UInt,
        Encoding::UInt,
        Encoding::UInt,
        Encoding::Short,
        Encoding::Short,
        Encoding::Short,
        Encoding::Short,
    ],
);

// SAFETY: this is how Core Video lays it out.
unsafe impl RefEncode for Stamp {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct(
        "?",
        &[
            Encoding::UInt,
            Encoding::Int,
            Encoding::LongLong,
            Encoding::ULongLong,
            Encoding::Double,
            Encoding::LongLong,
            SMPTE,
            Encoding::ULongLong,
            Encoding::ULongLong,
        ],
    ));
}
