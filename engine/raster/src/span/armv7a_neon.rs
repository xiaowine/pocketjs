//! Little-endian ARMv7-A NEON. The host enables and preserves SIMD state.
//! Keep AAPCS32, block sizes and measured crossover points in this module.

mod kernels;
mod nearest;
pub(crate) use nearest::Nearest;
#[cfg(pocket_simd_blend)]
mod linear;

const LANES: usize = 8;
pub(super) const MIN_FILL: usize = LANES;
pub(super) const MIN_BLEND: usize = 2 * LANES;
const MIN_MODULATE: usize = 2 * LANES;
#[cfg(pocket_simd_blend)]
#[inline]
pub(super) unsafe fn linear_rgba8(
    pixels: *const u8,
    row0: usize,
    row1: usize,
    columns: *const super::LinearColumn,
    count: usize,
    fy: u32,
    colors: *mut u32,
) -> usize {
    if count < LANES {
        return 0;
    }
    // SAFETY: caller guarantees all clamped texel coordinates and `count`
    // valid source and destination entries; the kernel reads no padding.
    unsafe { linear::linear_rgba8(pixels, row0, row1, columns, count, fy, colors) }
}

#[cfg(pocket_simd_blend)]
#[inline]
pub(super) unsafe fn linear_horiz_rgba8(
    pixels: *const u8,
    row0: usize,
    columns: *const super::LinearColumn,
    count: usize,
    colors: *mut u32,
) -> usize {
    if count < LANES {
        return 0;
    }
    // SAFETY: same preconditions as `linear_rgba8`.
    unsafe { linear::linear_horiz_rgba8(pixels, row0, columns, count, colors) }
}

#[inline]
pub(super) fn fill(pixels: &mut [[u8; 4]], color: [u8; 4]) -> usize {
    if pixels.len() < MIN_FILL {
        return 0;
    }
    let blocks = pixels.len() / LANES;
    // SAFETY: NEON is enabled and each complete block reads and writes
    // exactly 32 bytes of the exclusively borrowed destination, byte aligned.
    unsafe {
        kernels::fill(
            pixels.as_mut_ptr().cast(),
            blocks,
            u32::from_le_bytes(color),
        )
    };
    blocks * LANES
}

#[inline]
pub(super) fn blend<const ARGB: bool>(pixels: &mut [[u8; 4]], colors: &[[u8; 4]]) -> usize {
    let len = colors.len().min(pixels.len());
    if len < MIN_BLEND {
        return 0;
    }
    let blocks = len / LANES;
    let kernel = if ARGB {
        kernels::blend_argb
    } else {
        kernels::blend_rgba
    };
    // SAFETY: NEON is enabled, both slices cover every complete block and
    // cannot overlap. Only the destination is written, with byte alignment.
    unsafe { kernel(pixels.as_mut_ptr().cast(), colors.as_ptr().cast(), blocks) };
    blocks * LANES
}

#[inline]
pub(super) fn modulate(colors: &mut [u32], [r, g, b, a]: [u32; 4]) -> usize {
    if colors.len() < MIN_MODULATE {
        return 0;
    }
    let blocks = colors.len() / LANES;
    // SAFETY: NEON is enabled and both kernels operate in-place on exactly
    // eight packed little-endian RGBA words per block, with blocks > 0.
    unsafe {
        if r == 255 && g == 255 && b == 255 {
            kernels::alpha(colors.as_mut_ptr(), blocks, a);
        } else {
            let tint = u32::from_le_bytes([r as u8, g as u8, b as u8, a as u8]);
            kernels::modulate(colors.as_mut_ptr(), blocks, tint);
        }
    }
    blocks * LANES
}

#[inline]
pub(super) fn coverage(dst: &mut [[u8; 4]], src: &[u8], color: [u8; 4]) -> usize {
    let blocks = dst.len().min(src.len()) / LANES;
    if blocks == 0 {
        return 0;
    }
    let kernel = if color[3] == 255 {
        kernels::coverage_opaque
    } else {
        kernels::coverage
    };
    // SAFETY: Each block reads eight coverage bytes and accesses exactly
    // eight disjoint destination pixels. All accesses are byte aligned.
    unsafe {
        kernel(
            dst.as_mut_ptr().cast(),
            src.as_ptr(),
            blocks,
            u32::from_le_bytes(color),
        )
    };
    blocks * LANES
}

