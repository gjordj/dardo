//! A picture of the screen, small and in a white frame: it lies on the screen that
//! it is a picture of.

use freefall_system::Rect;
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::NSBitmapImageRep;
use objc2_foundation::NSData;
use objc2_quartz_core::{CALayer, kCAFilterTrilinear};

use super::canvas::{Canvas, colour, cover};
use super::glass::Around;
use super::place::rect;
use crate::geometry::Size;
use crate::layout::small;
use crate::theme::WHITE;

const ROUND: f64 = 12.0;
const FRAME: f64 = 3.0;

/// `taken`: where cards are. `None`: it is no picture.
pub(crate) fn copied(canvas: Canvas, file: &[u8], display: Rect, taken: &[Rect]) -> Option<Retained<CALayer>> {
    let read = NSBitmapImageRep::initWithData(NSBitmapImageRep::alloc(), &NSData::with_bytes(file))?;
    let points = |pixels: isize| pixels as f64 / canvas.scale;
    let area = small(
        Size::new(points(read.pixelsWide()), points(read.pixelsHigh())),
        display,
        taken,
    );
    let size = Size::new(area.w, area.h);
    let picture = canvas.group();
    picture.setFrame(rect(size.at(0.0, 0.0)));
    picture.setCornerRadius(ROUND);
    picture.setMasksToBounds(true);
    picture.setBorderColor(Some(&colour(WHITE)));
    picture.setBorderWidth(FRAME);
    // SAFETY: a constant of Core Animation.
    picture.setMinificationFilter(unsafe { kCAFilterTrilinear });
    let image = read.CGImage()?;
    let image: &AnyObject = (*image).as_ref();
    // SAFETY: an image can be the contents of a layer.
    unsafe { picture.setContents(Some(image)) };
    let around = Around::new(canvas);
    around.fit(size, ROUND);
    let framed = canvas.group();
    framed.setFrame(rect(area));
    framed.addSublayer(&around.layer);
    framed.addSublayer(&picture);
    let layer = canvas.group();
    cover(&layer, display);
    layer.setGeometryFlipped(true);
    layer.addSublayer(&framed);
    Some(layer)
}
