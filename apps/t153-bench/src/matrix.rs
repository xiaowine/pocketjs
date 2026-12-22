use pocket_drivers::{FontView, PixelFormat, Rect, RenderResources, Surface, TexView};
use pocket_raster::{
    render_scaled, render_scaled_argb, render_scaled_premultiplied, render_scaled_rgb565,
    render_surface, render_surface_regions,
};
use pocket_spec::{draw_op as op, tex_format};
use std::{env, hint::black_box, time::Instant};
const W: usize = 256;
const H: usize = 96;
struct Assets(Vec<u8>);
impl RenderResources for Assets {
    fn viewport(&self) -> (f32, f32) {
        (W as f32, H as f32)
    }
    fn raster_revision(&self) -> u64 {
        0
    }
    fn texture(&self, _: i32) -> Option<TexView<'_>> {
        Some(TexView {
            w: 256,
            h: 96,
            format: tex_format::RGBA8,
            linear: false,
            palette: None,
            pixels: &self.0,
        })
    }
    fn font_atlas(&self, _: u8) -> Option<FontView<'_>> {
        Some(FontView {
            cell_w: 22,
            cell_h: 24,
            raster_density: 1,
            glyph_count: 16,
            bitmap: &self.0[..22 * 24 * 16],
        })
    }
}
fn xy(x: i32, y: i32) -> u32 {
    x as u16 as u32 | ((y as u16 as u32) << 16)
}
fn words(case: &str, width: i32) -> Vec<u32> {
    let mut w = vec![op::RECT, 0, xy(W as i32, H as i32), 0xff7a6221];
    if case == "text" || case == "texture" || case == "combined" {
        if case != "text" {
            w.extend([
                op::TEX_QUAD,
                0,
                0,
                xy(256, 96),
                0,
                0,
                1f32.to_bits(),
                1f32.to_bits(),
                0x80ffd090,
            ]);
        }
        if case != "texture" {
            for y in 0..4 {
                w.extend([op::GLYPH_RUN, 12 << 16, 0xb045718f]);
                for x in 0..12 {
                    w.extend([xy(x * 21, y * 24), x as u32]);
                }
            }
        }
        if case != "combined" {
            return w;
        }
    }
    if case == "gradient" {
        for x in (0..256).step_by(width as usize) {
            w.extend([
                op::GRAD_RECT,
                xy(x, 0),
                xy(width, 96),
                0x0faabbcc,
                0xf012abcd,
                2,
            ]);
        }
        return w;
    }
    let h = if case == "tiny" { 4 } else { 96 };
    let clip = case == "clipped";
    let (hi, mid, lo) = match case {
        "opaque" => (0xffbd34aa, 0xffa4b509, 0xff563271),
        "transparent" => (0x001527a0, 0x00123123, 0x00aaaaaa),
        "flat" => (0x7faabbcc, 0x7faabbcc, 0x7faabbcc),
        _ => (0xbdab17ce, 0x8552ce9c, 0x001041cf),
    };
    for y in (0..96).step_by(h as usize) {
        for x in (0..256).step_by(width as usize) {
            let x = x as i32;
            if clip {
                w.extend([op::SCISSOR, xy(x, 0), xy(width, 96)]);
            }
            let a = if clip { x - 64 } else { x };
            let b = if clip { x + width + 64 } else { x + width };
            let (p, q, r, s) = (xy(a, y), xy(b, y), xy(a, y + h), xy(b, y + h));
            if case == "sliver" {
                w.extend([op::TRI, p, s, xy(b - 1, y + h), hi, mid, lo]);
            } else {
                w.extend([op::TRI, p, q, r, hi, mid, lo, op::TRI, q, r, s, mid, lo, hi]);
            }
            if clip {
                w.push(op::SCISSOR_POP);
            }
        }
    }
    w
}
fn main() {
    let reps = env::args()
        .nth(1)
        .map_or(5, |n| n.parse::<usize>().expect("sample count"));
    assert!(
        reps > 0 && reps % 2 == 1,
        "use an odd, positive sample count"
    );
    let r = Assets(
        (0usize..W * H * 4)
            .map(|i| (i * 53 + i / 23) as u8)
            .collect(),
    );
    let mut cases = Vec::new();
    for x in [
        1, 2, 3, 4, 7, 8, 9, 12, 15, 16, 17, 23, 24, 31, 32, 48, 63, 64, 65, 96, 128, 256,
    ] {
        cases.push(("tri", x));
    }
    for case in [
        "tiny",
        "clipped",
        "sliver",
        "opaque",
        "transparent",
        "flat",
        "gradient",
        "combined",
    ] {
        for x in [8, 15, 16, 17, 64] {
            cases.push((case, x));
        }
    }
    cases.extend([("texture", 256), ("text", 22)]);
    let mut ans = Vec::new();
    for (label, format, layout) in [
        ("argb", PixelFormat::Argb8888, 0),
        ("rgba", PixelFormat::Rgba8888, 0),
        ("565", PixelFormat::Rgb565, 0),
        ("padargb", PixelFormat::Argb8888, 1),
        ("padrgba", PixelFormat::Rgba8888, 1),
        ("packedargb", PixelFormat::Argb8888, 2),
        ("packedrgba", PixelFormat::Rgba8888, 2),
        ("premult", PixelFormat::Rgba8888, 3),
        ("packed565", PixelFormat::Rgb565, 4),
    ] {
        let bpp = if format == PixelFormat::Rgb565 { 2 } else { 4 };
        let pad = usize::from(layout == 1);
        let rect = if pad == 1 {
            Rect::new(3, 5, 245, 85)
        } else {
            Rect::new(0, 0, 256, 96)
        };
        let stride = rect.width as usize * bpp + 5 * pad;
        let n = stride * (rect.height as usize - 1) + rect.width as usize * bpp;
        let mut bytes = vec![0xa5u8; n + 4];
        let mut rgb = vec![0x145du16; W * H];
        for &(case, width) in &cases {
            if layout != 0 && !matches!(width, 8 | 15 | 16 | 17 | 64 | 256 | 22) {
                continue;
            }
            if layout >= 2 && case != "tri" && case != "clipped" && case != "tiny" {
                continue;
            }
            let words = words(case, width);
            let mut run = || {
                let w = black_box(words.as_slice());
                let buf = black_box(&mut bytes[pad..pad + n]);
                match layout {
                    0 | 1 => {
                        let mut dst = Surface::new(buf, rect, stride, format).unwrap();
                        if layout == 1 {
                            render_surface_regions(
                                &r,
                                w,
                                &mut dst,
                                1,
                                &[Rect::new(5, 3, 226, 67), Rect::new(6, 71, 229, 21)],
                            )
                            .unwrap();
                        } else {
                            render_surface(&r, w, &mut dst, 1).unwrap();
                        }
                    }
                    2 => {
                        if format == PixelFormat::Argb8888 {
                            render_scaled_argb(&r, w, buf, 1)
                        } else {
                            render_scaled(&r, w, buf, 1)
                        }
                    }
                    3 => render_scaled_premultiplied(&r, w, buf, 1),
                    _ => render_scaled_rgb565(&r, w, &mut rgb, 1),
                };
            };
            run();
            let mut times = Vec::with_capacity(reps);
            for _ in 0..reps {
                let t = Instant::now();
                run();
                times.push(t.elapsed().as_nanos());
            }
            times.sort_unstable();
            let mut hash = 0u64;
            if layout == 4 {
                for &b in &rgb {
                    hash = hash.rotate_left(11).wrapping_mul(0x100000001b3) ^ b as u64;
                }
            } else {
                for &b in &bytes {
                    hash = hash.rotate_left(11).wrapping_mul(0x100000001b3) ^ b as u64;
                }
            }
            assert_eq!(&bytes[pad + n..], &[0xa5; 4][pad..]);
            if pad == 1 {
                assert_eq!(bytes[0], 0xa5);
                for row in bytes[1..1 + n].chunks_exact(stride) {
                    assert_eq!(&row[stride - 5..], &[0xa5; 5]);
                }
            }
            ans.push((label, case, width, times[reps / 2], hash));
        }
    }
    assert_eq!(ans.len(), 352);
    for (label, case, width, ns, hash) in ans {
        println!("{label},{case},{width},{ns},{hash:016x}");
    }
}
