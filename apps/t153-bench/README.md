# PocketJS on Allwinner T153

This directory contains the workloads used to study `pocket-raster` on a Cortex-A7. You can inspect the scenes on a development machine, compare the portable and ARMv7-A NEON paths on the board, or measure presentation through Linux DRM.

## 16 AOT scenes

The workload selection and order draw on the [LVGL v9 benchmark demo](https://github.com/lvgl/lvgl/tree/v9.3.0/demos/benchmark). The [PocketJS view](app.tsx) uses Solid and MicroTS with an original kite, pilot portrait, card labels and travelogue. All images are 128 × 128. The two kite textures use identical pixels so that [sampling](images.json) can vary independently. These measurements compare PocketJS builds only. They are not LVGL scores.

![Four rows of four PocketJS scenes, in execution order](scenes.webp)

| Scene | Workload |
| --- | --- |
| 1–4 | Changing solid background, tiled wallpaper, one rectangle, nine rectangles |
| 5–7 | 66 opaque tiles, 66 transparent kites, 28 rotated kites with bilinear filtering |
| 8–10 | 80 labels, seven scrolling paragraphs, 66 animated arcs |
| 11–14 | 30 moving cards, full-screen overlay, half-opacity cards, repeated half-opacity pass |
| 15–16 | 48 scrolling cards, animated counters and charts |

Scenes 13 and 14 both use PocketJS subtree opacity. The second pass preserves the slot corresponding to LVGL's opacity-layer workload. It does not allocate a separate offscreen layer.

The [AOT runner](src/aot.rs) advances each scene by tick number. It warms up for six ticks, records 24 and leaves tick 31 for preview capture. `raster_ns` times the renderer. `tick_ns` includes the runtime. The display rate is the number of flushes divided by elapsed page-flip time. A tick can have zero flushes.

## Run without a board

Run from the repository root with Rust from `rust-toolchain.toml`, Bun and Python 3.11+. The [352-case matrix](src/matrix.rs) runs independently of the AOT compiler. It covers triangle widths, clipping, gradients, texture and glyph operations across RGB565, RGBA8888, ARGB8888, premultiplied, packed and padded targets. Each row is `layout,operation,width,median_ns,output_hash`.

```sh
out="$PWD/.pocket-build/t153"
mkdir -p "$out/host"
cargo run --locked --release -p pocket-t153-bench --bin t153-matrix -- 5 > "$out/host/matrix.csv"

bun install --frozen-lockfile
rustup target add wasm32-unknown-unknown
bun tools/wasm.ts
bun tools/pocket.ts compile --config apps/t153-bench/pocket.host.config.ts --project-root . --aot --out apps/t153-bench/gen
cargo build --locked --release -p pocket-t153-bench --features aot
bin="$PWD/target/release"
(cd "$out/host" && "$bin/t153-aot" > aot.csv && sha256sum scene-*.bgra > aot.sha256)
```

The [preview display](src/preview.rs) writes 16 full-size 1080 × 1920 BGRA frames (about 127 MiB together). It leaves `present_us` empty. Use a fresh output directory per run. For a contact sheet with ImageMagick, run `magick montage -size 1080x1920 -depth 8 "$out"/host/scene-*.bgra -tile 4x4 -geometry 180x320+2+2 "$out/preview.png"`.

## Four display workloads

![Dashboard, scrolling photo feed and rotating record](drm.webp)

[The display runner](src/scenes.rs) draws a full dashboard, the same dashboard with two damage rectangles, a clipped photo feed and a rotating record. Its `compare` mode verifies the damage replay against full redraws for 24 frames and emits hashes for all three distinct pictures. The measured `drm` mode includes surface acquisition, draw-list construction and rasterization in the render time. It measures 48 frames per workload after six warmups.

[scene.py](scene.py) uses Pillow with WebP support, the repository's JetBrains Mono and [Pocket3D images](../../site/pocket3d/public/assets), and Red Hat Display SemiBold and Black OTF files. On Fedora the latter are in `redhat-display-fonts`. Pass the directory containing both OTF files. The original `scene.bin` SHA-256 was `f68d5d975ba8a5b929733a637671baa4278d0633689791368b9ffbfd50d30848` with Pillow 12.3.0 and Red Hat Display 5.0.0.

```sh
bake="$PWD/apps/t153-bench/scene.py"
(cd "$out/host" && python3 "$bake" /usr/share/fonts/redhat && "$bin/t153-scenes" compare > scenes.csv)
```

## Compare two builds on the T153

Generate the AOT sources once as above. Set the Cargo linker variable to your cross compiler. Both builds target the same Cortex-A7 with compiler NEON support. Only the second enables the explicit raster backend. Set `features=aot,kms` for hardware presentation, or leave it as `aot` for the CPU-only check.

```sh
rustup target add armv7-unknown-linux-gnueabihf
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export RUSTFLAGS='-C target-cpu=cortex-a7 -C target-feature=+neon'
features=aot
for variant in portable neon; do
  if [ "$variant" = neon ]; then features="$features,armv7a-neon"; fi
  cargo build --locked --release -p pocket-t153-bench --target armv7-unknown-linux-gnueabihf --features "$features" || exit 1
  mkdir -p "$out/$variant"
  cp target/armv7-unknown-linux-gnueabihf/release/t153-{matrix,scenes,aot} "$out/$variant/"
done
```

Copy each directory to the board with the same `scene.bin` from the host step. Run these commands in each directory on the board, using an idle CPU and the same clock settings. The `kms` build requires exclusive access to `/dev/dri/card0`, a 1080 × 1920 panel and three buffers from `/dev/dma_heap/reserved`. It changes scanout while running. Use the CPU-only build if another application owns the display.

```sh
taskset 8 ./t153-matrix 5 > matrix.csv
taskset 8 ./t153-aot > aot.csv
# CPU-only build
sha256sum scene-*.bgra > aot.sha256
taskset 8 ./t153-scenes compare > scenes.csv
# For a KMS build use this display command instead of the two CPU-only commands
# taskset 8 ./t153-scenes drm > drm.csv
```

Bring the CSVs and any `aot.sha256` files back into the matching host directories. Run `python3 apps/t153-bench/compare.py "$out/portable" "$out/neon"` to check matrix hashes and AOT traces before comparing timings. Compare the two `scenes.csv` files byte for byte. For DRM, each `FLIP` row records scene, index, render ns, vblank number, presentation timestamp in µs, vblank delta, elapsed µs and full-redraw flag.

## Historical board measurements

The archived comparison used `39d0803b` (main) and `d5ec2a13` (NEON), Rust 1.98.1, CPU 3 at 1.608 GHz, a 540 × 960 logical viewport at 2× and triple-buffered ARGB8888 output. Four alternating visits used the order AB, BA, BA, AB. Matrix times average four medians of five samples. AOT times are per flush. DRM times are per presented frame.

**The historical AOT run predates the replacement artwork, new text and header.** The previews above show the current inputs. Use fresh measurements for comparisons involving the new scenes.

| Historical workload | main | NEON | Change in time |
| --- | ---: | ---: | ---: |
| [Matrix, sum of 352 cases](results/historical-matrix.csv) | 618.20 ms | 445.72 ms | −27.9% |
| [AOT, 16 scenes](results/historical-scenes.csv) | 19.87 ms | 14.33 ms | −27.9% |
| [DRM, four workloads](results/historical-scenes.csv) | 38.77 ms | 28.45 ms | −26.6% |

The [individual matrix cases](results/historical-cases.csv) include all four rounds, including regressions. Raw captures, generated code, toolchains and device binaries stay outside Git.
