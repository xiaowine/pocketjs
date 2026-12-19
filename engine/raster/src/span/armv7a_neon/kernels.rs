//! AAPCS32 leaf functions. Rust supplies the target's symbol spelling, ARM or
//! Thumb mode and object format. Only caller-saved r0-r3, ip, d0-d7 and
//! d16-d31 are modified. All paths return through lr without touching sp.
//!
//! Callers supply a positive block count and eight pixels per block. Loads
//! and stores use byte alignment, including on a clipped framebuffer row.

use core::arch::naked_asm;

// r0 = destination, r1 = little-endian source, r2 = blocks, r3 = swap low/high fields.
#[unsafe(naked)]
pub(super) unsafe extern "C" fn expand_565(
    dst: *mut u8,
    src: *const u8,
    blocks: usize,
    swap: bool,
) {
    naked_asm!(
        "
        vmov.i8  d6, #0xf8
        vmov.i8  d3, #255
    2:
        vld2.8   {d4-d5}, [r1]!
        vshr.u8  d1, d4, #5
        vshl.i8  d0, d4, #3
        vand     d2, d5, d6
        vsli.8   d1, d5, #3
        vsri.8   d0, d0, #5
        vsri.8   d2, d2, #5
        vshl.i8  d1, d1, #2
        cmp      r3, #0
        vsri.8   d1, d1, #6
        beq      3f
        vswp     d0, d2
    3:
        vst4.8   {d0-d3}, [r0]!
        subs     r2, r2, #1
        bne      2b
        bx       lr",
        options(raw)
    );
}

// For x <= 255*255, t = x + 128 and t + (t >> 8) both fit u16.
// (t + (t >> 8)) >> 8 equals (x + 127) / 255, including both endpoints.
macro_rules! narrow_rgb {
    () => {
        "
        vsra.u16  q11, q11, #8
        vsra.u16  q12, q12, #8
        vsra.u16  q13, q13, #8
        vshrn.i16 d0, q11, #8
        vshrn.i16 d1, q12, #8
        vshrn.i16 d2, q13, #8"
    };
}

// r0 = dst, r1 = blocks, r2 = source in destination byte order.
// Keep source * alpha + 128 and 255 - alpha live across the row.
#[unsafe(naked)]
pub(super) unsafe extern "C" fn fill(dst: *mut u8, blocks: usize, color: u32) {
    naked_asm!(
        "
        vdup.32   d0, r2
        vdup.8    d1, d0[3]
        vmvn      d5, d1
        vbic.i32  d5, #0xff000000
        vorr.i32  d0, #0xff000000
        vorr.i32  d1, #0xff000000
        vmov.i16  q15, #128
        vmull.u8  q8, d0, d1
        vadd.i16  q8, q8, q15
    2:
        vld1.8    {d0-d3}, [r0]
        vmull.u8  q11, d0, d5
        vmull.u8  q12, d1, d5
        vmull.u8  q13, d2, d5
        vmull.u8  q14, d3, d5
        vadd.i16  q11, q11, q8
        vadd.i16  q12, q12, q8
        vadd.i16  q13, q13, q8
        vadd.i16  q14, q14, q8
        vsra.u16  q14, q14, #8",
        narrow_rgb!(),
        "
        vshrn.i16 d3, q14, #8
        vst1.8    {d0-d3}, [r0]!
        subs      r1, r1, #1
        bne       2b
        bx        lr",
        options(raw)
    );
}

// ARMv7 has no masked vector store. A binary mask needs no destination
// load, even if only some of its lanes are opaque.
macro_rules! store_lane {
    ($lane:literal) => {
        concat!(
            "tst r3, #(1 << (4 * ",
            $lane,
            "))\nbeq 9f\n",
            "add ip, r0, #(4 * ",
            $lane,
            ")\n",
            "vst4.8 {d0[",
            $lane,
            "], d1[",
            $lane,
            "], d2[",
            $lane,
            "], d3[",
            $lane,
            "]}, [ip]\n9:"
        )
    };
}

