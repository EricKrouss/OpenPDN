//! Bounded hardware benchmark for canvas refreshes; readback is outside timing.
//! Run with `cargo run --locked --release --example canvas_bench`.
use anyhow::Result;
use eframe::wgpu;
use openpdn::{
    document::{BlendMode, Document, Pixel},
    gpu::{CanvasOptions, Gpu},
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

fn wait(gpu: &Gpu) -> Result<()> {
    gpu.device.poll(wgpu::PollType::Wait {
        submission_index: None,
        timeout: Some(Duration::from_secs(30)),
    })?;
    Ok(())
}

fn checksum(pixels: &[Pixel]) -> String {
    let hash = bytemuck::cast_slice::<_, u8>(pixels)
        .iter()
        .fold(0xcbf29ce484222325u64, |h, &byte| {
            (h ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
    format!("{hash:016x}")
}

fn fixture(width: u32, height: u32, layers: usize) -> Document {
    let mut doc = Document::new(width, height, [0; 4]).unwrap();
    for layer in 0..layers {
        if layer != 0 {
            doc.add_layer();
        }
        doc.layers[layer].pixels = Arc::new(
            (0..width * height)
                .map(|i| {
                    [
                        (i.wrapping_mul(17) + layer as u32 * 13) as u8,
                        (i / width + layer as u32 * 47) as u8,
                        (i / 7 + layer as u32 * 31) as u8,
                        if layer == 0 { 255 } else { 153 },
                    ]
                })
                .collect(),
        );
        doc.layers[layer].blend_mode = BlendMode::ALL[layer % BlendMode::ALL.len()];
    }
    doc
}

fn display_checksum(gpu: &Gpu, image: &openpdn::gpu::RenderedImage) -> Result<String> {
    // Both benchmark widths are multiples of the texture-copy row alignment.
    let bytes_per_row = image.width * 4;
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Benchmark display readback"),
        size: u64::from(bytes_per_row) * u64::from(image.height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &image.texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(image.height),
            },
        },
        wgpu::Extent3d {
            width: image.width,
            height: image.height,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit([encoder.finish()]);
    Ok(checksum(&gpu.read_pixels(&buffer)?))
}

fn main() -> Result<()> {
    let gpu = pollster::block_on(Gpu::headless())?;
    anyhow::ensure!(
        gpu.info.device_type != wgpu::DeviceType::Cpu,
        "Hardware GPU required"
    );
    let mut results = Vec::new();
    let frames = 24;
    let warmup = 4;
    let reverse = std::env::args().any(|s| s == "--reverse");
    let mut modes = vec![
        (
            "baseline",
            CanvasOptions {
                rectangle_uploads: false,
                separate_outline: false,
            },
        ),
        (
            "rectangles",
            CanvasOptions {
                rectangle_uploads: true,
                separate_outline: false,
            },
        ),
        (
            "outlines",
            CanvasOptions {
                rectangle_uploads: false,
                separate_outline: true,
            },
        ),
        ("both", CanvasOptions::default()),
    ];
    if reverse {
        modes.reverse();
    }
    for (width, height, layers) in [(1024, 1024, 8), (2048, 1536, 6)] {
        let base = fixture(width, height, layers);
        let masks: Vec<_> = (0..4)
            .map(|offset| {
                Arc::new(
                    (0..width * height)
                        .map(|i| {
                            if i % width < width / 2 + offset {
                                255
                            } else {
                                0
                            }
                        })
                        .collect::<Vec<u8>>(),
                )
            })
            .collect();
        for scenario in [
            "unchanged",
            "one_pixel",
            "stroke_32",
            "stroke_128",
            "full_layer",
            "selection",
            "stroke_selected",
            "opacity",
        ] {
            // Generate edits once; only renderer work is timed in each variant.
            let edits: Vec<_> = (0..4)
                .map(|edit| {
                    let mut pixels = base.layers[layers - 1].pixels.as_ref().clone();
                    let side = match scenario {
                        "stroke_128" => 128,
                        "stroke_32" | "stroke_selected" => 32,
                        _ => 1,
                    };
                    let (x0, y0, x1, y1) = if scenario == "full_layer" {
                        (0, 0, width, height)
                    } else {
                        (width / 3, height / 3, width / 3 + side, height / 3 + side)
                    };
                    for y in y0..y1 {
                        for x in x0..x1 {
                            pixels[(y * width + x) as usize][0] ^= (edit + 1) * 7;
                        }
                    }
                    Arc::new(pixels)
                })
                .collect();
            for &(mode, options) in &modes {
                let mut doc = base.clone();
                if scenario == "stroke_selected" {
                    doc.selection = Some(masks[0].clone());
                }
                let change = |doc: &mut Document, frame: usize| match scenario {
                    "one_pixel" | "stroke_32" | "stroke_128" | "full_layer" | "stroke_selected" => {
                        doc.layers[layers - 1].pixels = edits[frame % 4].clone()
                    }
                    "selection" => doc.selection = Some(masks[frame % 4].clone()),
                    "opacity" => doc.layers[layers - 1].opacity = 100 + (frame % 4) as u8,
                    _ => {}
                };
                for frame in 0..warmup {
                    change(&mut doc, frame);
                    gpu.compose_canvas_with_options(&doc, options)?;
                }
                wait(&gpu)?;
                let before = gpu.canvas_cache_stats();
                let mut times = Vec::new();
                let mut last = None;
                for frame in 0..frames {
                    change(&mut doc, frame);
                    let start = Instant::now();
                    last = Some(gpu.compose_canvas_with_options(&doc, options)?);
                    wait(&gpu)?;
                    times.push(start.elapsed().as_secs_f64() * 1000.);
                }
                let after = gpu.canvas_cache_stats();
                let mut sorted = times.clone();
                sorted.sort_by(f64::total_cmp);
                let rendered = last.unwrap();
                results.push(serde_json::json!({
                    "width":width,"height":height,"layers":layers,"scenario":scenario,"mode":mode,
                    "frames":frames,"warmup":warmup,"median_ms":sorted[frames/2],
                    "min_ms":sorted[0],"max_ms":sorted[frames-1],"frame_ms":times,
                    "pixel_checksum":checksum(&gpu.read_pixels(&rendered.pixels)?),
                    "display_checksum":display_checksum(&gpu,&rendered)?,
                    "layer_upload_bytes":after.layer_upload_bytes-before.layer_upload_bytes,
                    "selection_upload_bytes":after.selection_upload_bytes-before.selection_upload_bytes,
                    "input_buffer_allocations":after.input_buffer_allocations-before.input_buffer_allocations,
                    "composition_passes":after.composition_passes-before.composition_passes,
                    "outline_passes":after.outline_passes-before.outline_passes,
                }));
            }
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "adapter":gpu.info.name,"backend":format!("{:?}",gpu.info.backend),
            "profile":if cfg!(debug_assertions) {"debug"} else {"release"},
            "reverse_order":reverse,
            "baseline":"previous retained full-layer uploads with fused composition and outlines",
            "timing":"CPU change detection and uploads through GPU completion; readback and edit generation excluded",
            "results":results,
        }))?
    );
    Ok(())
}