#[inline]
pub(super) fn expand_565(dst: &mut [u8], src: &[u8], swap: bool) -> usize {
    let blocks = (src.len() / 2).min(dst.len() / 4) / LANES;
    if blocks == 0 {
        return 0;
    }
    // SAFETY: Each block reads 16 bytes and writes 32, with byte alignment.
    unsafe { kernels::expand_565(dst.as_mut_ptr(), src.as_ptr(), blocks, swap) };
    blocks * LANES
}

#[inline]
pub(super) fn blend_565(dst: &mut [u8], src: &[[u8; 4]]) -> usize {
    let len = (dst.len() / 2).min(src.len());
    if len < MIN_BLEND {
        return 0;
    }
    let blocks = len / LANES;
    // SAFETY: Each block reads 32 source bytes and accesses 16 disjoint
    // little-endian RGB565 destination bytes, with byte alignment.
    unsafe { kernels::blend_565(dst.as_mut_ptr(), src.as_ptr().cast(), blocks) };
    blocks * LANES
}

// Each pair of products holds four 64-bit numerators. Unzip their
// high halves, then shift all channels by the same negative exponent.
#[inline]
pub(super) fn gouraud(
    out: &mut [u32],
    num: &mut [u32; 4],
    step: &[u32; 4],
    magic: u32,
    shift: u32,
) {
    if out.is_empty() {
        return;
    }
    // SAFETY: Nonempty out, one word per iteration. Both numerator and step
    // arrays remain valid for the duration of the loop. `q0-q3` and `q8-q12`
    // are caller-saved AAPCS32 NEON registers.
    unsafe {
        core::arch::asm!(
            "vld1.32 {{q0}}, [{num}]",
            "vld1.32 {{q1}}, [{step}]",
            "vdup.32 d16, {magic}",
            "vdup.32 q9, {shift}",
            "2:",
            "vmull.u32 q2, d0, d16",
            "vmull.u32 q3, d1, d16",
            "vadd.i32 q0, q0, q1",
            "vuzp.32 q2, q3",
            "vshl.u32 q10, q3, q9",
            "vmovn.i32 d22, q10",
            "vmovn.i16 d24, q11",
            "subs {n}, {n}, #1",
            "vst1.32 {{d24[0]}}, [{dst}]!",
            "bne 2b",
            "vst1.32 {{q0}}, [{num}]",
            num = in(reg) num.as_mut_ptr(),
            step = in(reg) step.as_ptr(),
            magic = in(reg) magic,
            shift = in(reg) shift.wrapping_neg(),
            n = inout(reg) out.len() => _,
            dst = inout(reg) out.as_mut_ptr() => _,
            out("q0") _,
            out("q1") _,
            out("q2") _,
            out("q3") _,
            out("q8") _,
            out("q9") _,
            out("q10") _,
            out("q11") _,
            out("q12") _,
            options(nostack)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernels_leave_the_partial_block_to_the_caller() {
        let mut pixels = [[1, 2, 3, 4]; 33];
        let mut colors = [0x80402010; 33];
        let done = pixels.len() / LANES * LANES;
        assert_eq!(fill(&mut pixels, [6, 5, 4, 127]), done);
        let src = [0x80402010u32.to_le_bytes(); 33];
        assert_eq!(blend::<false>(&mut pixels, &src), done);
        assert_eq!(modulate(&mut colors, [1, 2, 3, 4]), done);
        let cov = [0x80u8; 33];
        assert_eq!(coverage(&mut pixels, &cov, [6, 5, 4, 255]), done);
        assert_eq!(coverage(&mut pixels, &cov, [6, 5, 4, 127]), done);
        let src16 = [0x5au8; 66];
        let mut dst565 = [0x3cu8; 66];
        assert_eq!(expand_565(pixels.as_flattened_mut(), &src16, false), done);
        assert_eq!(blend_565(&mut dst565, &src), done);
        assert_eq!(dst565[done * 2], 0x3c);
        assert_eq!(dst565[done * 2 + 1], 0x3c);
        assert_eq!(pixels[done], [1, 2, 3, 4]);
        assert_eq!(colors[done], 0x80402010);
    }
}
