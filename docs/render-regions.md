# Rectangle uploads and separate selection display

Implemented and measured 2026-12-02, following the initial
[retained-input optimization](render-optimization.md).

## Rectangle uploads

When a layer's immutable pixel allocation changes, the renderer compares it
against its last uploaded pixel copy and finds the tight, half-open bounding
rectangle of every changed pixel. Unchanged rows use slice equality. Only that
rectangle is transferred. A full-width rectangle is written directly into the
retained source buffer. Narrow rectangles are packed, uploaded once to a reusable
staging buffer, and copied into the correct rows by the GPU. Multiple changed
layers share the packed transfer. Identical pixels in a new allocation require
no upload.

Detection is at the renderer boundary, so drawing, shape/text previews, moving
pixels, undo/redo, imports and full-image operations use the same rule. Tool input
code needs no new reporting obligations. No selection, gesture, shortcut or
history behavior was changed. Weak allocation identities still permit uniquely
owned document vectors to be edited without an extra copy-on-write clone.

The exact CPU comparison costs a scan of each changed layer and retains one CPU
copy of its uploaded pixels. For the six-layer 2048×1536 benchmark that copy is
**72 MiB**. It is limited to the current canvas and replaced on dimensions or
layer-count changes. A fully changed layer still transfers the entire layer and
updates the CPU copy; this workload can be slower than the previous renderer.

## Separate selection display

The layer composite and its clean display texture are retained. Pixel or layer
property changes invalidate them. A selection-only change updates the mask and
runs a separate display shader over the existing composite; it performs **zero
layer-composition passes**. Clearing the selection restores the clean texture.
An unchanged document and selection reuse the previous result without a dispatch.

The display shader preserves the existing integer checkerboard blend, selection
edge test, stripe positions and alpha behavior. Old `RenderedImage` handles stay
valid: retained composite pixels are immutable and changed displays get a fresh
texture. Export continues through its stateless compositor. Current image limits
and full-frame layer composition on a pixel/property change are unchanged.

## Controlled benchmark

`examples/canvas_bench.rs` compares four rendering-only modes in the same release
binary: `baseline` (the previous retained full-layer uploads and fused outlines),
`rectangles`, `outlines`, and `both` (the editor default). These switches are not
exposed as tool controls.

Two runs reverse the mode order. Each mode/scenario warms up with four actual
edits, then measures 24 refreshes. Timing includes CPU change detection, shadow
updates, uploads and GPU completion. Edit generation and pixel/display readbacks
are outside timing. Workloads include one-pixel edits, 32×32 and 128×128 strokes,
full-layer replacements, selection changes, painting with a selection, opacity,
and unchanged refreshes, at 1024×1024/eight layers and 2048×1536/six layers.

Raw frame times, transfer/pass counts, and composed-pixel and display-texture
checksums are saved in `artifacts/render-regions/forward.json` and `reverse.json`.
Results describe canvas refreshes on the NVIDIA GeForce RTX 5080 / Vulkan device;
they do not establish whole-tool latency or other platforms' performance.

```sh
cargo run --locked --release --example canvas_bench
cargo run --locked --release --example canvas_bench -- --reverse
cargo test --locked --lib gpu::canvas::tests -- --ignored --nocapture
```

## Verification

The CPU rectangle test checks thousands of sparse/dense/alpha patterns and
corner pixels for exact bounds. Two explicit hardware tests compare the cached
paths against the unchanged fused compositor, including every blend mode,
all 256 alpha values, transparent checkerboard display, holes, fractional masks,
mask removal, multiple changed layers/rows, undo/redo, reordering, resizing and
retention of earlier render outputs.

All 14 application/input source files match the earlier frozen source exactly;
the hashes are checked in `artifacts/render-regions/input-source-check.json`.
The release executable passed isolated native X11 Magic Wand, Brush Options and
Tools scopes. These verify live tolerance and seed movement, all wand mouse
modes, brush hardness/antialiasing/shape/spacing, gradient cancellation, clone and
recolor behavior, effect preview/accept/cancel/repeat, undo/redo and persistence.
The standard suite passed 100 tests, with 16 hardware tests ignored by default;
the two relevant hardware tests were run explicitly. Clippy and formatting passed.

## Measured results

These ranges are the two run medians, in milliseconds per refresh.
The baseline is the renderer immediately before these two changes, not the
older renderer that uploaded every layer on every refresh.

2048×1536, six layers:

| Workload | Baseline | Rectangles only | Outlines only | Both |
| --- | ---: | ---: | ---: | ---: |
| full_layer | 1.088–1.133 | 1.250–1.718 | 1.031–1.063 | 1.190–1.466 |
| one_pixel | 0.885–0.982 | 0.557–0.576 | 0.953–1.002 | 0.511–0.592 |
| opacity | 0.227–0.237 | 0.224–0.300 | 0.226–0.236 | 0.232–0.237 |
| selection | 1.746–1.796 | 1.682–1.787 | 1.515–1.673 | 1.520–1.569 |
| stroke_128 | 0.957–1.001 | 0.696–0.785 | 0.904–0.994 | 0.678–0.879 |
| stroke_32 | 0.877–0.937 | 0.500–0.696 | 1.002–1.041 | 0.539–0.633 |
| stroke_selected | 0.868–1.072 | 0.680–0.787 | 0.966–1.036 | 0.618–0.643 |

A 32×32 stroke transfers **4 KiB** instead of **12 MiB**; a 128×128 stroke
transfers **64 KiB**, and a one-pixel edit transfers **4 bytes**. Selection-only
refreshes transfer no layer pixels and run zero layer-composition passes.
Unchanged refreshes run neither composition nor outline passes.

The full-layer case is a measured tradeoff: both optimizations took
1.19–1.47 ms versus 1.09–1.13 ms for the prior renderer (about 9–29% more
time). Its entire image changes, so rectangle detection cannot reduce transfer
volume and adds CPU shadow maintenance. Opacity-only timing was essentially
unchanged.

All **128 measured cases** (16 workloads × four modes × two runs) have matching
final composed-pixel and display-texture checksums across rendering modes
and repeated runs. Every measured warm rectangle-enabled case transferred the
expected exact rectangle byte count. Full results are in
`artifacts/render-regions/comparison.json`.
