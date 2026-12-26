//! The signs, drawn with a line that is as thick in all of them.

use dardo_stage::upright;
use objc2::rc::Retained;
use objc2_app_kit::{NSAffineTransformNSAppKitAdditions, NSBezierPath, NSLineCapStyle, NSLineJoinStyle};
use objc2_foundation::{NSAffineTransform, NSPoint, NSRect};

use super::look::Shade;
use super::shapes::{area, capsule, fill};
use crate::page::Sign;

/// The square that they are drawn in, and how thick a line is there.
const SQUARE: f64 = 18.0;
const LINE: f64 = 1.4;

/// In the middle of an area, so large.
pub fn draw(sign: Sign, whole: NSRect, side: f64, ink: Shade) {
    let draw = || draw_lines(sign, whole, side, ink);
    match sign {
        // Its lines begin where one begins to read.
        Sign::List => draw(),
        _ => upright(whole, draw),
    }
}

fn draw_lines(sign: Sign, whole: NSRect, side: f64, ink: Shade) {
    let middle = whole.mid();
    let place = NSAffineTransform::transform();
    place.translateXBy_yBy(middle.x - side / 2.0, middle.y - side / 2.0);
    place.scaleBy(side / SQUARE);
    let lines = place.transformBezierPath(&path(lines(sign)));
    lines.setLineWidth(LINE * side / SQUARE);
    lines.setLineCapStyle(NSLineCapStyle::Round);
    lines.setLineJoinStyle(NSLineJoinStyle::Round);
    ink.color().setStroke();
    lines.stroke();
    if let Some(dot) = dot(sign) {
        fill(&place.transformBezierPath(&path(dot)), ink);
    }
}

/// What is written of it: to move, a line and a curve as in an SVG, each with its
/// numbers, and Z for back to where that began. O is a circle, around a place and so
/// far from it, and R a rectangle with its round corners.
fn path(written: &str) -> Retained<NSBezierPath> {
    let path = NSBezierPath::bezierPath();
    for (what, numbers) in parts(written) {
        let at = |x: f64, y: f64| NSPoint::new(x, y);
        match (what, &numbers[..]) {
            ('M', &[x, y]) => path.moveToPoint(at(x, y)),
            ('L', &[x, y]) => path.lineToPoint(at(x, y)),
            ('C', &[a, b, c, d, x, y]) => {
                path.curveToPoint_controlPoint1_controlPoint2(at(x, y), at(a, b), at(c, d));
            }
            ('O', &[x, y, round]) => {
                path.appendBezierPath(&capsule(area(x - round, y - round, 2.0 * round, 2.0 * round)));
            }
            ('R', &[x, y, width, height, round]) => {
                let area = area(x, y, width, height);
                let shape = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area, round, round);
                path.appendBezierPath(&shape);
            }
            _ => path.closePath(),
        }
    }
    path
}

fn parts(written: &str) -> impl Iterator<Item = (char, Vec<f64>)> {
    let mut rest = written;
    std::iter::from_fn(move || {
        let what = rest.chars().next()?;
        let numbers = &rest[1..];
        let end = numbers.find(char::is_alphabetic).unwrap_or(numbers.len());
        rest = &numbers[end..];
        let numbers = numbers[..end].split_whitespace();
        Some((what, numbers.filter_map(|number| number.parse().ok()).collect()))
    })
}

