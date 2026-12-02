//! Retained canvas inputs. Pixel math and output ownership stay in the compositor.
use super::*;
use std::sync::{Arc, Weak};

/// Independent renderer switches for controlled benchmarks; tools do not use them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct CanvasOptions {
    pub rectangle_uploads: bool,
    pub separate_outline: bool,
}
impl Default for CanvasOptions {
    fn default() -> Self {
        Self {
            rectangle_uploads: true,
            separate_outline: true,
        }
    }
}

/// Cumulative work on the interactive canvas, excluding output textures/buffers.
#[derive(Clone, Copy, Debug, Default, serde::Serialize)]
pub struct CanvasCacheStats {
    pub frames: u64,
    pub input_buffer_allocations: u64,
    pub layer_upload_bytes: u64,
    pub selection_upload_bytes: u64,
    pub composition_passes: u64,
    pub outline_passes: u64,
    pub layer_upload_rectangles: u64,
}

#[derive(Default)]
pub(super) struct CanvasCache {
    inputs: Option<Inputs>,
    options: Option<CanvasOptions>,
    composite: Option<RenderedImage>,
    display: Option<RenderedImage>,
    pub(super) stats: CanvasCacheStats,
}

struct Inputs {
    dimensions: [u32; 2],
    layer_count: usize,
    source: wgpu::Buffer,
    metadata: wgpu::Buffer,
    params: wgpu::Buffer,
    selection: wgpu::Buffer,
    // Weak references keep allocation identities from being reused. make_mut
    // dissociates them on an edit, without forcing a pixel-vector copy when
    // the document is the only strong owner. Never dereference these pointers.
    pixels: Vec<Weak<Vec<Pixel>>>,
    last_metadata: Vec<[u32; 4]>,
    last_params: [u32; 4],
    mask: Option<Weak<Vec<u8>>>,
    // An exact upload shadow catches edits from every tool, undo and imports.
    // It does not add strong Arc owners or change document mutation semantics.
    shadow: Vec<Vec<Pixel>>,
    damage: Option<wgpu::Buffer>,
}

#[derive(Default)]
struct Changes {
    composite: bool,
    selection: bool,
}

/// Tight, half-open bounding rectangle of all changed pixels. Whole-row equality
/// uses the slice comparison's byte-wise fast path on unchanged scanlines.
fn changed_rectangle(before: &[Pixel], after: &[Pixel], width: usize) -> Option<[usize; 4]> {
    let mut bounds = [width, before.len() / width, 0, 0];
    for (y, (a, b)) in before
        .chunks_exact(width)
        .zip(after.chunks_exact(width))
        .enumerate()
    {
        if a != b {
            let left = a.iter().zip(b).position(|(a, b)| a != b).unwrap();
            let right = width - a.iter().zip(b).rev().position(|(a, b)| a != b).unwrap();
            bounds = [
                bounds[0].min(left),
                bounds[1].min(y),
                bounds[2].max(right),
                y + 1,
            ];
        }
    }
    (bounds[0] < bounds[2]).then_some(bounds)
}

