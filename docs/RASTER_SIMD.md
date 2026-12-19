# Rasterizer SIMD backends

`pocket-raster` defaults to portable scalar and SWAR loops. Architecture-specific
span backends are opt-in Cargo features under `engine/raster/src/span/`.

## ARMv7-A NEON (`armv7a-neon`)

Targets little-endian ARMv7-A with NEON enabled. `build.rs` verifies the
target architecture, endianness, and `neon` target feature (including
`-C target-feature=+neon`/`-neon` overrides in `CARGO_ENCODED_RUSTFLAGS`).

Accelerated operations:

- Translucent fills (`MIN_FILL = 8` pixels)
- RGBA8888 and ARGB8888 blending (`MIN_BLEND = 16` pixels)
- A8 coverage blending (8-pixel blocks)
- Color and alpha modulation (`MIN_MODULATE = 16` pixels)
- RGB565/BGR565 expansion (8-pixel blocks) and RGBA8-over-RGB565 blending (`MIN_BLEND = 16` pixels)
- Banded nearest-neighbor RGBA8 table gather
- Two-pixel RGBA8 horizontal and bilinear quad sampling
- Exact-magic Gouraud triangle spans

Rotated bilinear triangle sampling (`tex_tri_linear`), clipping, and palette
lookup remain on the portable path.

### Verification

From a Linux checkout with Podman (or `CONTAINER_ENGINE=docker`) and
`arm-linux-gnueabihf-gcc` on `PATH`, run the span comparisons on the host and
under QEMU. Omit the filter for the full raster suite.

```sh
cargo test -p pocket-raster --release --lib span::tests
rustup target add armv7-unknown-linux-gnueabihf
sh engine/raster/tests/qemu-arm.sh -- span::
sh engine/raster/tests/qemu-arm.sh
```

The script builds with `--features armv7a-neon` in two modes to exercise Cargo
feature unification: a NEON build run on emulated Cortex-A7 and Cortex-A15, and
a baseline build run on Cortex-A9 with NEON disabled.

### Threshold timing

Run `span_timing` on target hardware to compare portable loops and the
selected backend in one binary (median nanoseconds per pixel). It covers
`fill`, `blend`, and `modulate` to validate `MIN_FILL`, `MIN_BLEND`, and
`MIN_MODULATE`.

```sh
RUSTFLAGS='-C target-feature=+neon' cargo test --release -p pocket-raster \
    --features armv7a-neon --lib span_timing -- --ignored --nocapture
```

## Adding a span backend

1. Declare an opt-in Cargo feature. In `engine/raster/build.rs`, verify the
   target and emit the backend and operation `cfg` flags.
2. Register the module in `engine/raster/src/span.rs`. Keep instruction-specific
   code, block widths, and minimum lengths together under
   `engine/raster/src/span/`. Each kernel consumes complete blocks from the
   front and returns the pixel count; portable loops handle short spans and
   trailing pixels.
3. Run the shared `src/span/tests.rs` comparisons with and without acceleration.
   Measure crossover thresholds on target hardware with identical compiler flags.
