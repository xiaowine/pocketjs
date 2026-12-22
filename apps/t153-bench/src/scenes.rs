use pocket_drivers::{FontView, PixelFormat, Rect, RenderResources, Surface, TexView};
use pocket_raster::{render_surface, render_surface_regions};
use pocket_spec::{draw_op as op, tex_format};
use std::{env, f32::consts::TAU, fs};
const W: usize = 1080;
const H: usize = 1920;
const BYTES: usize = W * H * 4;
const N: usize = 24;
struct Font {
    w: u32,
    h: u32,
    adv: Vec<u8>,
    data: Vec<u8>,
}
struct Image {
    w: u32,
    h: u32,
    linear: bool,
    data: Vec<u8>,
}
struct Assets {
    fonts: Vec<Font>,
    images: Vec<Image>,
}
fn u(data: &mut &[u8]) -> u32 {
    let (v, rest) = data.split_at(4);
    *data = rest;
    u32::from_le_bytes(v.try_into().unwrap())
}
fn take(data: &mut &[u8], n: usize) -> Vec<u8> {
    let (a, b) = data.split_at(n);
    *data = b;
    a.to_vec()
}
impl Assets {
    fn new() -> Self {
        let bytes = fs::read("scene.bin").unwrap();
        let mut data = bytes.as_slice();
        let fonts = (0..u(&mut data))
            .map(|_| {
                let w = u(&mut data);
                let h = u(&mut data);
                Font {
                    w,
                    h,
                    adv: take(&mut data, 95),
                    data: take(&mut data, (w * h * 4 * 95) as usize),
                }
            })
            .collect();
        let images = (0..u(&mut data))
            .map(|_| {
                let w = u(&mut data);
                let h = u(&mut data);
                let linear = u(&mut data) != 0;
                Image {
                    w,
                    h,
                    linear,
                    data: take(&mut data, (w * h * 4) as usize),
                }
            })
            .collect();
        assert!(data.is_empty());
        Self { fonts, images }
    }
}
impl RenderResources for Assets {
    fn viewport(&self) -> (f32, f32) {
        (540., 960.)
    }
    fn raster_revision(&self) -> u64 {
        0
    }
    fn texture(&self, id: i32) -> Option<TexView<'_>> {
        let m = self.images.get(id as usize)?;
        Some(TexView {
            w: m.w,
            h: m.h,
            format: tex_format::RGBA8,
            linear: m.linear,
            palette: None,
            pixels: &m.data,
        })
    }
    fn font_atlas(&self, id: u8) -> Option<FontView<'_>> {
        let f = self.fonts.get(id as usize)?;
        Some(FontView {
            cell_w: f.w,
            cell_h: f.h,
            raster_density: 2,
            glyph_count: 95,
            bitmap: &f.data,
        })
    }
}
fn xy(x: i32, y: i32) -> u32 {
    x as u16 as u32 | ((y as u16 as u32) << 16)
}
fn c(x: u32) -> u32 {
    a(x, 255)
}
fn a(x: u32, alpha: u32) -> u32 {
    (x & 255) << 16 | (x & 0xff00) | (x >> 16 & 255) | (alpha << 24)
}
const WHITE: u32 = 0xf9faf8;
const MINT: u32 = 0xbaff68;
const BLUE: u32 = 0x72bfff;
const GRAY: u32 = 0x99a4a8;
const DARK: u32 = 0x101718;
struct Paint<'a> {
    r: &'a Assets,
    w: Vec<u32>,
    ops: usize,
}
impl Paint<'_> {
    fn push(&mut self, words: &[u32]) {
        self.w.extend_from_slice(words);
        self.ops += 1;
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, col: u32) {
        if w > 0 && h > 0 {
            self.push(&[op::RECT, xy(x, y), xy(w, h), col]);
        }
    }
    fn grad(&mut self, x: i32, y: i32, w: i32, h: i32, top: u32, bot: u32) {
        self.push(&[op::GRAD_RECT, xy(x, y), xy(w, h), top, bot, 1]);
    }
    fn round(&mut self, x: i32, y: i32, w: i32, h: i32, r: i32, col: u32) {
        let r = r.min(w / 2).min(h / 2);
        self.rect(x, y + r, w, h - 2 * r, col);
        for i in 0..r {
            let v = r as f32 - i as f32 - 0.5;
            let k = r - ((r * r) as f32 - v * v).sqrt().round() as i32;
            self.rect(x + k, y + i, w - 2 * k, 1, col);
            self.rect(x + k, y + h - i - 1, w - 2 * k, 1, col);
        }
    }
    fn dot(&mut self, x: i32, y: i32, r: i32, col: u32) {
        self.round(x - r, y - r, r * 2, r * 2, r, col);
    }
    fn text(&mut self, x: i32, y: i32, s: &str, slot: usize, col: u32) {
        let f = &self.r.fonts[slot];
        let mut at = x;
        self.push(&[op::GLYPH_RUN, (s.len() as u32) << 16 | slot as u32, col]);
        for b in s.bytes() {
            let z = (b - 32) as usize;
            self.w.extend([xy(at, y), z as u32]);
            at += f.adv[z] as i32;
        }
    }
    fn pic(&mut self, id: u32, x: i32, y: i32, w: i32, h: i32, tint: u32) {
        self.push(&[
            op::TEX_QUAD,
            id,
            xy(x, y),
            xy(w, h),
            0,
            0,
            1f32.to_bits(),
            1f32.to_bits(),
            tint,
        ]);
    }
    fn tri(&mut self, x: (i32, i32), y: (i32, i32), z: (i32, i32), co: [u32; 3]) {
        self.push(&[
            op::TRI,
            xy(x.0, x.1),
            xy(y.0, y.1),
            xy(z.0, z.1),
            co[0],
            co[1],
            co[2],
        ]);
    }
    fn line(&mut self, p: (i32, i32), q: (i32, i32), col: u32) {
        let (x, y) = p;
        let (u, v) = q;
        self.tri((x, y), (x, y + 3), (u, v), [col; 3]);
        self.tri((x, y + 3), (u, v + 3), (u, v), [col; 3]);
    }
    fn start(&mut self, k: usize, t: f32) {
        self.w.clear();
        self.ops = 0;
        match k {
            0 | 1 => self.dash(t),
            2 => self.feed(t),
            3 => self.music(t),
            _ => unreachable!(),
        }
    }
    fn dash(&mut self, t: f32) {
        self.rect(0, 0, 540, 960, c(DARK));
        self.dot(36, 43, 10, c(MINT));
        self.dot(36, 43, 5, c(DARK));
        self.text(55, 30, "PACE LAB", 2, c(WHITE));
        self.text(412, 34, "RUN / 08", 5, c(GRAY));
        self.text(25, 92, "Morning run", 3, c(WHITE));
        self.text(26, 138, "Riverside loop  /  06:40 - 07:18", 1, c(GRAY));
        self.round(24, 190, 492, 300, 22, c(0x1b2626));
        self.text(46, 208, "HEART RATE", 0, c(GRAY));
        self.dot(444, 223, 4, c(MINT));
        self.text(454, 214, "LIVE", 0, c(MINT));
        let hr = 149 + (5. * t.sin()).round() as i32;
        self.text(43, 233, &hr.to_string(), 4, c(WHITE));
        self.text(160, 266, "bpm", 2, c(MINT));
        for j in 0..4 {
            self.rect(46, 315 + j * 40, 448, 1, c(0x354442));
        }
        let curve = |i: i32| {
            let q = i as f32 * 0.22 + t;
            let y = 375. + 22. * q.sin() + 14. * (2.3 * q).cos() + 8. * (4.8 * q - t).sin()
                - i as f32 * 0.36;
            (46 + 4 * i, y as i32)
        };
        for i in 0..110 {
            let p = curve(i);
            let q = curve(i + 1);
            let hi = a(0x8fef75, 100);
            let lo = a(0x8fef75, 0);
            self.tri(p, q, (p.0, 435), [hi, hi, lo]);
            self.tri(q, (q.0, 435), (p.0, 435), [hi, lo, lo]);
            self.line(p, q, c(MINT));
        }
        let (x, y) = curve(110);
        self.dot(x, y, 10, a(MINT, 64));
        self.dot(x, y, 5, c(MINT));
        self.text(46, 450, "06:40", 0, c(GRAY));
        self.text(246, 450, "06:59", 0, c(GRAY));
        self.text(449, 450, "07:18", 0, c(GRAY));
        for (i, (tag, n, unit, color)) in [
            ("DISTANCE", "6.42", "km", MINT),
            ("PACE", "5:54", "/km", BLUE),
        ]
        .iter()
        .enumerate()
        {
            let x = 24 + 252 * i as i32;
            self.round(x, 504, 240, 134, 20, c(0x1b2626));
            self.text(x + 22, 522, tag, 0, c(GRAY));
            self.text(x + 20, 548, n, 4, c(*color));
            self.text(x + 153, 580, unit, 1, c(GRAY));
        }
        self.round(24, 652, 492, 210, 20, c(0x1b2626));
        self.text(46, 670, "Stride rhythm", 2, c(WHITE));
        self.text(395, 675, "168 spm", 5, c(BLUE));
        for i in 0..56 {
            let h = 32
                + (18. * (i as f32 * 0.35 + t * 2.).sin() + 11. * (i as f32 * 0.72 - t).cos())
                    as i32;
            self.round(
                46 + i * 8,
                772 - h,
                5,
                2 * h,
                2,
                if i % 7 == 0 { c(MINT) } else { c(BLUE) },
            );
        }
        self.round(24, 887, 492, 50, 24, c(MINT));
        self.text(200, 897, "View session", 2, c(DARK));
    }
    fn feed(&mut self, t: f32) {
        self.rect(0, 0, 540, 960, c(0xf6f3ee));
        self.text(24, 23, "FIELD NOTES", 0, c(0x7e6b57));
        self.text(24, 49, "Japan by rail", 3, c(0x202122));
        self.round(407, 42, 109, 39, 19, c(0x202122));
        self.text(428, 51, "5 stops", 1, c(WHITE));
        self.rect(24, 110, 492, 1, c(0xd5cfc3));
        let top = 128 - (310. * (1. - t.cos())) as i32;
        self.push(&[op::SCISSOR, xy(0, 119), xy(540, 756)]);
        for (i, (s, u)) in [
            ("Kamakura", "Coastline  /  09:15"),
            ("Akihabara", "Electric town  /  14:20"),
            ("After hours", "Corner store  /  19:05"),
            ("Marunouchi", "City lights  /  21:40"),
            ("Suga Hill", "The old steps  /  08:50"),
        ]
        .iter()
        .enumerate()
        {
            let y = top + 352 * i as i32;
            if y > 876 || y + 346 < 119 {
                continue;
            }
            self.pic(i as u32, 24, y, 492, 256, u32::MAX);
            self.grad(24, y + 112, 492, 124, a(0x101723, 0), a(0x101723, 125));
            self.round(40, y + 17, 70, 32, 16, a(0x151824, 195));
            self.text(51, y + 24, &format!("0{} / 5", i + 1), 0, c(WHITE));
            self.text(25, y + 268, s, 6, c(0x232325));
            self.text(25, y + 305, u, 1, c(0x766e66));
            self.dot(492, y + 291, 20, c(0xe7e1d7));
            self.text(485, y + 275, ">", 2, c(0x292b2c));
        }
        self.push(&[op::SCISSOR_POP]);
        self.rect(0, 875, 540, 85, c(0x222429));
        for (i, l) in ["Stories", "Routes", "Saved"].iter().enumerate() {
            let x = 44 + 174 * i as i32;
            if i == 0 {
                self.round(21, 894, 122, 45, 21, c(0xffbd79));
            }
            self.text(
                x + 6,
                904,
                l,
                1,
                if i == 0 { c(0x201f20) } else { c(0xb9b5b0) },
            );
        }
    }
    fn music(&mut self, t: f32) {
        self.grad(0, 0, 540, 960, c(0x522f45), c(0x171423));
        self.text(25, 30, "STEREO  /  03", 5, c(0xffbea2));
        self.text(390, 30, "NOW PLAYING", 0, c(0xf6e5db));
        self.pic(1, 24, 93, 492, 256, a(0xffbadc, 125));
        self.grad(24, 142, 492, 203, a(0x382336, 0), c(0x382336));
        let (sn, cs) = t.sin_cos();
        let pt = |u: f32, v: f32| {
            let x = (u - 0.5) * 338.;
            let y = (v - 0.5) * 338.;
            [
                xy(
                    (270. + cs * x - sn * y).round() as i32,
                    (271. + sn * x + cs * y).round() as i32,
                ),
                u.to_bits(),
                v.to_bits(),
            ]
        };
        for tri in [
            [pt(0., 0.), pt(1., 0.), pt(1., 1.)],
            [pt(0., 0.), pt(1., 1.), pt(0., 1.)],
        ] {
            self.push(&[op::TEX_TRI, 5]);
            for p in tri {
                self.w.extend(p);
            }
            self.w.push(0xffffffff);
        }
        self.text(26, 463, "Night Platform", 3, c(WHITE));
        self.text(26, 505, "Aoi  /  Transit Tapes", 1, c(0xd5becc));
        self.dot(474, 492, 30, c(0xffad85));
        self.rect(465, 481, 6, 22, c(0x27182c));
        self.rect(477, 481, 6, 22, c(0x27182c));
        for i in 0..70 {
            let k = i as f32;
            let h = 7
                + ((k * 0.4 + t).sin().abs() * 14. + (k * 1.82 + 2. * t).cos().abs() * 13.) as i32;
            self.round(
                27 + 7 * i,
                594 - h,
                4,
                2 * h,
                2,
                if k < 25. + 12. * t.sin() {
                    c(0xffad85)
                } else {
                    c(0x816078)
                },
            );
        }
        self.text(26, 642, "01:42", 0, c(0xdbcdd5));
        self.text(471, 642, "04:51", 0, c(0xdbcdd5));
        self.text(25, 695, "Up next", 2, c(WHITE));
        self.rect(26, 733, 488, 1, a(WHITE, 45));
        for (j, (name, by, time)) in [
            ("Glass Houses", "Sonar Club", "03:48"),
            ("Eastbound", "Mira Ito", "04:10"),
        ]
        .iter()
        .enumerate()
        {
            let y = 753 + 90 * j as i32;
            self.pic(7 + j as u32, 26, y, 60, 60, u32::MAX);
            self.text(105, y + 1, name, 2, c(WHITE));
            self.text(105, y + 31, by, 1, c(0xd9bfcd));
            self.text(463, y + 18, time, 5, c(0xffbea2));
        }
    }
}
fn draw(p: &mut Paint, k: usize, i: usize, buf: &mut [u8], full: bool) {
    p.start(k, (i % N) as f32 * TAU / N as f32);
    let mut surf = Surface::new(
        buf,
        Rect::new(0, 0, W as u32, H as u32),
        W * 4,
        PixelFormat::Argb8888,
    )
    .unwrap();
    if k == 1 && !full {
        render_surface_regions(
            p.r,
            &p.w,
            &mut surf,
            2,
            &[Rect::new(72, 464, 936, 426), Rect::new(76, 1412, 920, 264)],
        )
        .unwrap();
    } else {
        render_surface(p.r, &p.w, &mut surf, 2).unwrap();
    }
}
#[cfg(feature = "kms")]
mod fast_drm;
#[cfg(feature = "kms")]
fn display(p: &mut Paint, names: [&str; 4], n: usize) {
    use fast_drm::{ZeroCopyDrmDisplay, EVENTS};
    use pocket_drivers::{DisplayOutput, Target};
    use std::time::Instant;
    let mut d = ZeroCopyDrmDisplay::open("/dev/dri/card0", [1080, 1920]).unwrap();
    println!("DRM,{}", d.buffer_count());
    EVENTS.lock().unwrap().reserve(n + 16);
    let area = Rect::new(0, 0, 1080, 1920);
    let partial = [Rect::new(72, 464, 936, 426), Rect::new(76, 1412, 920, 264)];
    for (k, name) in names.iter().enumerate() {
        let mut initialized = [false; 4];
        let mut samples = Vec::with_capacity(n);
        let mut start = Instant::now();
        for i in 0..n + 6 {
            if i == 6 {
                d.finish().unwrap();
                let mut ev = EVENTS.lock().unwrap();
                let last = *ev.last().unwrap();
                ev.clear();
                ev.push(last);
                start = Instant::now();
            }
            let id = d.frame_identity().unwrap().unwrap().buffer as usize;
            let full = k != 1 || !initialized[id];
            initialized[id] = true;
            let t = Instant::now();
            if let Target::CpuVisible(mut surf) = d.acquire(area).unwrap() {
                draw(p, k, (i + N - 6) % N, surf.pixels_mut(), full);
            } else {
                panic!("Missing surface");
            }
            let render = t.elapsed().as_nanos();
            let token = d
                .flush(if full {
                    std::slice::from_ref(&area)
                } else {
                    &partial
                })
                .unwrap();
            d.wait(token).unwrap();
            if i >= 6 {
                samples.push((render, full));
            }
        }
        d.finish().unwrap();
        let ns = start.elapsed().as_nanos();
        let mut events = EVENTS.lock().unwrap();
        assert_eq!(events.len(), n + 1);
        println!("PRESENT,{name},{n},{ns},{},{}", events[0].0, events[0].1);
        for (i, ((render, full), pair)) in samples.iter().zip(events.windows(2)).enumerate() {
            println!(
                "FLIP,{name},{i},{render},{},{},{},{},{}",
                pair[1].0,
                pair[1].1,
                pair[1].0.wrapping_sub(pair[0].0),
                pair[1].1.saturating_sub(pair[0].1),
                u8::from(*full)
            );
        }
        events.clear();
    }
    println!("DISPLAY_OK");
}
fn main() {
    let mode = env::args().nth(1).expect("expected compare or drm");
    let r = Assets::new();
    let mut p = Paint {
        r: &r,
        w: Vec::with_capacity(10000),
        ops: 0,
    };
    let names = ["dashboard", "damage", "feed", "vinyl"];
    #[cfg(feature = "kms")]
    if mode == "drm" {
        display(&mut p, names, N * 2);
        return;
    }
    assert_eq!(mode, "compare", "build with --features kms for DRM");
    let mut buf = vec![0u8; BYTES];
    let mut check = vec![0; BYTES];
    for k in [0, 2, 3] {
        let mut prev = 0;
        for i in 0..N {
            draw(&mut p, k, i, &mut buf, true);
            if k == 0 {
                draw(&mut p, 1, i, &mut check, i == 0);
                assert_eq!(
                    buf.iter().zip(&check).position(|(a, b)| a != b),
                    None,
                    "damage mismatch {i}"
                );
            }
            let mut hash = 0u64;
            for z in buf.chunks_exact(8) {
                hash = hash
                    .rotate_left(9)
                    .wrapping_add(u64::from_le_bytes(z.try_into().unwrap()));
            }
            assert_ne!(hash, prev);
            prev = hash;
            println!("FRAME,{},{i},{},{},{hash:016x}", names[k], p.ops, p.w.len());
            if i == 5 {
                fs::write(format!("{mode}-{k}.bgra"), &buf).unwrap();
            }
        }
    }
    println!("VERIFIED");
}
