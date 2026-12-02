use super::*;
use crate::document::{BlendMode, Editor};

fn texture_pixels(gpu: &Gpu, rendered: &RenderedImage) -> Vec<Pixel> {
    let row_bytes = (rendered.width * 4).div_ceil(256) * 256;
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Canvas cache display verification"),
        size: u64::from(row_bytes) * u64::from(rendered.height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &rendered.texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes),
                rows_per_image: Some(rendered.height),
            },
        },
        wgpu::Extent3d {
            width: rendered.width,
            height: rendered.height,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit([encoder.finish()]);
    gpu.read_pixels(&buffer).unwrap()
}

fn check(gpu: &Gpu, doc: &Document) -> RenderedImage {
    let expected = gpu.compose_display(doc, true).unwrap();
    let actual = gpu.compose_canvas(doc).unwrap();
    assert_eq!(gpu.read_pixels(&actual.pixels).unwrap(), doc.composite());
    assert_eq!(
        gpu.read_pixels(&actual.pixels).unwrap(),
        gpu.read_pixels(&expected.pixels).unwrap()
    );
    assert_eq!(texture_pixels(gpu, &actual), texture_pixels(gpu, &expected));
    actual
}

#[test]
#[ignore = "Requires an explicitly verified hardware GPU"]
fn retained_inputs_match_uncached_pixels_and_display_through_edits() {
    let gpu = pollster::block_on(Gpu::headless()).unwrap();
    assert_ne!(gpu.info.device_type, wgpu::DeviceType::Cpu);
    eprintln!("Canvas cache: {} / {:?}", gpu.info.name, gpu.info.backend);
    let mut doc = Document::new(7, 9, [12, 34, 56, 200]).unwrap();
    doc.add_layer();
    doc.layers[1].pixels = Arc::new((0..63).map(|i| [i * 4, 255 - i, i, i * 3]).collect());
    let original = check(&gpu, &doc);
    assert_eq!(Arc::strong_count(&doc.layers[1].pixels), 1);
    let original_pixels = gpu.read_pixels(&original.pixels).unwrap();
    let original_texture = texture_pixels(&gpu, &original);
    let stats = gpu.canvas_cache_stats();
    assert_eq!(stats.input_buffer_allocations, 4);
    assert_eq!(stats.layer_upload_bytes, 63 * 4 * 2);
    check(&gpu, &doc);
    assert_eq!(
        gpu.canvas_cache_stats().layer_upload_bytes,
        stats.layer_upload_bytes
    );
    doc.selection = Some(Arc::new(
        (0..63).map(|i| if i % 3 == 0 { 127 } else { 0 }).collect(),
    ));
    check(&gpu, &doc);
    assert_eq!(
        gpu.canvas_cache_stats().layer_upload_bytes,
        stats.layer_upload_bytes
    );
    assert_eq!(gpu.canvas_cache_stats().selection_upload_bytes, 8);
    assert_eq!(
        gpu.canvas_cache_stats().composition_passes,
        stats.composition_passes,
        "Selection changes must not recompose layers"
    );
    assert_eq!(gpu.canvas_cache_stats().outline_passes, 1);
    check(&gpu, &doc);
    assert_eq!(gpu.canvas_cache_stats().selection_upload_bytes, 8);
    Arc::make_mut(doc.selection.as_mut().unwrap())[1] = 255;
    check(&gpu, &doc);
    doc.selection = None;
    check(&gpu, &doc);
    for mode in BlendMode::ALL {
        doc.layers[1].blend_mode = mode;
        doc.layers[1].opacity = 137;
        check(&gpu, &doc);
    }
    doc.layers[1].visible = false;
    check(&gpu, &doc);
    doc.layers[1].visible = true;
    assert_eq!(
        gpu.canvas_cache_stats().layer_upload_bytes,
        stats.layer_upload_bytes
    );
    let pixel_allocation = doc.layers[1].pixels.as_ptr();
    Arc::make_mut(&mut doc.layers[1].pixels)[0] = [0, 255, 12, 128];
    assert_eq!(
        doc.layers[1].pixels.as_ptr(),
        pixel_allocation,
        "Caching must not force a copy of uniquely owned pixel vectors"
    );
    check(&gpu, &doc);
    assert_eq!(
        gpu.canvas_cache_stats().layer_upload_bytes,
        stats.layer_upload_bytes + 4
    );
    doc.layers.swap(0, 1);
    check(&gpu, &doc);
    let mut editor = Editor::new(doc);
    editor.edit("Pixels", |d| {
        Arc::make_mut(&mut d.layers[0].pixels)[20] = [255; 4]
    });
    check(&gpu, &editor.document);
    editor.undo();
    check(&gpu, &editor.document);
    editor.redo();
    check(&gpu, &editor.document);
    editor.document.add_layer();
    check(&gpu, &editor.document);
    editor.document.layers.pop();
    // Removing a layer requires restoring a valid active index.
    editor.document.active = 0;
    check(&gpu, &editor.document);
    editor.document.width = 9;
    editor.document.height = 7;
    check(&gpu, &editor.document);
    check(&gpu, &Document::new(5, 3, [255; 4]).unwrap());
    assert_eq!(gpu.read_pixels(&original.pixels).unwrap(), original_pixels);
    assert_eq!(texture_pixels(&gpu, &original), original_texture);
    eprintln!("Retained uploads: {:?}", gpu.canvas_cache_stats());
}

