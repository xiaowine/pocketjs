//! Optional row kernels. The rasterizer's portable operations handle short
//! spans, partial blocks and targets without a matching backend.

#[cfg(pocket_simd_backend = "armv7a_neon")]
mod armv7a_neon;
#[cfg(pocket_simd_blend)]
#[inline]
pub(super) fn coverage_prefix(dst: &mut [u8], src: &[u8], color: [u8; 4]) -> usize {
    backend::coverage(dst.as_chunks_mut::<4>().0, src, color)
}

#[cfg(test)]
mod tests;
#[cfg(all(test, any(pocket_simd_fill, pocket_simd_blend, pocket_simd_modulate)))]
mod timing;

#[cfg(pocket_simd_backend = "armv7a_neon")]
use armv7a_neon as backend;
#[cfg(pocket_simd_blend)]
pub(super) use backend::Nearest;

#[cfg(pocket_simd_linear)]
pub(super) use backend::linear;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct LinearColumn {
    pub x0: u16,
    pub x1: u16,
    pub fx: u16,
}
#[cfg(pocket_simd_blend)]
pub(super) const MIN_BLEND: usize = backend::MIN_BLEND;
#[cfg(pocket_simd_fill)]
pub(super) const MIN_FILL: usize = backend::MIN_FILL;
#[cfg(pocket_simd_modulate)]
pub(super) const MIN_MODULATE: usize = backend::MIN_MODULATE;

#[cfg(pocket_simd_blend)]
#[inline]
pub(super) fn expand_565<'d, 's>(
    dst: &'d mut [u8],
    src: &'s [u8],
    swap: bool,
) -> (&'d mut [u8], &'s [u8]) {
    let done = backend::expand_565(dst, src, swap);
    (&mut dst[4 * done..], &src[2 * done..])
}

#[cfg(pocket_simd_blend)]
#[inline]
pub(super) fn blend_565(dst: &mut [u16], src: &[[u8; 4]]) -> usize {
    // SAFETY: little-endian backend invariant is enforced by build.rs;
    // The byte view requires less alignment than the original u16 slice.
    const { assert!(cfg!(target_endian = "little")) };
    let bytes = unsafe { core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast(), dst.len() * 2) };
    backend::blend_565(bytes, src)
}

#[cfg(pocket_simd_blend)]
#[inline]
pub(super) fn blend_565_bytes(dst: &mut [u8], src: &[[u8; 4]]) -> usize {
    backend::blend_565(dst, src)
}

#[cfg(pocket_simd_blend)]
#[inline]
pub(super) fn gouraud(
    out: &mut [u32],
    num: &mut [u32; 4],
    step: &[u32; 4],
    magic: u32,
    shift: u32,
) {
    backend::gouraud(out, num, step, magic, shift)
}

#[cfg(pocket_simd_blend)]
#[inline]
pub(super) fn gouraud_blend<const ARGB: bool>(
    dst: &mut [u8],
    num: &mut [u32; 4],
    step: &[u32; 4],
    magic: u32,
    shift: u32,
    const_alpha: u32,
) -> usize {
    backend::gouraud_blend::<ARGB>(
        dst.as_chunks_mut::<4>().0,
        num,
        step,
        magic,
        shift,
        const_alpha,
    )
}

/// The caller has already handled transparent and opaque fills. Pass the
/// colour in destination order so both formats share one long-row kernel.
#[cfg(pocket_simd_fill)]
#[inline(never)]
pub(super) fn fill(dst: &mut [u8], color: [u8; 4]) {
    let done = backend::fill(dst.as_chunks_mut::<4>().0, color);
    if done * 4 != dst.len() {
        let [r, g, b, a] = color.map(u32::from);
        super::blend_rgba_fill_portable::<false>(&mut dst[done * 4..], r, g, b, a);
    }
}

#[cfg(pocket_simd_blend)]
#[inline]
pub(super) fn rgba_bytes(colors: &[u32]) -> &[[u8; 4]] {
    // SAFETY: DrawList words have RGBA byte order on little-endian targets.
    // [u8; 4] has the same size as u32, weaker alignment and no invalid bits.
    const { assert!(cfg!(target_endian = "little")) };
    unsafe { core::slice::from_raw_parts(colors.as_ptr().cast(), colors.len()) }
}

#[cfg(pocket_simd_blend)]
#[inline]
pub(super) fn blend_colors<const ARGB: bool>(dst: &mut [u8], colors: &[u32]) -> usize {
    // Reduce alpha in packed words, without deinterleaving the color channels.
    // Check both endpoints before scanning a potentially transparent row.
    let len = colors.len();
    if (colors[0] | colors[len - 1]) >> 24 == 0
        && colors.iter().fold(0, |bits, &c| bits | c) >> 24 == 0
    {
        return len;
    }
    blend_prefix::<ARGB>(dst, rgba_bytes(colors))
}

#[cfg(pocket_simd_blend)]
#[inline]
pub(super) fn blend_prefix<const ARGB: bool>(dst: &mut [u8], src: &[[u8; 4]]) -> usize {
    backend::blend::<ARGB>(dst.as_chunks_mut::<4>().0, src)
}

#[cfg(pocket_simd_modulate)]
#[inline]
pub(super) fn modulate_tail(colors: &mut [u32], tint: [u32; 4]) -> &mut [u32] {
    let done = backend::modulate(colors, tint);
    &mut colors[done..]
}
