//! Pictures of the stream that the user picked in the compositor's dialog.

use std::sync::Arc;

use dardo_console::backend::{Capture, Frame};
use dardo_console::canvas::Canvas;
use dardo_console::privacy::{CapturePlan, TargetBinding, WindowInfo};

use crate::pixels::PixelFormat;
use crate::portal::{self, Stream};

/// A frame as PipeWire delivers it.
#[derive(Debug)]
pub struct RawFrame {
    pub width: u32,
    pub height: u32,
    pub stride: usize,
    pub format: PixelFormat,
    pub data: Vec<u8>,
}

pub trait FrameSource {
    /// The last one that came.
    fn latest(&self) -> Option<Arc<RawFrame>>;
    /// Why no other one comes.
    fn ended(&self) -> Option<String>;
}

/// Capture over a portal stream.
pub struct PortalCapture {
    stream: Stream,
    frames: Box<dyn FrameSource>,
    /// Private mode: the app instance the user picked the window for.
    target: Option<TargetBinding>,
}

impl PortalCapture {
    pub fn new(stream: Stream, frames: Box<dyn FrameSource>, target: Option<TargetBinding>) -> Self {
        PortalCapture { stream, frames, target }
    }

    fn frame_size(&self) -> Option<[u32; 2]> {
        self.frames.latest().map(|f| [f.width, f.height])
    }

    fn bounds(&self) -> Option<[f64; 4]> {
        let b = self.stream.bounds(self.frame_size())?;
        // A window stream is its own display: origin at 0,0.
        Some(if self.target.is_some() {
            [0.0, 0.0, b[2], b[3]]
        } else {
            b
        })
    }
}

impl Capture for PortalCapture {
    fn displays(&self) -> Vec<[f64; 4]> {
        self.bounds().into_iter().collect()
    }

    fn windows(&self) -> Vec<WindowInfo> {
        match self.target {
            Some(t) => portal::private_window(&self.stream, t, self.frame_size()),
            None => Vec::new(),
        }
    }

    fn grab(&mut self, _display: u32, plan: &CapturePlan) -> Result<Option<Frame>, String> {
        // Of the window the user picked, the compositor sends nothing else.
        if plan.keep.is_some() && self.stream.source_type != Some(portal::SOURCE_WINDOW) {
            return Err("Private mode without a window stream".into());
        }
        // What was there last is not what is there now.
        if let Some(why) = self.frames.ended() {
            return Err(why);
        }
        let frame = self.frames.latest().ok_or("no frame from the compositor yet")?;
        let bounds = self.bounds().ok_or("unknown stream size")?;
        let size = [frame.width, frame.height];
        let picture = frame.format.read(size, frame.stride, &frame.data)?;
        // On a display with more pixels than points it has them all.
        let [_, _, width, height] = bounds;
        let mut canvas = Canvas::new(plan, [f64::from(size[0]) / width, f64::from(size[1]) / height]);
        canvas.show(&picture, bounds);
        Ok(canvas.frame(self.target))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::portal::{Ended, SHARING_ENDED};

    struct Shared(Ended);

    impl FrameSource for Shared {
        fn latest(&self) -> Option<Arc<RawFrame>> {
            Some(Arc::new(RawFrame {
                width: 2,
                height: 1,
                stride: 8,
                format: PixelFormat::BGRX,
                data: vec![0; 8],
            }))
        }

        fn ended(&self) -> Option<String> {
            self.0.get().cloned()
        }
    }

    #[test]
    fn the_last_picture_is_not_that_of_now_once_the_sharing_has_ended() {
        let ended = Ended::default();
        let mut capture = PortalCapture::new(Stream::default(), Box::new(Shared(ended.clone())), None);
        let screen = [0.0, 0.0, 2.0, 1.0];
        let plan = CapturePlan {
            region: screen,
            keep: None,
            windows: None,
        };
        assert!(capture.grab(1, &plan).unwrap().is_some());

        ended.set(SHARING_ENDED.into()).unwrap();
        assert_eq!(capture.grab(1, &plan).err(), Some(SHARING_ENDED.into()));
        // Else the session says that a display is gone.
        assert_eq!(capture.displays(), [screen]);
    }
}