fn lines(sign: Sign) -> &'static str {
    match sign {
        Sign::Spark => {
            "M8 2.6C8.5 6.1 9.9 7.5 13.4 8C9.9 8.5 8.5 9.9 8 13.4C7.5 9.9 6.1 8.5 2.6 8\
             C6.1 7.5 7.5 6.1 8 2.6ZM14 11.4C14.2 12.9 14.7 13.4 16.2 13.6C14.7 13.8 14.2 14.3 14 15.8\
             C13.8 14.3 13.3 13.8 11.8 13.6C13.3 13.4 13.8 12.9 14 11.4Z"
        }
        Sign::Gift => {
            "M3.4 8.6L14.6 8.6L14.6 13.9C14.6 14.73 13.93 15.4 13.1 15.4L4.9 15.4\
             C4.07 15.4 3.4 14.73 3.4 13.9L3.4 8.6ZM2.4 5.6L15.6 5.6L15.6 8.6L2.4 8.6L2.4 5.6ZM9 5.6\
             L9 15.4M9 5.6C9 5.6 8.4 2.5 6.3 2.5C5.44 2.5 4.75 3.19 4.75 4.05C4.75 4.91 5.44 5.6 6.3 5.6\
             L9 5.6ZM9 5.6C9 5.6 9.6 2.5 11.7 2.5C12.56 2.5 13.25 3.19 13.25 4.05\
             C13.25 4.91 12.56 5.6 11.7 5.6L9 5.6Z"
        }
        Sign::Words => {
            "M9 4.7C7.5 3.5 5.5 3 2.8 3L2.8 13.6C5.5 13.6 7.5 14.1 9 15.3C10.5 14.1 12.5 13.6 15.2 13.6\
             L15.2 3C12.5 3 10.5 3.5 9 4.7ZM9 4.7L9 15.3"
        }
        Sign::Shortcuts => {
            "M4.6 2.9L13.4 2.9C14.5 2.9 15.4 3.8 15.4 4.9L15.4 10.1C15.4 11.2 14.5 12.1 13.4 12.1\
             L9.3 12.1L6 15.1L6 12.1L4.6 12.1C3.5 12.1 2.6 11.2 2.6 10.1L2.6 4.9C2.6 3.8 3.5 2.9 4.6 2.9Z\
             M6.3 7.5L11.7 7.5"
        }
        Sign::History => {
            "M3 9C3.01 11.84 5.01 14.29 7.79 14.86C10.58 15.43 13.38 13.97 14.51 11.36\
             C15.64 8.75 14.78 5.71 12.45 4.07C10.13 2.44 6.97 2.66 4.9 4.6L3 6.4M3 3L3 6.4L6.4 6.4M9 5.7\
             L9 9L11.3 10.5"
        }
        Sign::Microphone => "R6.5 2 5 8.8 2.5M3.7 8.7C3.7 11.63 6.07 14 9 14C11.93 14 14.3 11.63 14.3 8.7M9 14L9 16",
        Sign::Timer => "O9 10.1 5.7M9 7.1L9 10.1L11 11.5M7.1 2L10.9 2",
        Sign::Shield => {
            "M9 2L14.8 4.3L14.8 8.5C14.8 12 12.5 14.7 9 16C5.5 14.7 3.2 12 3.2 8.5L3.2 4.3L9 2ZM6.5 8.9\
             L8.3 10.7L11.6 7.3"
        }
        Sign::Size => {
            "M1.7 14L5.5 4L9.3 14M3 10.7L8 10.7M15.9 9L15.9 14M15.9 11.5C15.9 12.88 14.92 14 13.7 14\
             C12.48 14 11.5 12.88 11.5 11.5C11.5 10.12 12.48 9 13.7 9C14.92 9 15.9 10.12 15.9 11.5"
        }
        Sign::Login => {
            "M9 2.3L9 8.5M5.5 4.6C3.38 6.12 2.49 8.83 3.29 11.31C4.09 13.79 6.39 15.47 9 15.47\
             C11.61 15.47 13.91 13.79 14.71 11.31C15.51 8.83 14.62 6.12 12.5 4.6"
        }
        Sign::Plug => {
            "M6.3 2.2L6.3 5.6M11.7 2.2L11.7 5.6M4.2 5.6L13.8 5.6L13.8 8.5C13.8 11.15 11.65 13.3 9 13.3\
             C6.35 13.3 4.2 11.15 4.2 8.5L4.2 5.6ZM9 13.3L9 16"
        }
        Sign::Arrow => "M3.9 3.4L14.4 7.9L9.9 9.7L8.1 14.2Z",
        Sign::List => "O4 4.6 1.2M7.6 4.6L15 4.6O4 9 1.2M7.6 9L15 9O4 13.4 1.2M7.6 13.4L15 13.4",
        Sign::Screen => {
            "M2.6 6L2.6 4.6C2.6 3.5 3.5 2.6 4.6 2.6L6 2.6M12 2.6L13.4 2.6C14.5 2.6 15.4 3.5 15.4 4.6\
             L15.4 6M15.4 12L15.4 13.4C15.4 14.5 14.5 15.4 13.4 15.4L12 15.4M6 15.4L4.6 15.4\
             C3.5 15.4 2.6 14.5 2.6 13.4L2.6 12O9 9 2.6"
        }
        Sign::Gauge => {
            "M3.46 13.2C1.9 10.51 2.51 7.09 4.89 5.1C7.27 3.1 10.73 3.1 13.11 5.1\
             C15.49 7.09 16.1 10.51 14.54 13.2M9 10L11.28 7.47"
        }
        Sign::Globe => {
            "O9 9 6.4M2.6 9L15.4 9M9 2.6C10.9 4.4 11.8 6.6 11.8 9C11.8 11.4 10.9 13.6 9 15.4\
             C7.1 13.6 6.2 11.4 6.2 9C6.2 6.6 7.1 4.4 9 2.6Z"
        }
        Sign::Ask => {
            "O9 9 6.4M7.1 7.3C7.1 6.35 7.78 5.54 8.72 5.38C9.66 5.21 10.57 5.75 10.89 6.65\
             C11.21 7.54 10.83 8.54 10 9C9.4 9.35 9 9.7 9 10.4"
        }
        Sign::Bolt => "M10.2 2L4.2 10.2L8.6 10.2L7.8 16L13.8 7.8L9.4 7.8L10.2 2Z",
        Sign::Send => "M15.6 2.4L8.1 9.9M15.6 2.4L10.9 15.6L8.1 9.9L2.4 7.1L15.6 2.4Z",
        Sign::Pay => "R2 3.9 14 10.2 2.1M2 7.4L16 7.4M4.9 11.1L7.7 11.1",
        Sign::Key => "O5.9 12.1 3.3M8.3 9.7L15 3M12.1 5.9L14.1 7.9M10 8L11.4 9.4",
        Sign::Record => "O9 9 6.4",
        Sign::Find => "O8 8 5M11.8 11.8L15.2 15.2",
        Sign::Tick => "M3.6 9.6L7.2 13.2L14.4 5.4",
    }
}

/// What of a sign is full.
fn dot(sign: Sign) -> Option<&'static str> {
    match sign {
        Sign::Ask => Some("O9 12.5 0.85"),
        Sign::Record => Some("O9 9 2.7"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_is_written_as_it_is_read() {
        for sign in Sign::ALL {
            for written in [lines(sign)].into_iter().chain(dot(sign)) {
                assert!(!written.is_empty(), "{sign:?}");
                for (what, numbers) in parts(written) {
                    let many = match what {
                        'M' | 'L' => 2,
                        'C' => 6,
                        'O' => 3,
                        'R' => 5,
                        'Z' => 0,
                        _ => panic!("{sign:?}: {what}"),
                    };
                    assert_eq!(numbers.len(), many, "{sign:?}: {what} {numbers:?}");
                }
            }
        }
    }

    #[test]
    fn each_has_room_for_its_line_in_the_square() {
        for sign in Sign::ALL {
            let bounds = path(lines(sign)).bounds();
            let ends = [
                bounds.min().x,
                bounds.min().y,
                SQUARE - bounds.max().x,
                SQUARE - bounds.max().y,
            ];
            assert!(ends.iter().all(|free| *free >= LINE / 2.0), "{sign:?}: {ends:?}");
        }
    }
}
