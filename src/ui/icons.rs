//! Every item's little picture, painted here from shapes (soft-edged, outlined dark, lit from the upper left), once
//! and kept.

use crate::game::items::{Item, Shape};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

const N: u32 = 64;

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

pub fn paint(item: Item) -> Image {
    let d = item.def();
    paint_shapes(&shapes(d.shape, d.color, d.accent))
}

/// The friendship heart: white, so the picture can be tinted (the font has no heart in it).
pub fn paint_heart() -> Image {
    use P::*;
    paint_shapes(&[(Circle(22.0, 25.0, 12.0), 0xffffff), (Circle(42.0, 25.0, 12.0), 0xffffff), (Tri(11.0, 29.0, 53.0, 29.0, 32.0, 54.0), 0xffffff)])
}

fn paint_shapes(prims: &[(P, u32)]) -> Image {
    let mut data = vec![0u8; (N * N * 4) as usize];
    for y in 0..N {
        for x in 0..N {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut col = [0.0f32; 3];
            let mut alpha = 0.0f32;
            for (p, c) in prims {
                let dist = sd(*p, fx, fy);
                // the dark outline under the shape
                let out = (1.0 - (dist - 2.2).clamp(0.0, 1.0)).clamp(0.0, 1.0);
                if out > 0.0 {
                    let o = [0.16, 0.1, 0.06];
                    for k in 0..3 {
                        col[k] = col[k] * (1.0 - out) + o[k] * out;
                    }
                    alpha = alpha + out * (1.0 - alpha);
                }
                let fill = (0.5 - dist).clamp(0.0, 1.0);
                if fill > 0.0 {
                    let base = rgb(*c);
                    // (lit from the upper left, a soft rim of shade inside the edge)
                    let light = 1.12 - 0.32 * (fx + fy) / (2.0 * N as f32);
                    let rim = 0.85 + 0.15 * ((-dist) / 4.0).clamp(0.0, 1.0);
                    for k in 0..3 {
                        let v = (base[k] * light * rim).clamp(0.0, 1.0);
                        col[k] = col[k] * (1.0 - fill) + v * fill;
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

#[derive(Resource, Default)]
pub struct Icons(HashMap<Item, Handle<Image>>, Option<Handle<Image>>);

impl Icons {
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
        let a = |x: u32, y: u32| data[((y * N + x) * 4 + 3) as usize];
        assert!(a(32, 36) > 250 && a(22, 25) > 250 && a(42, 25) > 250);
        assert!(a(32, 4) < 10 && a(2, 60) < 10 && a(60, 60) < 10);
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
}
