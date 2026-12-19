//! RGBA8 bilinear and horizontal linear interpolation with 2-pixel branchless NEON.

use super::super::LinearColumn;

const ALPHA_LANES: [u8; 8] = [3, 3, 3, 3, 7, 7, 7, 7];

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
    let pairs = count / 2;
    if pairs == 0 {
        return 0;
    }
    let r0 = unsafe { pixels.add(row0 * 4) };
    let r1 = unsafe { pixels.add(row1 * 4) };
    let drow = (r1 as usize).wrapping_sub(r0 as usize);
    // SAFETY: Caller guarantees clamped column coordinates within the texture
    // and valid `count` entries in `columns` and `colors`. `vld1.32` without an
    // alignment qualifier uses byte alignment. `q0-q3` and `q8-q15` are
    // caller-saved AAPCS32 NEON registers.
    unsafe {
        core::arch::asm!(
            "vld1.8 {{d20}}, [{t1}]",
            "vdup.16 q14, {t2}",
            "rsb {t2}, {t2}, #256",
            "vdup.16 q15, {t2}",
            "2:",
            "ldrh {t1}, [{cols}, #0]",
            "ldrh {t2}, [{cols}, #6]",
            "add {t1}, {r0}, {t1}, lsl #2",
            "vld1.32 {{d0[0]}}, [{t1}]",
            "add {t1}, {t1}, {drow}",
            "vld1.32 {{d2[0]}}, [{t1}]",
            "add {t2}, {r0}, {t2}, lsl #2",
            "vld1.32 {{d0[1]}}, [{t2}]",
            "add {t2}, {t2}, {drow}",
            "vld1.32 {{d2[1]}}, [{t2}]",
            "ldrh {t1}, [{cols}, #2]",
            "ldrh {t2}, [{cols}, #8]",
            "add {t1}, {r0}, {t1}, lsl #2",
            "vld1.32 {{d1[0]}}, [{t1}]",
            "add {t1}, {t1}, {drow}",
            "vld1.32 {{d3[0]}}, [{t1}]",
            "add {t2}, {r0}, {t2}, lsl #2",
            "vld1.32 {{d1[1]}}, [{t2}]",
            "add {t2}, {t2}, {drow}",
            "vld1.32 {{d3[1]}}, [{t2}]",
            "ldrh {t1}, [{cols}, #4]",
            "ldrh {t2}, [{cols}, #10]",
            "add {cols}, {cols}, #12",
            "vmovl.u8 q2, d0",
            "vmovl.u8 q3, d1",
            "vdup.16 d24, {t1}",
            "vdup.16 d25, {t2}",
            "rsb {t1}, {t1}, #256",
            "rsb {t2}, {t2}, #256",
            "vdup.16 d26, {t1}",
            "vdup.16 d27, {t2}",
            "vmul.i16 q2, q2, q13",
            "vmla.i16 q2, q3, q12",
            "vmovl.u8 q8, d2",
            "vmovl.u8 q9, d3",
            "vshrn.i16 d4, q2, #8",
            "vmul.i16 q8, q8, q13",
            "vmla.i16 q8, q9, q12",
            "vshrn.i16 d5, q8, #8",
            "vorr d0, d0, d1",
            "vorr d2, d2, d3",
            "vorr d0, d0, d2",
            // Widen d5 before q2 overwrites (d4, d5).
            "vmovl.u8 q3, d5",
            "vmovl.u8 q2, d4",
            "vtbl.8 d0, {{d0}}, d20",
            "vmul.i16 q2, q2, q15",
            "vmla.i16 q2, q3, q14",
            "vceq.i8 d0, d0, #0",
            "vshrn.i16 d4, q2, #8",
            "vbic d4, d4, d0",
            "subs {pairs}, {pairs}, #1",
            "vst1.32 {{d4}}, [{dst}]!",
            "bne 2b",
            r0 = in(reg) r0,
            drow = in(reg) drow,
            cols = inout(reg) columns => _,
            dst = inout(reg) colors => _,
            pairs = inout(reg) pairs => _,
            t1 = inout(reg) ALPHA_LANES.as_ptr() => _,
            t2 = inout(reg) fy => _,
            out("q0") _,
            out("q1") _,
            out("q2") _,
            out("q3") _,
            out("q8") _,
            out("q9") _,
            out("d20") _,
            out("q12") _,
            out("q13") _,
            out("q14") _,
            out("q15") _,
            options(nostack)
        );
    }
    pairs * 2
}

#[inline]
pub(super) unsafe fn linear_horiz_rgba8(
    pixels: *const u8,
    row0: usize,
    columns: *const LinearColumn,
    count: usize,
    colors: *mut u32,
) -> usize {
    let pairs = count / 2;
    if pairs == 0 {
        return 0;
    }
    let r0 = unsafe { pixels.add(row0 * 4) };
    // SAFETY: Same preconditions and caller-saved register contract as `linear_rgba8`.
    unsafe {
        core::arch::asm!(
            "vld1.8 {{d20}}, [{t1}]",
            "2:",
            "ldrh {t1}, [{cols}, #0]",
            "ldrh {t2}, [{cols}, #6]",
            "add {t1}, {r0}, {t1}, lsl #2",
            "vld1.32 {{d0[0]}}, [{t1}]",
            "add {t2}, {r0}, {t2}, lsl #2",
            "vld1.32 {{d0[1]}}, [{t2}]",
            "ldrh {t1}, [{cols}, #2]",
            "ldrh {t2}, [{cols}, #8]",
            "add {t1}, {r0}, {t1}, lsl #2",
            "vld1.32 {{d1[0]}}, [{t1}]",
            "add {t2}, {r0}, {t2}, lsl #2",
            "vld1.32 {{d1[1]}}, [{t2}]",
            "ldrh {t1}, [{cols}, #4]",
            "ldrh {t2}, [{cols}, #10]",
            "add {cols}, {cols}, #12",
            "vmovl.u8 q2, d0",
            "vmovl.u8 q3, d1",
            "vdup.16 d24, {t1}",
            "vdup.16 d25, {t2}",
            "rsb {t1}, {t1}, #256",
            "rsb {t2}, {t2}, #256",
            "vdup.16 d26, {t1}",
            "vdup.16 d27, {t2}",
            "vorr d0, d0, d1",
            "vmul.i16 q2, q2, q13",
            "vtbl.8 d0, {{d0}}, d20",
            "vmla.i16 q2, q3, q12",
            "vceq.i8 d0, d0, #0",
            "vshrn.i16 d4, q2, #8",
            "vbic d4, d4, d0",
            "subs {pairs}, {pairs}, #1",
            "vst1.32 {{d4}}, [{dst}]!",
            "bne 2b",
            r0 = in(reg) r0,
            cols = inout(reg) columns => _,
            dst = inout(reg) colors => _,
            pairs = inout(reg) pairs => _,
            t1 = inout(reg) ALPHA_LANES.as_ptr() => _,
            t2 = out(reg) _,
            out("q0") _,
            out("q2") _,
            out("q3") _,
            out("d20") _,
            out("q12") _,
            out("q13") _,
            options(nostack)
        );
    }
    pairs * 2
}