impl Inputs {
    fn new(gpu: &Gpu, doc: &Document) -> Self {
        let pixel_bytes = u64::from(doc.width) * u64::from(doc.height) * 4;
        let buffer = |name, size, usage| {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(name),
                size,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        Self {
            dimensions: [doc.width, doc.height],
            layer_count: doc.layers.len(),
            source: buffer(
                "Retained layer pixels",
                pixel_bytes * doc.layers.len() as u64,
                wgpu::BufferUsages::STORAGE,
            ),
            metadata: buffer(
                "Retained layer properties",
                doc.layers.len() as u64 * 16,
                wgpu::BufferUsages::STORAGE,
            ),
            params: buffer(
                "Retained canvas dimensions",
                16,
                wgpu::BufferUsages::UNIFORM,
            ),
            selection: buffer(
                "Retained selection outline",
                (pixel_bytes / 4).div_ceil(32) * 4,
                wgpu::BufferUsages::STORAGE,
            ),
            pixels: Vec::new(),
            last_metadata: Vec::new(),
            last_params: [0; 4],
            mask: None,
            shadow: Vec::new(),
            damage: None,
        }
    }

    fn update(
        &mut self,
        gpu: &Gpu,
        doc: &Document,
        options: CanvasOptions,
        stats: &mut CanvasCacheStats,
    ) -> Changes {
        let mut changes = Changes::default();
        let layer_bytes = u64::from(doc.width) * u64::from(doc.height) * 4;
        let width = doc.width as usize;
        let height = doc.height as usize;
        let mut packed_damage = Vec::new();
        let mut copies = Vec::new();
        for (index, layer) in doc.layers.iter().enumerate() {
            if self
                .pixels
                .get(index)
                .is_none_or(|old| old.as_ptr() != Arc::as_ptr(&layer.pixels))
            {
                let rect = if options.rectangle_uploads && index < self.shadow.len() {
                    changed_rectangle(&self.shadow[index], &layer.pixels, width)
                } else {
                    Some([0, 0, width, height])
                };
                if let Some([x0, y0, x1, y1]) = rect {
                    changes.composite = true;
                    stats.layer_upload_rectangles += 1;
                    stats.layer_upload_bytes += ((x1 - x0) * (y1 - y0) * 4) as u64;
                    if x0 == 0 && x1 == width {
                        gpu.queue.write_buffer(
                            &self.source,
                            index as u64 * layer_bytes + (y0 * width * 4) as u64,
                            bytemuck::cast_slice(&layer.pixels[y0 * width..y1 * width]),
                        );
                    } else {
                        for y in y0..y1 {
                            let row = y * width + x0..y * width + x1;
                            copies.push((
                                packed_damage.len() as u64 * 4,
                                index as u64 * layer_bytes + (row.start * 4) as u64,
                                (row.len() * 4) as u64,
                            ));
                            packed_damage.extend_from_slice(&layer.pixels[row]);
                        }
                    }
                    if options.rectangle_uploads && index < self.shadow.len() {
                        for y in y0..y1 {
                            let row = y * width + x0..y * width + x1;
                            self.shadow[index][row.clone()].copy_from_slice(&layer.pixels[row]);
                        }
                    }
                }
                if options.rectangle_uploads && index == self.shadow.len() {
                    self.shadow.push(layer.pixels.as_ref().clone());
                }
            }
        }
        if !packed_damage.is_empty() {
            let bytes = bytemuck::cast_slice(&packed_damage);
            if self
                .damage
                .as_ref()
                .is_none_or(|b| b.size() < bytes.len() as u64)
            {
                self.damage = Some(gpu.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Rectangle upload staging"),
                    size: bytes.len() as u64,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: false,
                }));
                stats.input_buffer_allocations += 1;
            }
            let damage = self.damage.as_ref().unwrap();
            gpu.queue.write_buffer(damage, 0, bytes);
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            for (from, to, bytes) in copies {
                encoder.copy_buffer_to_buffer(damage, from, &self.source, to, bytes);
            }
            gpu.queue.submit([encoder.finish()]);
        }
        self.pixels = doc
            .layers
            .iter()
            .map(|l| Arc::downgrade(&l.pixels))
            .collect();
        let metadata: Vec<_> = doc
            .layers
            .iter()
            .map(|l| [l.opacity as u32, l.blend_mode as u32, l.visible as u32, 0])
            .collect();
        if metadata != self.last_metadata {
            changes.composite = true;
            gpu.queue
                .write_buffer(&self.metadata, 0, bytemuck::cast_slice(&metadata));
            self.last_metadata = metadata;
        }
        let params = [
            doc.width,
            doc.height,
            doc.layers.len() as u32,
            u32::from(!options.separate_outline && doc.selection.is_some()),
        ];
        if params != self.last_params {
            gpu.queue
                .write_buffer(&self.params, 0, bytemuck::cast_slice(&params));
            self.last_params = params;
        }
        let same_mask = match (&self.mask, &doc.selection) {
            (Some(old), Some(new)) => old.as_ptr() == Arc::as_ptr(new),
            (None, None) => true,
            _ => false,
        };
        if !same_mask {
            changes.selection = true;
            if let Some(mask) = &doc.selection {
                let mut packed = vec![0u32; mask.len().div_ceil(32)];
                for (i, &value) in mask.iter().enumerate() {
                    if value != 0 {
                        packed[i / 32] |= 1 << (i % 32);
                    }
                }
                gpu.queue
                    .write_buffer(&self.selection, 0, bytemuck::cast_slice(&packed));
                stats.selection_upload_bytes += packed.len() as u64 * 4;
            }
            // No clearing upload is required when the shader's outline flag is off.
            self.mask = doc.selection.as_ref().map(Arc::downgrade);
        }
        changes
    }
}

impl CanvasCache {
    pub(super) fn render(
        &mut self,
        gpu: &Gpu,
        doc: &Document,
        options: CanvasOptions,
    ) -> Result<RenderedImage> {
        if self.inputs.as_ref().is_none_or(|inputs| {
            inputs.dimensions != [doc.width, doc.height] || inputs.layer_count != doc.layers.len()
        }) || self.options != Some(options)
        {
            self.inputs = Some(Inputs::new(gpu, doc));
            self.options = Some(options);
            self.composite = None;
            self.display = None;
            self.stats.input_buffer_allocations += 4;
        }
        let inputs = self.inputs.as_mut().expect("Canvas inputs initialized");
        let changes = inputs.update(gpu, doc, options, &mut self.stats);
        let recompose = !options.separate_outline || changes.composite || self.composite.is_none();
        if recompose {
            self.composite = Some(gpu.compose_resources(
                doc,
                &inputs.source,
                &inputs.metadata,
                &inputs.params,
                &inputs.selection,
            )?);
            self.stats.composition_passes += 1;
        }
        let composite = self.composite.as_ref().unwrap();
        let rendered = if !options.separate_outline || doc.selection.is_none() {
            self.display = None;
            composite.clone()
        } else {
            if recompose || changes.selection || self.display.is_none() {
                self.display =
                    Some(gpu.present_canvas(doc, composite, &inputs.params, &inputs.selection));
                self.stats.outline_passes += 1;
            }
            self.display.as_ref().unwrap().clone()
        };
        self.stats.frames += 1;
        Ok(rendered)
    }
}

#[cfg(test)]
#[path = "canvas_tests.rs"]
mod tests;