// r0 = dst, r1 = packed RGBA source, r2 = remaining blocks including this one.
macro_rules! blend {
    ($name:ident, $reorder:literal) => {
        #[unsafe(naked)]
        pub(super) unsafe extern "C" fn $name(dst: *mut u8, src: *const u8, blocks: usize) {
            naked_asm!(
                "
                vmov.i8   d7, #255
                vmov.i16  q15, #128
            2:
                // Prefetch four blocks ahead only within this span.
                cmp       r2, #5
                blo       9f
                pld       [r1, #128]
            9:
                vld4.8    {d0-d3}, [r1]!
                vceq.i8   d5, d3, d7
                // Pack transparent and opaque lanes into two nibble masks.
                vceq.i8   d4, d3, #0
                vshrn.i16 d6, q2, #4
                vmov      r3, ip, d6
                mvns      r3, r3
                beq       5f",
                $reorder,
                "
                // If every active lane is opaque, skip the destination load.
                cmp       r3, ip
                beq       6f
                // Issue a destination hint only when this block needs a read.
                cmp       r2, #16
                blo       9f
                pld       [r0, #128]
            9:
                // One active nibble shifts to f0000000, regardless of lane.
                clz       ip, r3
                lsl       r3, r3, ip
                cmp       r3, #0xf0000000
                beq       7f
                vld4.8    {d16-d19}, [r0]
                vmvn      d5, d3
                vmull.u8  q11, d0, d3
                vmull.u8  q12, d1, d3
                vmull.u8  q13, d2, d3
                vmlal.u8  q11, d16, d5
                vmlal.u8  q12, d17, d5
                vmlal.u8  q13, d18, d5
                vorn      d3, d19, d4
                vadd.i16  q11, q11, q15
                vadd.i16  q12, q12, q15
                vadd.i16  q13, q13, q15",
                narrow_rgb!(),
                "
            4:
                vst4.8    {d0-d3}, [r0]
            5:
                add       r0, r0, #32
                subs      r2, r2, #1
                bne       2b
                bx        lr
            6:
                cmn       r3, #1
                beq       4b",
                store_lane!(0),
                store_lane!(1),
                store_lane!(2),
                store_lane!(3),
                store_lane!(4),
                store_lane!(5),
                store_lane!(6),
                store_lane!(7),
                "
                b         5b
            7:
                // Four bits per lane make 28 - clz the byte offset.
                // Gather the four channels at lane + [0, 8, 16, 24].
                rsb       ip, ip, #28
                add       r3, r0, ip
                vld1.32   {d6[]}, [r3]
                lsr       ip, ip, #2
                vdup.8    d4, ip
                movw      ip, #0x0800
                movt      ip, #0x1810
                vdup.32   d5, ip
                vtbl.8    d16, {d3}, d4
                vadd.i8   d4, d4, d5
                vmvn      d17, d16
                vtbl.8    d4, {d0-d3}, d4
                vmull.u8  q11, d6, d17
                vmlal.u8  q11, d4, d16
                vrshr.u16 q8, q11, #8
                vraddhn.u16 d0, q11, q8
                vorr.i32  d0, #0xff000000
                vst1.32   {d0[0]}, [r3]
                b         5b",
                options(raw)
            );
        }
    };
}

blend!(blend_rgba, "");
blend!(blend_argb, "vswp d0, d2");

// r0 = little-endian RGB565 destination, r1 = packed RGBA source, r2 = blocks.
// All loads and stores use byte alignment.
#[unsafe(naked)]
pub(super) unsafe extern "C" fn blend_565(dst: *mut u8, src: *const u8, blocks: usize) {
    naked_asm!(
        "
        vmov.i8   d6, #0xf8
        vmov.i16  q15, #128
    2:
        vld4.8    {d0-d3}, [r1]!
        vmov      r3, ip, d3
        cmp       r3, #0
        bne       3f
        cmp       ip, #0
        beq       5f
    3:
        and       ip, ip, r3
        cmn       ip, #1
        beq       4f
        vld2.8    {d4-d5}, [r0]
        vmvn      d7, d3
        vshr.u8   d17, d4, #5
        vshl.i8   d18, d4, #3
        vand      d16, d5, d6
        vsli.8    d17, d5, #3
        vmull.u8  q11, d0, d3
        vmull.u8  q12, d1, d3
        vmull.u8  q13, d2, d3
        vsri.8    d16, d16, #5
        vsri.8    d18, d18, #5
        vshl.i8   d17, d17, #2
        vmlal.u8  q11, d16, d7
        vsri.8    d17, d17, #6
        vmlal.u8  q13, d18, d7
        vmlal.u8  q12, d17, d7
        vadd.i16  q11, q11, q15
        vadd.i16  q12, q12, q15
        vadd.i16  q13, q13, q15",
        narrow_rgb!(),
        "
    4:
        vshr.u8   d4, d2, #3
        vshr.u8   d5, d1, #5
        vshr.u8   d1, d1, #2
        vsli.8    d4, d1, #5
        vand      d0, d0, d6
        vorr      d5, d5, d0
        vst2.8    {d4-d5}, [r0]
    5:
        add       r0, r0, #16
        subs      r2, r2, #1
        bne       2b
        bx        lr",
        options(raw)
    );
}

// r0 = dst, r1 = A8, r2 = blocks, r3 = color in destination order.
// Round coverage * alpha before blending. A zero effective alpha must
// preserve all four destination bytes, even inside a mixed block.
#[unsafe(naked)]
pub(super) unsafe extern "C" fn coverage(dst: *mut u8, src: *const u8, blocks: usize, color: u32) {
    naked_asm!(
        "
        vdup.32   d4, r3
        vdup.8    d16, d4[0]
        vdup.8    d17, d4[1]
        vdup.8    d18, d4[2]
        vmov.i8   d19, #255
        vdup.8    d20, d4[3]
        vmov.i16  q15, #128
    2:
        vld1.8    {d6}, [r1]!
        vmov      r3, ip, d6
        orr       r3, r3, ip
        cmp       r3, #0
        beq       4f
        vmull.u8  q14, d6, d20
        vrshr.u16 q11, q14, #8
        vraddhn.u16 d6, q14, q11
        vmov      r3, ip, d6
        orr       r3, r3, ip
        cmp       r3, #0
        beq       4f
        vld4.8    {d0-d3}, [r0]
        vmvn      d7, d6
        vmull.u8  q11, d16, d6
        vmull.u8  q12, d17, d6
        vmull.u8  q13, d18, d6
        vceq.i8   d4, d6, #0
        vmlal.u8  q11, d0, d7
        vmlal.u8  q12, d1, d7
        vmlal.u8  q13, d2, d7
        vorn      d3, d3, d4
        vadd.i16  q11, q11, q15
        vadd.i16  q12, q12, q15
        vadd.i16  q13, q13, q15",
        narrow_rgb!(),
        "
        vst4.8    {d0-d3}, [r0]
    4:
        add       r0, r0, #32
        subs      r2, r2, #1
        bne       2b
        bx        lr",
        options(raw)
    );
}

// Opaque color (alpha == 255): effective alpha equals raw coverage, so
// skip the multiply-round pass and store full-coverage blocks with vst1.8.
#[unsafe(naked)]
pub(super) unsafe extern "C" fn coverage_opaque(
    dst: *mut u8,
    src: *const u8,
    blocks: usize,
    color: u32,
) {
    naked_asm!(
        "
        vdup.32   d28, r3
        vdup.32   d29, r3
        vdup.8    d16, d28[0]
        vdup.8    d17, d28[1]
        vdup.8    d18, d28[2]
        vmov.i8   d19, #255
        vmov.i16  q15, #128
    2:
        vld1.8    {d6}, [r1]!
        vmov      r3, ip, d6
        cmp       r3, #0
        bne       3f
        cmp       ip, #0
        beq       4f
    3:
        and       ip, ip, r3
        cmn       ip, #1
        beq       5f
        vld4.8    {d0-d3}, [r0]
        vmvn      d7, d6
        vmull.u8  q11, d16, d6
        vmull.u8  q12, d17, d6
        vmull.u8  q13, d18, d6
        vceq.i8   d4, d6, #0
        vmlal.u8  q11, d0, d7
        vmlal.u8  q12, d1, d7
        vmlal.u8  q13, d2, d7
        vorn      d3, d3, d4
        vadd.i16  q11, q11, q15
        vadd.i16  q12, q12, q15
        vadd.i16  q13, q13, q15",
        narrow_rgb!(),
        "
        vst4.8    {d0-d3}, [r0]
    4:
        add       r0, r0, #32
        subs      r2, r2, #1
        bne       2b
        bx        lr
    5:
        vst1.8    {d28-d29}, [r0]!
        vst1.8    {d28-d29}, [r0]!
        subs      r2, r2, #1
        bne       2b
        bx        lr",
        options(raw)
    );
}

// Repeating the packed tint every four bytes avoids deinterleaving RGBA.
#[unsafe(naked)]
pub(super) unsafe extern "C" fn modulate(colors: *mut u32, blocks: usize, tint: u32) {
    naked_asm!(
        "
        vdup.32   d4, r2
        vmov.i16  q15, #128
    2:
        vld1.8    {d0-d3}, [r0]
        vmull.u8  q11, d0, d4
        vmull.u8  q12, d1, d4
        vmull.u8  q13, d2, d4
        vmull.u8  q14, d3, d4
        vadd.i16  q11, q11, q15
        vadd.i16  q12, q12, q15
        vadd.i16  q13, q13, q15
        vadd.i16  q14, q14, q15
        vsra.u16  q14, q14, #8",
        narrow_rgb!(),
        "
        vshrn.i16 d3, q14, #8
        vst1.8    {d0-d3}, [r0]!
        subs      r1, r1, #1
        bne       2b
        bx        lr",
        options(raw)
    );
}

#[unsafe(naked)]
pub(super) unsafe extern "C" fn alpha(colors: *mut u32, blocks: usize, alpha: u32) {
    naked_asm!(
        "
        vdup.8    d4, r2
        vmov.i16  q15, #128
    2:
        vld4.8    {d0-d3}, [r0]
        vmull.u8  q11, d3, d4
        vadd.i16  q11, q11, q15
        vsra.u16  q11, q11, #8
        vshrn.i16 d3, q11, #8
        vst4.8    {d0-d3}, [r0]!
        subs      r1, r1, #1
        bne       2b
        bx        lr",
        options(raw)
    );
}
