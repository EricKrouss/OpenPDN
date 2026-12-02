# Canvas rendering optimization

This records the initial retained-upload pass. The subsequent
[rectangle-upload and separate-outline pass](render-regions.md) is now enabled
in the editor; its benchmarks compare directly against this retained-upload
baseline. The tables below remain the measurements of the earlier pass.

Date: 2026-12-02. craft-libs revision reviewed:
`18ef25250134ae260d7d5073a320d1c762daaa7b` (also the current dependency pin).

## What applies from craft-libs

[`RasterDisplay`](https://github.com/storytold/craft-libs/blob/18ef25250134ae260d7d5073a320d1c762daaa7b/crates/ui-canvas/src/canvas/raster/mod.rs)
retains textures and rereads source regions when they report damage. It also
supports using an application's own GPU compositor. That retained-resource
approach applies to OpenPDN. Its UI component is not a replacement for OpenPDN's
renderer: it expects an application source/damage adapter and different canvas
integration. No additional craft-libs runtime dependency is needed for this pass.

The generic
[`PremulCompositeProvider`](https://github.com/storytold/craft-libs/blob/18ef25250134ae260d7d5073a320d1c762daaa7b/crates/gpu-providers/src/composite.rs)
is a CPU stand-in using floating-point premultiplied over. It does not replace
OpenPDN's GPU compositor or its fourteen recovered integer blend modes.
`craft-render-parity` remains useful for perceptual comparisons, while this
optimization requires exact equality and checks the actual bytes.

## Implemented

Interactive canvas composition previously flattened every layer into a new CPU
array, created four input buffers and uploaded all layer pixels on each refresh.
The renderer now retains those four buffers for the current canvas dimensions
and layer count. It uploads only layers whose pixel allocation changed.
Selection-only changes upload the packed selection mask; opacity, visibility
and blend changes update the small property buffer. Unchanged selection masks
are neither scanned nor uploaded again. Export composition retains its separate
stateless path. Shader code, blend rounding and tool controls are unchanged.

Allocation identities are tracked with weak references, so they cannot be
recycled into false cache hits. Normal `Arc::make_mut` edits dissociate weak
references. This avoids retaining old CPU pixel vectors and avoids imposing a
copy on a uniquely owned vector. See Rust's
[`Arc::make_mut` contract](https://doc.rust-lang.org/std/sync/struct.Arc.html#method.make_mut).
The hardware regression explicitly checks that the vector's allocation survives
such an edit. Uploads and dispatch stay under one cache lock to preserve queue
ordering across simultaneous canvas callers.

The cache retains one canvas input set. Changing dimensions or layer count
recreates it. Each render still owns fresh output pixels and a display texture,
so retaining an earlier `RenderedImage` remains safe across subsequent edits.
`Gpu::canvas_cache_stats` exposes cumulative input allocation and upload counts
for checking the work actually avoided.

## Verification and benchmark

The hardware regression compares the cached and uncached paths exactly, including
GPU display texture readback, and checks the composed pixels against the CPU
reference. Cases include all blend modes, alpha, selection updates and removal,
opacity/visibility, pixel edits, reordering, undo/redo, layer addition/removal,
dimensions changed with the same pixel count, document replacement, and retention
of an older render's outputs. Standard reference tests and Clippy also run.

`examples/canvas_bench.rs` measures two multilayer documents, with unchanged
refreshes, edits to one layer, selection changes and opacity changes. Each case
warms three times, then measures 24 individual refreshes from CPU preparation
through GPU completion. Readback and fixture generation are outside timing.
These are canvas composition measurements, not whole-editor frame rates.

The pre-optimization source was frozen separately before changes. Its release
benchmark executable is kept separately from the optimized executable. Both use
the same lockfile and hardware. Results and verification logs are under
`artifacts/render-optimization/`. The final composed-pixel checksum for each
scenario must agree before comparing timings.

```sh
cargo run --locked --release --example canvas_bench
cargo test --locked --lib gpu::canvas::tests -- --ignored --nocapture
```

## Further opportunities

Rectangle uploads and separate selection display were subsequently implemented
and measured in [the follow-up](render-regions.md), including exact change
detection that covers every edit path. Viewport-sized detail rendering remains
a candidate for documents near the texture limit, following `RasterDisplay`'s
base/detail design. The image size limits remain unchanged.

Measurements on one NVIDIA/Vulkan device do not establish Windows/Direct3D or
macOS/Metal performance or native UI parity.

## Measured results

Two sequential before/after release runs on NVIDIA GeForce RTX 5080 / Vulkan.
Ranges below are the minimum and maximum of the two **run medians**, not
individual-frame percentiles. All eight scenarios have matching final pixel
checksums across all four executions.

| Image / layers | Refresh | Before (ms) | After (ms) | Speedup |
| --- | --- | ---: | ---: | ---: |
| 1024×1024 / 8 | unchanged | 11.73–20.73 | 0.15–0.16 | 79.00–133.02× |
| 1024×1024 / 8 | one_layer | 11.67–13.83 | 0.60–0.65 | 17.82–23.23× |
| 1024×1024 / 8 | selection | 12.72–13.65 | 1.02–1.11 | 12.34–12.44× |
| 1024×1024 / 8 | opacity | 11.94–12.19 | 0.15–0.16 | 77.00–77.48× |
| 2048×1536 / 6 | unchanged | 27.46–47.73 | 0.29–0.38 | 71.75–164.10× |
| 2048×1536 / 6 | one_layer | 28.17–30.88 | 1.66–1.91 | 14.78–18.62× |
| 2048×1536 / 6 | selection | 31.47–32.55 | 3.01–3.28 | 9.60–10.81× |
| 2048×1536 / 6 | opacity | 28.63–34.05 | 0.28–0.30 | 101.23–112.98× |

For the six-layer 2048×1536 document, the previous path uploaded 72 MiB of
layer pixels per refresh. The retained path uploads **0 layer bytes** for
unchanged, selection-only and opacity-only refreshes, and **12 MiB** when one
layer changes. A changed selection mask uploads 384 KiB. All measured warm
refreshes allocate zero new input buffers; output resources still allocate.

The standard suite passed **99 tests**, with 15 hardware-gated tests ignored.
The new hardware regression was run explicitly and passed. Raw timings, upload
counts, CPU/GPU test logs and source/binary hashes are in
`artifacts/render-optimization/`.

The optimized release executable also passed the isolated native X11 `wand`
scope (live tolerance, mouse modes, initial/nub movement, finish/cancel,
deselection and actual erasure/undo), and `appearance-zoom` (dark mode, restart
persistence, keyboard zoom, pointer-anchored wheel zoom and plain scrolling).
These scopes used separate Xvfb displays after timing runs completed.
