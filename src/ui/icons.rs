//! Every item's little picture, painted here from shapes (soft-edged, outlined dark, lit from the upper left), once
//! and kept.

use crate::game::items::{Item, Shape};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// The side of a picture in pixels (the shapes are given in a square of 64).
const N: u32 = 96;

#[derive(Clone, Copy)]
enum P {
    Circle(f32, f32, f32),
    Ellipse(f32, f32, f32, f32),
    Rect(f32, f32, f32, f32, f32),
    Line(f32, f32, f32, f32, f32),
    Tri(f32, f32, f32, f32, f32, f32),
}

fn sd(p: P, x: f32, y: f32) -> f32 {
    match p {
        P::Circle(cx, cy, r) => ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r,
        P::Ellipse(cx, cy, rx, ry) => {
            let dx = (x - cx) / rx;
            let dy = (y - cy) / ry;
            ((dx * dx + dy * dy).sqrt() - 1.0) * rx.min(ry)
        }
        P::Rect(x0, y0, x1, y1, r) => {
            let cx = (x0 + x1) * 0.5;
            let cy = (y0 + y1) * 0.5;
            let hx = (x1 - x0) * 0.5 - r;
            let hy = (y1 - y0) * 0.5 - r;
            let qx = (x - cx).abs() - hx;
            let qy = (y - cy).abs() - hy;
            (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r
        }
        P::Line(ax, ay, bx, by, w) => {
            let (pax, pay) = (x - ax, y - ay);
            let (bax, bay) = (bx - ax, by - ay);
            let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay).max(1e-6)).clamp(0.0, 1.0);
            ((pax - bax * h).powi(2) + (pay - bay * h).powi(2)).sqrt() - w
        }
        P::Tri(ax, ay, bx, by, cx, cy) => {
            let seg = |px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32| {
                let (pax, pay) = (px - ax, py - ay);
                let (bax, bay) = (bx - ax, by - ay);
                let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay).max(1e-6)).clamp(0.0, 1.0);
                ((pax - bax * h).powi(2) + (pay - bay * h).powi(2)).sqrt()
            };
            let cross = |ox: f32, oy: f32, px: f32, py: f32, qx: f32, qy: f32| (px - ox) * (qy - oy) - (py - oy) * (qx - ox);
            let d1 = cross(ax, ay, bx, by, x, y);
            let d2 = cross(bx, by, cx, cy, x, y);
            let d3 = cross(cx, cy, ax, ay, x, y);
            let inside = (d1 >= 0.0 && d2 >= 0.0 && d3 >= 0.0) || (d1 <= 0.0 && d2 <= 0.0 && d3 <= 0.0);
            let e = seg(x, y, ax, ay, bx, by).min(seg(x, y, bx, by, cx, cy)).min(seg(x, y, cx, cy, ax, ay));
            if inside { -e } else { e }
        }
    }
}

