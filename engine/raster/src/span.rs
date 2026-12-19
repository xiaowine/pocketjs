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

#[cfg(all(pocket_simd_backend = "armv7a_neon", pocket_simd_blend))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct LinearColumn {
    pub x0: u16,
    pub x1: u16,
    pub fx: u16,
}
#[cfg(pocket_simd_blend)]
pub(super) const MIN_BLEND: usize = backend::MIN_BLEND;
#[cfg(pocket_simd_fill)]
pub(super) const MIN_FILL: usize = backend::MIN_FILL;

#[cfg(all(pocket_simd_backend = "armv7a_neon", pocket_simd_blend))]
#[inline]
pub(super) unsafe fn linear_rgba8(
    pixels: *const u8,
    row0: usize,
    row1: usize,
    columns: *const LinearColumn,
    count: usize,
    fy: u32,
    colors: *mut u32,
) -> usize {
    // SAFETY: forwarded to the NEON backend; the caller establishes slice
    // bounds for all coordinates and the output batch.
    unsafe { backend::linear_rgba8(pixels, row0, row1, columns, count, fy, colors) }
}

#[cfg(all(pocket_simd_backend = "armv7a_neon", pocket_simd_blend))]
#[inline]
pub(super) unsafe fn linear_horiz_rgba8(
    pixels: *const u8,
    row0: usize,
    columns: *const LinearColumn,
    count: usize,
    colors: *mut u32,
) -> usize {
    // SAFETY: forwarded to the NEON backend; caller establishes slice bounds.
    unsafe { backend::linear_horiz_rgba8(pixels, row0, columns, count, colors) }
}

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
    // u16 slices have the exact same byte representation and weaker alignment as u8.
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
pub(super) fn blend_prefix<const ARGB: bool>(dst: &mut [u8], src: &[[u8; 4]]) -> usize {
    backend::blend::<ARGB>(dst.as_chunks_mut::<4>().0, src)
}

#[cfg(pocket_simd_modulate)]
#[inline]
pub(super) fn modulate_tail(colors: &mut [u32], tint: [u32; 4]) -> &mut [u32] {
    let done = backend::modulate(colors, tint);
    &mut colors[done..]
}