#[test]
fn changed_rectangles_are_exact_for_sparse_dense_and_alpha_changes() {
    for width in 1..=19 {
        for height in 1..=13 {
            let before = vec![[12, 34, 56, 78]; width * height];
            assert_eq!(changed_rectangle(&before, &before, width), None);
            for pattern in 0..9 {
                let mut after = before.clone();
                let mut expected = [width, height, 0, 0];
                for y in 0..height {
                    for x in 0..width {
                        if (x * 17 + y * 31 + pattern * 7) % 11 < pattern {
                            after[y * width + x][pattern % 4] ^= 255;
                            expected = [
                                expected[0].min(x),
                                expected[1].min(y),
                                expected[2].max(x + 1),
                                expected[3].max(y + 1),
                            ];
                        }
                    }
                }
                assert_eq!(
                    changed_rectangle(&before, &after, width),
                    (expected[0] < expected[2]).then_some(expected)
                );
            }
            for index in [0, width - 1, width * (height - 1), width * height - 1] {
                let mut after = before.clone();
                after[index][3] ^= 255;
                assert_eq!(
                    changed_rectangle(&before, &after, width),
                    Some([
                        index % width,
                        index / width,
                        index % width + 1,
                        index / width + 1
                    ])
                );
            }
        }
    }
}

#[test]
#[ignore = "Requires an explicitly verified hardware GPU"]
fn rendering_switches_match_reference_for_multilayer_rectangle_edits_and_masks() {
    let gpu = pollster::block_on(Gpu::headless()).unwrap();
    assert_ne!(gpu.info.device_type, wgpu::DeviceType::Cpu);
    for rectangle_uploads in [false, true] {
        for separate_outline in [false, true] {
            let options = CanvasOptions {
                rectangle_uploads,
                separate_outline,
            };
            let mut doc = Document::new(67, 41, [30, 90, 120, 170]).unwrap();
            doc.add_layer();
            doc.layers[1].pixels = Arc::new(
                (0..67 * 41)
                    .map(|i| [(i * 17) as u8, (i / 3) as u8, 87, (i % 256) as u8])
                    .collect(),
            );
            let compare = |doc: &Document| {
                let expected = gpu.compose_display(doc, true).unwrap();
                let actual = gpu.compose_canvas_with_options(doc, options).unwrap();
                assert_eq!(
                    gpu.read_pixels(&actual.pixels).unwrap(),
                    gpu.read_pixels(&expected.pixels).unwrap(),
                    "{options:?}"
                );
                assert_eq!(
                    texture_pixels(&gpu, &actual),
                    texture_pixels(&gpu, &expected),
                    "{options:?}"
                );
            };
            compare(&doc);
            for (x, y, w, h) in [
                (3, 5, 7, 9),
                (0, 2, 67, 3),
                (66, 40, 1, 1),
                (0, 0, 1, 1),
                (17, 20, 32, 17),
            ] {
                for layer in 0..2 {
                    let pixels = Arc::make_mut(&mut doc.layers[layer].pixels);
                    for row in y..y + h {
                        for col in x..x + w {
                            pixels[row * 67 + col] = [71, 93, 153, 111];
                        }
                    }
                }
                compare(&doc);
            }
            doc.selection = Some(Arc::new(
                (0..67 * 41)
                    .map(|i| if i % 67 < 33 && i % 11 != 0 { 128 } else { 0 })
                    .collect(),
            ));
            compare(&doc);
            doc.selection = Some(Arc::new(vec![0; 67 * 41]));
            compare(&doc);
            doc.selection = None;
            compare(&doc);
            let before = gpu.canvas_cache_stats();
            // New allocation containing equal pixels must not trigger a transfer
            // or composition when exact rectangle comparison is enabled.
            doc.layers[1].pixels = Arc::new(doc.layers[1].pixels.as_ref().clone());
            compare(&doc);
            let after = gpu.canvas_cache_stats();
            if rectangle_uploads {
                assert_eq!(before.layer_upload_bytes, after.layer_upload_bytes);
                if separate_outline {
                    assert_eq!(before.composition_passes, after.composition_passes);
                }
            }
            // Exercise the presentation pass's checker blending at every alpha,
            // with all-zero and nontrivial masks (including partial coverage).
            let mut alpha = Document::new(256, 2, [0; 4]).unwrap();
            alpha.layers[0].pixels = Arc::new(
                (0..512)
                    .map(|i| [i as u8, 255 - (i % 256) as u8, (i * 17) as u8, i as u8])
                    .collect(),
            );
            alpha.selection = Some(Arc::new(vec![0; 512]));
            compare(&alpha);
            alpha.selection = Some(Arc::new(
                (0..512).map(|i| if i % 3 == 0 { 127 } else { 0 }).collect(),
            ));
            compare(&alpha);
        }
    }
}