fn rgb(hex: u32) -> [f32; 3] {
    [((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0]
}

/// The shapes of a picture, each with its colour (a = the item's colour, b = its accent).
fn shapes(shape: Shape, a: u32, b: u32) -> Vec<(P, u32)> {
    let wood = 0x9a6a3a;
    let metal = 0xc8ccd8;
    let leaf = 0x5aa040;
    use P::*;
    match shape {
        Shape::Heart => vec![(Circle(22.0, 25.0, 12.0), a), (Circle(42.0, 25.0, 12.0), a), (Tri(11.0, 29.0, 53.0, 29.0, 32.0, 54.0), a), (Circle(25.0, 22.0, 4.0), b)],
        Shape::Hoe => vec![(Line(18.0, 52.0, 44.0, 14.0, 3.0), wood), (Rect(36.0, 8.0, 54.0, 18.0, 2.0), b)],
        Shape::Axe => vec![(Line(20.0, 54.0, 42.0, 12.0, 3.2), wood), (Ellipse(44.0, 18.0, 11.0, 8.0), b)],
        Shape::Pick => vec![(Line(32.0, 56.0, 32.0, 14.0, 3.2), wood), (Line(12.0, 20.0, 52.0, 20.0, 4.0), b), (Circle(32.0, 16.0, 4.0), 0x6a6a72)],
        Shape::Scythe => vec![(Line(20.0, 54.0, 30.0, 24.0, 3.0), wood), (Tri(28.0, 22.0, 54.0, 10.0, 34.0, 30.0), b)],
        Shape::Sword => vec![(Line(18.0, 46.0, 46.0, 14.0, 4.0), b), (Line(14.0, 40.0, 26.0, 52.0, 3.0), 0xc8a050), (Line(12.0, 54.0, 18.0, 48.0, 3.0), a)],
        Shape::Rod => vec![(Line(14.0, 54.0, 50.0, 10.0, 2.2), a), (Line(50.0, 10.0, 52.0, 40.0, 0.8), b), (Circle(18.0, 48.0, 4.0), 0x5a5a64)],
        Shape::Can => vec![(Rect(14.0, 24.0, 40.0, 52.0, 5.0), a), (Line(38.0, 40.0, 54.0, 24.0, 3.0), b), (Line(18.0, 22.0, 36.0, 22.0, 2.5), b)],
        Shape::Packet => vec![(Rect(14.0, 12.0, 50.0, 54.0, 4.0), 0xf0e6cc), (Circle(32.0, 34.0, 11.0), a), (Circle(28.0, 30.0, 4.0), b), (Rect(14.0, 12.0, 50.0, 18.0, 2.0), 0xd8c8a0)],
        Shape::Round => vec![(Circle(32.0, 36.0, 18.0), a), (Ellipse(32.0, 16.0, 8.0, 4.0), b)],
        Shape::Root => vec![(Ellipse(32.0, 38.0, 14.0, 16.0), a), (Tri(26.0, 50.0, 38.0, 50.0, 32.0, 60.0), a), (Line(32.0, 24.0, 24.0, 8.0, 3.0), b), (Line(32.0, 24.0, 40.0, 8.0, 3.0), b)],
        Shape::Long => vec![(Ellipse(32.0, 34.0, 10.0, 22.0), a), (Ellipse(32.0, 12.0, 8.0, 5.0), b)],
        Shape::Berry => vec![(Circle(24.0, 38.0, 10.0), a), (Circle(40.0, 38.0, 10.0), a), (Circle(32.0, 26.0, 10.0), a), (Ellipse(32.0, 14.0, 9.0, 4.0), b)],
        Shape::Leaf => vec![(Ellipse(32.0, 30.0, 14.0, 22.0), a), (Line(32.0, 10.0, 32.0, 56.0, 1.5), b)],
        Shape::Plant => vec![(Line(32.0, 56.0, 32.0, 26.0, 2.0), leaf), (Ellipse(24.0, 44.0, 8.0, 4.0), leaf), (Circle(32.0, 22.0, 10.0), a), (Circle(32.0, 22.0, 4.0), b)],
        Shape::Mushroom => vec![(Rect(26.0, 30.0, 38.0, 54.0, 4.0), b), (Ellipse(32.0, 28.0, 20.0, 12.0), a)],
        Shape::Log => vec![(Rect(10.0, 22.0, 54.0, 44.0, 10.0), a), (Ellipse(48.0, 33.0, 6.0, 10.0), b)],
        Shape::Stone => vec![(Ellipse(32.0, 36.0, 20.0, 15.0), a), (Ellipse(26.0, 30.0, 7.0, 4.0), b)],
        Shape::Nugget => vec![(Ellipse(32.0, 36.0, 18.0, 14.0), b), (Circle(26.0, 34.0, 5.0), a), (Circle(38.0, 38.0, 5.0), a), (Circle(32.0, 28.0, 4.0), a)],
        Shape::Bar => vec![(Tri(10.0, 46.0, 54.0, 46.0, 46.0, 30.0), a), (Rect(16.0, 24.0, 48.0, 44.0, 3.0), a), (Rect(20.0, 26.0, 44.0, 32.0, 2.0), b)],
        Shape::Gem => vec![(Tri(16.0, 26.0, 48.0, 26.0, 32.0, 56.0), a), (Tri(16.0, 26.0, 26.0, 14.0, 32.0, 26.0), b), (Tri(32.0, 26.0, 38.0, 14.0, 48.0, 26.0), b), (Rect(26.0, 14.0, 38.0, 26.0, 0.0), a)],
        Shape::Bowl => vec![(Ellipse(32.0, 30.0, 22.0, 8.0), a), (Ellipse(32.0, 38.0, 22.0, 14.0), b), (Rect(10.0, 28.0, 54.0, 36.0, 0.0), b)],
        Shape::Jar => vec![(Rect(16.0, 18.0, 48.0, 56.0, 8.0), a), (Rect(18.0, 10.0, 46.0, 18.0, 2.0), b), (Rect(22.0, 30.0, 42.0, 42.0, 2.0), 0xf8f0e0)],
        Shape::Bottle => vec![(Rect(18.0, 26.0, 46.0, 56.0, 8.0), a), (Rect(26.0, 8.0, 38.0, 28.0, 2.0), a), (Rect(24.0, 6.0, 40.0, 12.0, 2.0), b)],
        Shape::Egg => vec![(Ellipse(32.0, 34.0, 15.0, 20.0), a), (Ellipse(27.0, 26.0, 4.0, 6.0), 0xffffff)],
        Shape::Drop => vec![(Circle(32.0, 40.0, 14.0), a), (Tri(20.0, 34.0, 44.0, 34.0, 32.0, 10.0), a), (Circle(27.0, 38.0, 4.0), b)],
        Shape::Wool => vec![(Circle(22.0, 36.0, 11.0), a), (Circle(42.0, 36.0, 11.0), a), (Circle(32.0, 26.0, 12.0), a), (Circle(32.0, 42.0, 11.0), b)],
        Shape::Fish => vec![(Ellipse(30.0, 32.0, 20.0, 11.0), a), (Tri(46.0, 32.0, 58.0, 20.0, 58.0, 44.0), b), (Circle(18.0, 29.0, 2.5), 0x202020)],
        Shape::Box => vec![(Rect(10.0, 22.0, 54.0, 54.0, 3.0), a), (Rect(8.0, 16.0, 56.0, 26.0, 3.0), b), (Rect(28.0, 24.0, 36.0, 32.0, 1.0), 0xd8b050)],
        Shape::Chair => vec![(Rect(18.0, 8.0, 24.0, 52.0, 2.0), a), (Rect(18.0, 30.0, 46.0, 36.0, 2.0), b), (Rect(40.0, 34.0, 46.0, 54.0, 2.0), a)],
        Shape::Bed => vec![(Rect(8.0, 26.0, 56.0, 48.0, 4.0), a), (Rect(10.0, 22.0, 24.0, 34.0, 4.0), 0xffffff), (Rect(22.0, 26.0, 56.0, 42.0, 4.0), b)],
        Shape::Lamp => vec![(Rect(28.0, 36.0, 36.0, 56.0, 2.0), b), (Circle(32.0, 26.0, 12.0), a), (Circle(32.0, 26.0, 6.0), 0xfff4c0)],
        Shape::Rug => vec![(Rect(10.0, 14.0, 54.0, 50.0, 3.0), a), (Rect(16.0, 20.0, 48.0, 44.0, 2.0), b), (Rect(22.0, 26.0, 42.0, 38.0, 2.0), a)],
        Shape::Wing => vec![(Tri(8.0, 20.0, 56.0, 24.0, 32.0, 48.0), a), (Line(10.0, 21.0, 32.0, 46.0, 1.2), b), (Line(32.0, 22.0, 32.0, 46.0, 1.2), b)],
        Shape::Bone => vec![(Line(18.0, 46.0, 46.0, 18.0, 4.0), a), (Circle(16.0, 44.0, 6.0), a), (Circle(20.0, 50.0, 6.0), a), (Circle(44.0, 14.0, 6.0), a), (Circle(50.0, 20.0, 6.0), a)],
        Shape::Thread => vec![(Circle(32.0, 32.0, 16.0), a), (Line(20.0, 22.0, 44.0, 42.0, 1.5), b), (Line(20.0, 32.0, 40.0, 46.0, 1.5), b), (Line(24.0, 18.0, 46.0, 34.0, 1.5), b)],
        Shape::Grain => vec![(Line(32.0, 58.0, 32.0, 18.0, 1.8), b), (Ellipse(32.0, 16.0, 5.0, 8.0), a), (Ellipse(26.0, 26.0, 4.0, 7.0), a), (Ellipse(38.0, 26.0, 4.0, 7.0), a), (Ellipse(26.0, 38.0, 4.0, 7.0), a), (Ellipse(38.0, 38.0, 4.0, 7.0), a)],
        Shape::Cake => vec![(Rect(10.0, 28.0, 54.0, 52.0, 4.0), a), (Rect(10.0, 24.0, 54.0, 32.0, 4.0), 0xfff4e8), (Circle(32.0, 22.0, 5.0), b)],
        Shape::Shell => vec![(Tri(10.0, 46.0, 54.0, 46.0, 32.0, 12.0), a), (Line(32.0, 14.0, 22.0, 46.0, 1.5), b), (Line(32.0, 14.0, 42.0, 46.0, 1.5), b), (Line(32.0, 14.0, 32.0, 46.0, 1.5), b)],
        Shape::Sprinkler => vec![(Rect(26.0, 26.0, 38.0, 56.0, 3.0), a), (Circle(32.0, 22.0, 8.0), b), (Line(18.0, 12.0, 26.0, 18.0, 1.5), 0x8ac8f0), (Line(46.0, 12.0, 38.0, 18.0, 1.5), 0x8ac8f0)],
        Shape::Bag => vec![(Ellipse(32.0, 38.0, 18.0, 18.0), a), (Rect(24.0, 12.0, 40.0, 24.0, 3.0), a), (Line(22.0, 22.0, 42.0, 22.0, 2.0), b)],
        Shape::Scarecrow => vec![(Line(32.0, 58.0, 32.0, 18.0, 2.0), b), (Line(14.0, 30.0, 50.0, 30.0, 2.0), b), (Rect(24.0, 26.0, 40.0, 44.0, 3.0), 0x6a8ac8), (Circle(32.0, 18.0, 7.0), 0xe8d8a8), (Tri(20.0, 14.0, 44.0, 14.0, 32.0, 4.0), a)],
    }
    .into_iter()
    .map(|(p, c)| (p, if c == metal { b } else { c }))
    .collect()
}

/// The same shapes, smaller and moved (a crop on its seed packet).
fn small(prims: Vec<(P, u32)>, k: f32, cx: f32, cy: f32) -> Vec<(P, u32)> {
    let m = |x: f32, y: f32| ((x - 32.0) * k + cx, (y - 32.0) * k + cy);
    prims
        .into_iter()
        .map(|(p, c)| {
            let q = match p {
                P::Circle(x, y, r) => {
                    let (x, y) = m(x, y);
                    P::Circle(x, y, r * k)
                }
                P::Ellipse(x, y, rx, ry) => {
                    let (x, y) = m(x, y);
                    P::Ellipse(x, y, rx * k, ry * k)
                }
                P::Rect(x0, y0, x1, y1, r) => {
                    let ((x0, y0), (x1, y1)) = (m(x0, y0), m(x1, y1));
                    P::Rect(x0, y0, x1, y1, r * k)
                }
                P::Line(x0, y0, x1, y1, w) => {
                    let ((x0, y0), (x1, y1)) = (m(x0, y0), m(x1, y1));
                    P::Line(x0, y0, x1, y1, (w * k).max(0.9))
                }
                P::Tri(x0, y0, x1, y1, x2, y2) => {
                    let ((x0, y0), (x1, y1), (x2, y2)) = (m(x0, y0), m(x1, y1), m(x2, y2));
                    P::Tri(x0, y0, x1, y1, x2, y2)
                }
            };
            (q, c)
        })
        .collect()
}

/// Items that have a picture all their own (the others share their kind's shape, in their own colours).
fn special(item: Item, a: u32, b: u32) -> Option<Vec<(P, u32)>> {
    use P::*;
    let wood = 0x9a6a3a;
    let dark = 0x5a3a1e;
    let iron = 0x8a8e98;
    let leaf = 0x5aa040;
    let cream = 0xfff4e0;
    Some(match item {
        // ---- crops
        Item::Potato => vec![(Ellipse(32.0, 36.0, 20.0, 15.0), a), (Circle(24.0, 32.0, 2.0), dark), (Circle(36.0, 40.0, 2.0), dark), (Circle(40.0, 30.0, 1.6), dark)],
        Item::Cauliflower => vec![(Ellipse(18.0, 42.0, 9.0, 12.0), leaf), (Ellipse(46.0, 42.0, 9.0, 12.0), leaf), (Circle(24.0, 30.0, 10.0), a), (Circle(40.0, 30.0, 10.0), a), (Circle(32.0, 22.0, 10.0), a), (Circle(32.0, 36.0, 11.0), a), (Ellipse(32.0, 50.0, 14.0, 6.0), leaf)],
        Item::Tomato => vec![(Circle(32.0, 36.0, 18.0), a), (Tri(22.0, 20.0, 42.0, 20.0, 32.0, 28.0), leaf), (Line(32.0, 20.0, 34.0, 10.0, 2.0), leaf)],
        Item::Melon => vec![(Circle(32.0, 34.0, 20.0), a), (Line(32.0, 15.0, 32.0, 53.0, 1.6), b), (Line(22.0, 18.0, 20.0, 50.0, 1.6), b), (Line(42.0, 18.0, 44.0, 50.0, 1.6), b)],
        Item::Pumpkin => vec![(Ellipse(18.0, 38.0, 10.0, 15.0), a), (Ellipse(46.0, 38.0, 10.0, 15.0), a), (Ellipse(32.0, 38.0, 12.0, 17.0), a), (Line(32.0, 22.0, 35.0, 11.0, 3.0), leaf)],
        Item::Strawberry => vec![(Circle(24.0, 30.0, 11.0), a), (Circle(40.0, 30.0, 11.0), a), (Tri(14.0, 34.0, 50.0, 34.0, 32.0, 58.0), a), (Circle(26.0, 34.0, 1.4), cream), (Circle(38.0, 34.0, 1.4), cream), (Circle(32.0, 44.0, 1.4), cream), (Circle(32.0, 28.0, 1.4), cream), (Tri(20.0, 16.0, 44.0, 16.0, 32.0, 24.0), leaf), (Line(32.0, 16.0, 32.0, 9.0, 2.0), leaf)],
        Item::Grape => vec![(Circle(22.0, 26.0, 7.5), a), (Circle(34.0, 24.0, 7.5), a), (Circle(44.0, 28.0, 7.5), a), (Circle(27.0, 36.0, 7.5), a), (Circle(39.0, 37.0, 7.5), a), (Circle(33.0, 48.0, 7.5), a), (Line(32.0, 18.0, 36.0, 8.0, 2.0), wood), (Ellipse(44.0, 12.0, 7.0, 4.0), leaf)],
        Item::Corn => vec![(Ellipse(32.0, 30.0, 10.0, 22.0), a), (Line(27.0, 14.0, 27.0, 46.0, 0.8), b), (Line(32.0, 10.0, 32.0, 50.0, 0.8), b), (Line(37.0, 14.0, 37.0, 46.0, 0.8), b), (Tri(16.0, 30.0, 30.0, 58.0, 24.0, 36.0), leaf), (Tri(48.0, 30.0, 34.0, 58.0, 40.0, 36.0), leaf)],
        Item::Eggplant => vec![(Ellipse(30.0, 40.0, 13.0, 16.0), a), (Ellipse(36.0, 26.0, 9.0, 10.0), a), (Tri(28.0, 18.0, 46.0, 16.0, 38.0, 26.0), leaf), (Line(40.0, 16.0, 44.0, 8.0, 2.2), leaf)],
        // ---- wood and stone laid down
        Item::WoodPath => vec![(Rect(10.0, 14.0, 54.0, 24.0, 2.0), a), (Rect(10.0, 27.0, 54.0, 37.0, 2.0), b), (Rect(10.0, 40.0, 54.0, 50.0, 2.0), a)],
        Item::StonePath => vec![(Ellipse(22.0, 24.0, 11.0, 8.0), a), (Ellipse(44.0, 26.0, 9.0, 8.0), b), (Ellipse(28.0, 42.0, 12.0, 8.0), b), (Ellipse(46.0, 44.0, 7.0, 6.0), a)],
        Item::Fence => vec![(Rect(12.0, 14.0, 20.0, 54.0, 2.0), a), (Rect(44.0, 14.0, 52.0, 54.0, 2.0), a), (Rect(8.0, 22.0, 56.0, 28.0, 2.0), b), (Rect(8.0, 38.0, 56.0, 44.0, 2.0), b)],
        Item::Coins => vec![(Ellipse(32.0, 48.0, 16.0, 6.0), b), (Ellipse(32.0, 44.0, 16.0, 6.0), a), (Ellipse(32.0, 38.0, 16.0, 6.0), b), (Ellipse(32.0, 34.0, 16.0, 6.0), a), (Ellipse(32.0, 28.0, 16.0, 6.0), b), (Ellipse(32.0, 24.0, 16.0, 6.0), a)],
        // ---- machines and furniture
        Item::Chest | Item::Trunk => vec![(Rect(10.0, 26.0, 54.0, 54.0, 3.0), a), (Rect(8.0, 16.0, 56.0, 30.0, 6.0), b), (Rect(8.0, 26.0, 56.0, 30.0, 0.0), iron), (Rect(28.0, 25.0, 36.0, 35.0, 2.0), 0xe8c050)],
        Item::Crate => vec![(Rect(10.0, 14.0, 54.0, 54.0, 2.0), a), (Rect(10.0, 14.0, 54.0, 20.0, 1.0), b), (Rect(10.0, 48.0, 54.0, 54.0, 1.0), b), (Line(13.0, 22.0, 51.0, 46.0, 2.2), b)],
        Item::Barrel | Item::Keg => vec![(Rect(14.0, 10.0, 50.0, 56.0, 9.0), a), (Rect(12.0, 18.0, 52.0, 23.0, 1.0), iron), (Rect(12.0, 43.0, 52.0, 48.0, 1.0), iron), (Circle(32.0, 33.0, 3.0), b)],
        Item::Furnace => vec![(Rect(12.0, 14.0, 52.0, 56.0, 6.0), a), (Rect(22.0, 4.0, 34.0, 18.0, 2.0), a), (Rect(20.0, 34.0, 44.0, 52.0, 6.0), 0x2a1a14), (Tri(24.0, 50.0, 40.0, 50.0, 32.0, 36.0), 0xff8a30), (Tri(28.0, 50.0, 36.0, 50.0, 32.0, 42.0), 0xffe070)],
        Item::BeeHouse => vec![(Rect(14.0, 24.0, 50.0, 56.0, 2.0), a), (Tri(8.0, 26.0, 56.0, 26.0, 32.0, 8.0), b), (Rect(26.0, 42.0, 38.0, 46.0, 1.5), 0x2a1a14), (Line(16.0, 34.0, 48.0, 34.0, 0.9), b), (Circle(44.0, 18.0, 2.4), 0xf8d040)],
        Item::Loom => vec![(Rect(10.0, 10.0, 16.0, 56.0, 2.0), a), (Rect(48.0, 10.0, 54.0, 56.0, 2.0), a), (Rect(10.0, 12.0, 54.0, 18.0, 2.0), a), (Rect(18.0, 20.0, 46.0, 44.0, 1.0), b), (Line(24.0, 20.0, 24.0, 44.0, 0.8), cream), (Line(32.0, 20.0, 32.0, 44.0, 0.8), cream), (Line(40.0, 20.0, 40.0, 44.0, 0.8), cream), (Rect(10.0, 46.0, 54.0, 52.0, 2.0), a)],
        Item::CheesePress => vec![(Rect(12.0, 40.0, 52.0, 56.0, 3.0), a), (Rect(30.0, 8.0, 34.0, 30.0, 1.0), iron), (Rect(20.0, 6.0, 44.0, 11.0, 2.0), iron), (Rect(18.0, 28.0, 46.0, 36.0, 2.0), b), (Rect(22.0, 36.0, 42.0, 42.0, 1.0), 0xf8d860)],
        Item::Mill => vec![(Ellipse(32.0, 46.0, 20.0, 9.0), a), (Ellipse(32.0, 34.0, 17.0, 8.0), b), (Rect(15.0, 34.0, 49.0, 42.0, 0.0), b), (Ellipse(32.0, 30.0, 17.0, 8.0), a), (Line(40.0, 30.0, 52.0, 14.0, 2.4), wood)],
        Item::Table | Item::LongTable => vec![(Rect(6.0, 22.0, 58.0, 30.0, 3.0), a), (Rect(10.0, 30.0, 16.0, 54.0, 2.0), b), (Rect(48.0, 30.0, 54.0, 54.0, 2.0), b)],
        Item::Shelf | Item::BigShelf => vec![(Rect(12.0, 8.0, 52.0, 56.0, 2.0), a), (Rect(16.0, 12.0, 48.0, 24.0, 1.0), dark), (Rect(16.0, 27.0, 48.0, 39.0, 1.0), dark), (Rect(16.0, 42.0, 48.0, 54.0, 1.0), dark), (Rect(19.0, 15.0, 24.0, 24.0, 1.0), 0xc85040), (Rect(26.0, 13.0, 31.0, 24.0, 1.0), 0x5080c0), (Circle(40.0, 34.0, 4.5), b), (Rect(20.0, 46.0, 34.0, 54.0, 1.0), 0x6aa050)],
        Item::Stool => vec![(Ellipse(32.0, 26.0, 18.0, 7.0), a), (Line(22.0, 30.0, 18.0, 54.0, 2.6), b), (Line(42.0, 30.0, 46.0, 54.0, 2.6), b), (Line(32.0, 32.0, 32.0, 52.0, 2.6), b)],
        Item::Candles => vec![(Rect(28.0, 40.0, 36.0, 56.0, 2.0), b), (Rect(14.0, 36.0, 50.0, 41.0, 2.0), b), (Rect(16.0, 22.0, 22.0, 36.0, 1.0), cream), (Rect(29.0, 16.0, 35.0, 36.0, 1.0), cream), (Rect(42.0, 22.0, 48.0, 36.0, 1.0), cream), (Ellipse(19.0, 16.0, 2.6, 4.2), 0xffc040), (Ellipse(32.0, 10.0, 2.6, 4.2), 0xffc040), (Ellipse(45.0, 16.0, 2.6, 4.2), 0xffc040)],
        Item::Lantern => vec![(Rect(22.0, 20.0, 42.0, 50.0, 3.0), 0x3a3a42), (Rect(25.0, 24.0, 39.0, 46.0, 2.0), 0xffe8a0), (Ellipse(32.0, 37.0, 3.4, 6.0), 0xff9a30), (Rect(20.0, 48.0, 44.0, 54.0, 2.0), 0x3a3a42), (Tri(20.0, 22.0, 44.0, 22.0, 32.0, 12.0), 0x3a3a42), (Line(32.0, 12.0, 32.0, 7.0, 1.6), 0x3a3a42)],
        Item::Pumpkinlamp => vec![(Ellipse(18.0, 38.0, 10.0, 15.0), a), (Ellipse(46.0, 38.0, 10.0, 15.0), a), (Ellipse(32.0, 38.0, 12.0, 17.0), a), (Line(32.0, 22.0, 35.0, 12.0, 3.0), leaf), (Tri(20.0, 34.0, 28.0, 34.0, 24.0, 28.0), 0xffe070), (Tri(36.0, 34.0, 44.0, 34.0, 40.0, 28.0), 0xffe070), (Rect(24.0, 42.0, 40.0, 46.0, 1.0), 0xffe070)],
        Item::PottedPlant => vec![(Ellipse(22.0, 24.0, 9.0, 12.0), leaf), (Ellipse(42.0, 24.0, 9.0, 12.0), leaf), (Ellipse(32.0, 21.0, 8.0, 13.0), 0x6ab850), (Tri(18.0, 36.0, 46.0, 36.0, 40.0, 56.0), a), (Tri(18.0, 36.0, 24.0, 56.0, 40.0, 56.0), a), (Rect(16.0, 32.0, 48.0, 38.0, 2.0), b)],
        Item::Banner | Item::BannerBlue => vec![(Rect(10.0, 8.0, 54.0, 13.0, 2.0), wood), (Rect(16.0, 13.0, 48.0, 44.0, 0.0), a), (Tri(16.0, 44.0, 48.0, 44.0, 32.0, 56.0), a), (Circle(32.0, 28.0, 7.0), b)],
        Item::Bread => vec![(Ellipse(32.0, 38.0, 23.0, 14.0), a), (Line(20.0, 30.0, 25.0, 42.0, 1.6), b), (Line(30.0, 28.0, 35.0, 42.0, 1.6), b), (Line(40.0, 30.0, 45.0, 42.0, 1.6), b)],
        Item::Cheese => vec![(Tri(8.0, 44.0, 56.0, 44.0, 50.0, 22.0), a), (Rect(8.0, 42.0, 56.0, 54.0, 2.0), b), (Circle(24.0, 47.0, 3.0), a), (Circle(40.0, 49.0, 2.4), a), (Circle(42.0, 36.0, 2.6), b)],
        Item::Salad => vec![(Ellipse(22.0, 24.0, 9.0, 7.0), leaf), (Ellipse(40.0, 22.0, 10.0, 7.0), 0x7ac060), (Circle(32.0, 24.0, 4.0), 0xe84838), (Ellipse(32.0, 30.0, 22.0, 6.0), 0x4a9038), (Ellipse(32.0, 40.0, 22.0, 13.0), b), (Rect(10.0, 30.0, 54.0, 38.0, 0.0), b)],
        Item::Omelet => vec![(Ellipse(32.0, 40.0, 24.0, 12.0), cream), (Ellipse(32.0, 36.0, 18.0, 9.0), a), (Circle(26.0, 34.0, 2.0), leaf), (Circle(38.0, 37.0, 2.0), 0xe85040)],
        Item::BakedPotato => vec![(Ellipse(32.0, 44.0, 24.0, 10.0), cream), (Ellipse(32.0, 36.0, 18.0, 12.0), a), (Ellipse(32.0, 31.0, 8.0, 4.0), 0xfff0b0), (Line(22.0, 14.0, 24.0, 22.0, 1.2), cream), (Line(40.0, 12.0, 38.0, 22.0, 1.2), cream)],
        _ => {
            // (a seed packet shows what grows from it)
            let crop = item.crop()?.def().harvest;
            let d = crop.def();
            let mut v = vec![(Rect(12.0, 8.0, 52.0, 58.0, 4.0), 0xf2e8d0), (Rect(12.0, 8.0, 52.0, 17.0, 3.0), a), (Rect(17.0, 21.0, 47.0, 53.0, 3.0), 0xfffaf0)];
            v.extend(small(special(crop, d.color, d.accent).unwrap_or_else(|| shapes(d.shape, d.color, d.accent)), 0.48, 32.0, 37.0));
            v
        }
    })
}

pub fn paint(item: Item) -> Image {
    let d = item.def();
    let mut prims = special(item, d.color, d.accent).unwrap_or_else(|| shapes(d.shape, d.color, d.accent));
    // (soups steam)
    if matches!(item, Item::VeggieSoup | Item::PumpkinSoup | Item::FishStew | Item::MushroomPan | Item::Tea) {
        prims.push((P::Line(26.0, 8.0, 24.0, 18.0, 1.1), 0xfff4e0));
        prims.push((P::Line(36.0, 6.0, 38.0, 17.0, 1.1), 0xfff4e0));
    }
    paint_shapes(&prims, true)
}

/// The friendship heart: white, so the picture can be tinted (the font has no heart in it).
pub fn paint_heart() -> Image {
    use P::*;
    paint_shapes(&[(Circle(22.0, 25.0, 12.0), 0xffffff), (Circle(42.0, 25.0, 12.0), 0xffffff), (Tri(11.0, 29.0, 53.0, 29.0, 32.0, 54.0), 0xffffff)], false)
}

/// The little signs of the HUD (the fonts have none of them).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sign {
    Coin,
    Sun,
    Rain,
    Snow,
    Bolt,
    Moon,
    Star,
    /// points up (turned by whoever shows it)
    Arrow,
}

impl Sign {
    pub const ALL: [Sign; 8] = [Sign::Coin, Sign::Sun, Sign::Rain, Sign::Snow, Sign::Bolt, Sign::Moon, Sign::Star, Sign::Arrow];
}

pub fn paint_sign(s: Sign) -> Image {
    use P::*;
    let gold = 0xf8c838;
    let cloud = 0xe8eef4;
    let prims: Vec<(P, u32)> = match s {
        Sign::Coin => vec![(Circle(32.0, 32.0, 22.0), gold), (Circle(32.0, 32.0, 15.0), 0xffe070), (Rect(29.0, 22.0, 35.0, 42.0, 2.0), gold)],
        Sign::Sun => {
            let mut v: Vec<(P, u32)> = (0..8).map(|k| {
                let d = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 8.0);
                (Line(32.0 + d.x * 19.0, 32.0 + d.y * 19.0, 32.0 + d.x * 26.0, 32.0 + d.y * 26.0, 2.6), 0xffc030)
            }).collect();
            v.push((Circle(32.0, 32.0, 14.0), 0xffd84a));
            v
        }
        Sign::Rain => vec![(Circle(22.0, 26.0, 10.0), cloud), (Circle(36.0, 20.0, 13.0), cloud), (Circle(46.0, 28.0, 9.0), cloud), (Rect(16.0, 26.0, 52.0, 36.0, 5.0), cloud), (Line(24.0, 44.0, 20.0, 54.0, 2.0), 0x6ab0f0), (Line(34.0, 44.0, 30.0, 54.0, 2.0), 0x6ab0f0), (Line(44.0, 44.0, 40.0, 54.0, 2.0), 0x6ab0f0)],
        Sign::Snow => vec![(Circle(22.0, 26.0, 10.0), cloud), (Circle(36.0, 20.0, 13.0), cloud), (Circle(46.0, 28.0, 9.0), cloud), (Rect(16.0, 26.0, 52.0, 36.0, 5.0), cloud), (Circle(22.0, 48.0, 3.2), 0xffffff), (Circle(33.0, 53.0, 3.2), 0xffffff), (Circle(44.0, 48.0, 3.2), 0xffffff)],
        Sign::Bolt => vec![(Tri(38.0, 6.0, 16.0, 36.0, 32.0, 36.0), gold), (Tri(32.0, 28.0, 48.0, 28.0, 26.0, 58.0), gold)],
        Sign::Moon => vec![(Circle(32.0, 32.0, 20.0), 0xf4ecc8), (Circle(26.0, 26.0, 4.0), 0xddd2a8), (Circle(38.0, 38.0, 5.0), 0xddd2a8), (Circle(40.0, 24.0, 2.5), 0xddd2a8)],
        Sign::Arrow => vec![(Tri(32.0, 6.0, 10.0, 40.0, 54.0, 40.0), 0x4a2c14), (Rect(25.0, 36.0, 39.0, 58.0, 3.0), 0x4a2c14)],
        Sign::Star => vec![(Tri(32.0, 8.0, 22.0, 40.0, 42.0, 40.0), gold), (Tri(8.0, 26.0, 56.0, 26.0, 32.0, 42.0), gold), (Tri(16.0, 54.0, 26.0, 28.0, 40.0, 40.0), gold), (Tri(48.0, 54.0, 38.0, 28.0, 24.0, 40.0), gold)],
    };
    paint_shapes(&prims, false)
}

/// Paint shapes given in a 64-wide square: each outlined dark, lit from the upper left (a light edge there, a
/// shaded one opposite), with a soft shadow on the ground under the whole thing.
fn paint_shapes(prims: &[(P, u32)], ground: bool) -> Image {
    let s = 64.0 / N as f32;
    let lowest = prims.iter().fold(0.0f32, |m, (p, _)| m.max(bottom(*p)));
    let mut data = vec![0u8; (N * N * 4) as usize];
    for y in 0..N {
        for x in 0..N {
            let (fx, fy) = ((x as f32 + 0.5) * s, (y as f32 + 0.5) * s);
            let mut col = [0.0f32; 3];
            let mut alpha = 0.0f32;
            if ground {
                // (the shadow it stands on)
                let d = sd(P::Ellipse(32.0, (lowest + 1.5).min(59.5), 19.0, 3.6), fx, fy);
                alpha = (0.34 * (1.0 - (d + 2.0) / 3.5)).clamp(0.0, 0.34);
            }
            for (p, c) in prims {
                let dist = sd(*p, fx, fy);
                // the dark outline under the shape
                let out = (1.0 - (dist - 2.0) / s.max(1.0)).clamp(0.0, 1.0);
                if out > 0.0 {
                    let o = [0.17, 0.1, 0.06];
                    for k in 0..3 {
                        col[k] = col[k] * (1.0 - out) + o[k] * out;
                    }
                    alpha = alpha + out * (1.0 - alpha);
                }
                let fill = ((0.5 - dist) / s.max(0.5)).clamp(0.0, 1.0);
                if fill > 0.0 {
                    let base = rgb(*c);
                    // (lit from the upper left: the whole picture a little, and each shape's own edges)
                    let light = 1.1 - 0.26 * (fx + fy) / 128.0;
                    let lit = ((sd(*p, fx - 3.0, fy - 3.0) + 2.6) / 3.0).clamp(0.0, 1.0);
                    let shade = ((sd(*p, fx + 3.0, fy + 3.0) + 2.6) / 3.0).clamp(0.0, 1.0);
                    for k in 0..3 {
                        let mut v = base[k] * light;
                        v = v * (1.0 - 0.3 * shade) + (1.0 - v) * 0.3 * lit * (1.0 - shade);
                        col[k] = col[k] * (1.0 - fill) + v.clamp(0.0, 1.0) * fill;
                    }
                    alpha = alpha + fill * (1.0 - alpha);
                }
            }
            let i = ((y * N + x) * 4) as usize;
            data[i] = (col[0] * 255.0) as u8;
            data[i + 1] = (col[1] * 255.0) as u8;
            data[i + 2] = (col[2] * 255.0) as u8;
            data[i + 3] = (alpha.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    let mut img = Image::new(Extent3d { width: N, height: N, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD);
    img.sampler = ImageSampler::linear();
    img
}

/// How far down a shape reaches.
fn bottom(p: P) -> f32 {
    match p {
        P::Circle(_, y, r) => y + r,
        P::Ellipse(_, y, _, ry) => y + ry,
        P::Rect(_, _, _, y1, _) => y1,
        P::Line(_, y0, _, y1, w) => y0.max(y1) + w,
        P::Tri(_, y0, _, y1, _, y2) => y0.max(y1).max(y2),
    }
}

#[derive(Resource, Default)]
pub struct Icons(HashMap<Item, Handle<Image>>, Option<Handle<Image>>, HashMap<Sign, Handle<Image>>);

impl Icons {
    pub fn sign(&mut self, images: &mut Assets<Image>, s: Sign) -> Handle<Image> {
        self.2.entry(s).or_insert_with(|| images.add(paint_sign(s))).clone()
    }
    pub fn heart(&mut self, images: &mut Assets<Image>) -> Handle<Image> {
        self.1.get_or_insert_with(|| images.add(paint_heart())).clone()
    }

    pub fn get(&mut self, images: &mut Assets<Image>, item: Item) -> Handle<Image> {
        self.0.entry(item).or_insert_with(|| images.add(paint(item))).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heart_is_filled_in_the_middle_and_free_at_the_edge() {
        let img = paint_heart();
        let data = img.data.as_ref().unwrap();
        // (given in the 64-wide square the shapes are drawn in)
        let a = |x: u32, y: u32| data[((y * N / 64 * N + x * N / 64) * 4 + 3) as usize];
        assert!(a(32, 36) > 250 && a(22, 25) > 250 && a(42, 25) > 250);
        assert!(a(32, 4) < 10 && a(2, 60) < 10 && a(60, 60) < 10);
    }

    #[test]
    fn every_sign_has_something_in_it() {
        for s in Sign::ALL {
            let img = paint_sign(s);
            let data = img.data.as_ref().unwrap();
            assert!(data.chunks(4).filter(|p| p[3] > 128).count() > 400, "{s:?}");
            for x in 0..N {
                assert!(data[(x * 4 + 3) as usize] < 200 && data[(((N - 1) * N + x) * 4 + 3) as usize] < 200, "{s:?} touches the edge");
            }
        }
    }

    #[test]
    fn every_icon_has_something_in_it() {
        for it in Item::ALL {
            let img = paint(*it);
            let data = img.data.as_ref().unwrap();
            let opaque = data.chunks(4).filter(|p| p[3] > 128).count();
            assert!(opaque > 300, "{it:?} is nearly empty ({opaque})");
            // (nothing touches the picture's edge)
            for x in 0..N {
                for y in [0, N - 1] {
                    assert!(data[((y * N + x) * 4 + 3) as usize] < 200, "{it:?} touches the edge");
                }
            }
        }
    }

    /// `EMBERVILLAGE_ICON_SHEET=/path cargo test icon_sheet -- --ignored` writes every picture as raw RGBA to look at.
    #[test]
    #[ignore]
    fn icon_sheet() {
        let Ok(dir) = std::env::var("EMBERVILLAGE_ICON_SHEET") else { return };
        let mut all = Vec::new();
        for it in Item::ALL {
            all.extend_from_slice(paint(*it).data.as_ref().unwrap());
        }
        for s in Sign::ALL {
            all.extend_from_slice(paint_sign(s).data.as_ref().unwrap());
        }
        std::fs::write(format!("{dir}/icons.rgba"), all).unwrap();
    }
}
