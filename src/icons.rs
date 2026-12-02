//! Original vector icons on a shared 24-unit grid.
use eframe::egui::{self, Color32, Rect};
use kurbo::{BezPath, PathEl};
use std::collections::HashMap;
use std::fmt::Write as _;
macro_rules! icons {
    ($($variant:ident => $name:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Icon { $($variant),+ }
        impl Icon {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];
            pub fn name(self) -> &'static str { match self { $(Self::$variant => $name),+ } }
            pub fn named(name: &str) -> Option<Self> { match name { $($name => Some(Self::$variant)),+, _ => None } }
        }
    };
}
icons! {
    RectangleSelect => "rect", MovePixels => "move", Lasso => "lasso", MoveSelection => "move-selection",
    EllipseSelect => "ellipse", Zoom => "zoom", MagicWand => "wand", Pan => "pan", Bucket => "bucket",
    Gradient => "gradient", Brush => "brush", Eraser => "eraser", Pencil => "pencil", Picker => "picker",
    ToolBlend => "tool-blend", HatchFill => "hatch-fill",
    SwapColors => "swap-colors", ResetColors => "reset-colors", Palette => "palette", AddColor => "add-color",
    SelectionRatio => "selection-ratio", SelectionSize => "selection-size",
    BrushCircle => "brush-circle", BrushSquare => "brush-square", BrushHardness => "brush-hardness",
    BrushSpacing => "brush-spacing", BrushAntialias => "brush-antialias", BrushSmoothing => "brush-smoothing", BrushPressure => "brush-pressure",
    CloneStamp => "stamp", Recolor => "recolor", Text => "text", Line => "line", Shapes => "shapes",
    DragDrop => "drag-drop", New => "new", Open => "open", Save => "save", Print => "print", Cut => "cut",
    Copy => "copy", Paste => "paste", Crop => "crop", Deselect => "deselect", Undo => "undo", Redo => "redo",
    Grid => "grid", Rulers => "rulers", Tools => "tools", History => "history", Layers => "layers", Colors => "colors",
    FloatWindow => "float-window", DockWindow => "dock-window",
    Add => "add", Delete => "delete", Duplicate => "duplicate", Up => "up", Down => "down", Merge => "merge",
    Properties => "properties", Close => "close", FlipHorizontal => "flip-horizontal", FlipVertical => "flip-vertical",
    Rotate => "rotate", Resize => "resize", CanvasSize => "canvas-size", Flatten => "flatten",
    AutoLevel => "auto-level", BlackWhite => "black-white", BrightnessContrast => "brightness-contrast", Curves => "curves",
    Exposure => "exposure", HighlightsShadows => "highlights-shadows", HueSaturation => "hue-saturation",
    InvertAlpha => "invert-alpha", InvertColors => "invert-colors", Levels => "levels", Posterize => "posterize",
    Sepia => "sepia", TemperatureTint => "temperature-tint",
    InkSketch => "ink-sketch", OilPainting => "oil-painting", PencilSketch => "pencil-sketch",
    Bokeh => "bokeh", Fragment => "fragment", GaussianBlur => "gaussian-blur", Median => "median", MotionBlur => "motion-blur",
    RadialBlur => "radial-blur", SketchBlur => "sketch-blur", SquareBlur => "square-blur", SurfaceBlur => "surface-blur", ZoomBlur => "zoom-blur",
    Quantize => "quantize", Bulge => "bulge", Crystalize => "crystalize", Dents => "dents", FrostedGlass => "frosted-glass",
    Morphology => "morphology", Pixelate => "pixelate", PolarInversion => "polar-inversion", TileReflection => "tile-reflection", Twist => "twist",
    AddNoise => "add-noise", ReduceNoise => "reduce-noise", DropShadow => "drop-shadow", Glow => "glow", RedEye => "red-eye",
    Sharpen => "sharpen", SoftenPortrait => "soften-portrait", Straighten => "straighten", Vignette => "vignette",
    Clouds => "clouds", Julia => "julia", Mandelbrot => "mandelbrot", Turbulence => "turbulence",
    EdgeDetect => "edge-detect", Emboss => "emboss", Outline => "outline", Relief => "relief"
}

mod glyphs;
use glyphs::artwork;

#[derive(Clone, Copy)]
enum Ink {
    Foreground,
    Accent,
    Alert,
    White,
}

fn color(ink: Ink, dark: bool, enabled: bool) -> Color32 {
    let [r, g, b] = match (ink, dark, enabled) {
        (_, true, false) => [116, 126, 141],
        (_, false, false) => [128, 139, 153],
        (Ink::Foreground, true, true) => [226, 233, 244],
        (Ink::Foreground, false, true) => [40, 55, 75],
        (Ink::Accent, true, true) => [111, 182, 255],
        (Ink::Accent, false, true) => [23, 101, 193],
        (Ink::Alert, true, true) => [255, 142, 151],
        (Ink::Alert, false, true) => [181, 45, 65],
        (Ink::White, _, true) => [255, 255, 255],
    };
    Color32::from_rgb(r, g, b)
}

const STROKE_WIDTH: f32 = 1.85;

#[derive(Clone, Copy)]
struct Mark {
    path: &'static str,
    ink: Ink,
    filled: bool,
}

const fn stroke(path: &'static str, ink: Ink) -> Mark {
    Mark {
        path,
        ink,
        filled: false,
    }
}

const fn fill(path: &'static str, ink: Ink) -> Mark {
    Mark {
        path,
        ink,
        filled: true,
    }
}

fn rasterize(marks: &[Mark], side: u32, dark: bool, enabled: bool) -> tiny_skia::Pixmap {
    use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};
    let mut pixmap = Pixmap::new(side, side).expect("Valid icon dimensions");
    let transform = Transform::from_scale(side as f32 / 24., side as f32 / 24.);
    let stroke = Stroke {
        width: STROKE_WIDTH,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    for mark in marks {
        let mut path = PathBuilder::new();
        for element in BezPath::from_svg(mark.path)
            .expect("Valid authored icon path")
            .elements()
        {
            match *element {
                PathEl::MoveTo(p) => path.move_to(p.x as f32, p.y as f32),
                PathEl::LineTo(p) => path.line_to(p.x as f32, p.y as f32),
                PathEl::QuadTo(a, p) => {
                    path.quad_to(a.x as f32, a.y as f32, p.x as f32, p.y as f32)
                }
                PathEl::CurveTo(a, b, p) => path.cubic_to(
                    a.x as f32, a.y as f32, b.x as f32, b.y as f32, p.x as f32, p.y as f32,
                ),
                PathEl::ClosePath => path.close(),
            }
        }
        let path = path.finish().expect("Nonempty icon path");
        let [r, g, b, a] = color(mark.ink, dark, enabled).to_array();
        let mut paint = Paint::default();
        paint.set_color_rgba8(r, g, b, a);
        if mark.filled {
            pixmap.fill_path(&path, &paint, FillRule::Winding, transform, None);
        } else {
            pixmap.stroke_path(&path, &paint, &stroke, transform, None);
        }
    }
    pixmap
}

type TextureCache = HashMap<(Icon, u32, bool, bool), egui::TextureHandle>;

/// Keep toolbar glyphs square and rasterize once per physical size and theme.
pub fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, enabled: bool) {
    if !rect.is_positive() || !painter.is_visible() || !rect.intersects(painter.clip_rect()) {
        return;
    }
    let ppp = painter.pixels_per_point();
    let side = (rect.size().min_elem() * ppp).round().clamp(1., 256.) as u32;
    let dark = painter.ctx().theme() == egui::Theme::Dark;
    let key = (icon, side, dark, enabled);
    let cache_id = egui::Id::new("openpdn-icon-textures");
    let cached = painter.ctx().data_mut(|data| {
        data.get_temp_mut_or_default::<TextureCache>(cache_id)
            .get(&key)
            .map(egui::TextureHandle::id)
    });
    let id = if let Some(id) = cached {
        id
    } else {
        let pixmap = rasterize(artwork(icon), side, dark, enabled);
        let image = egui::ColorImage::from_rgba_premultiplied([side as usize; 2], pixmap.data());
        let texture = painter
            .ctx()
            .load_texture(icon.name(), image, egui::TextureOptions::LINEAR);
        let id = texture.id();
        painter.ctx().data_mut(|data| {
            data.get_temp_mut_or_default::<TextureCache>(cache_id)
                .insert(key, texture);
        });
        id
    };
    let center = rect.center() * ppp;
    let top_left = (center - egui::Vec2::splat(side as f32 * 0.5)).round() / ppp;
    painter.image(
        id,
        Rect::from_min_size(top_left, egui::Vec2::splat(side as f32 / ppp)),
        Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
        Color32::WHITE,
    );
}

const APP_MARKS: &[Mark] = &[
    fill(
        "M7 1H17Q23 1 23 7V17Q23 23 17 23H7Q1 23 1 17V7Q1 1 7 1Z",
        Ink::Accent,
    ),
    stroke("M5.5 14.5L12 18.5 18.5 14.5", Ink::White),
    stroke("M5.5 10.5L12 6.5 18.5 10.5 12 14.5Z", Ink::White),
];

pub fn application_icon() -> egui::IconData {
    let pixmap = rasterize(APP_MARKS, 64, false, true);
    let rgba = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let pixel = pixel.demultiply();
            [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()]
        })
        .collect();
    egui::IconData {
        rgba,
        width: 64,
        height: 64,
    }
}

fn write_glyph(svg: &mut String, marks: &[Mark], dark: bool) {
    for mark in marks {
        let [r, g, b, _] = color(mark.ink, dark, true).to_array();
        let tint = format!("#{r:02x}{g:02x}{b:02x}");
        let (fill, stroke) = if mark.filled {
            (tint.as_str(), "none")
        } else {
            ("none", tint.as_str())
        };
        write!(
            svg,
            r#"<path d="{}" fill="{fill}" stroke="{stroke}"/>"#,
            mark.path
        )
        .unwrap();
    }
}

/// Export every icon at review size and at its nominal 16 px toolbar size.
pub fn atlas_svg() -> String {
    let columns = 8;
    let cell = [144, 76];
    let rows = (Icon::ALL.len() + 1).div_ceil(columns);
    let width = columns * cell[0];
    let height = 64 + rows * cell[1];
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><rect width="100%" height="100%" fill="#f3f6fb"/><text x="16" y="38" font-family="sans-serif" font-weight="bold" font-size="21" fill="#28374b">OpenPDN icons</text>"##
    );
    let cards = Icon::ALL
        .iter()
        .map(|&icon| (icon.name(), artwork(icon)))
        .chain([("application", APP_MARKS)]);
    for (i, (name, marks)) in cards.enumerate() {
        let x = i % columns * cell[0];
        let y = 56 + i / columns * cell[1];
        write!(svg, r##"<g transform="translate({x} {y})"><rect x="4" y="3" width="136" height="68" rx="7" fill="#ffffff"/><rect x="100" y="9" width="30" height="30" rx="5" fill="#252c37"/>"##).unwrap();
        for (left, top, scale, dark) in [
            (23, 7, 1.45, false),
            (71, 16, 2. / 3., false),
            (107, 16, 2. / 3., true),
        ] {
            write!(svg, r#"<g transform="translate({left} {top}) scale({scale})" stroke-width="{STROKE_WIDTH}" stroke-linecap="round" stroke-linejoin="round">"#).unwrap();
            write_glyph(&mut svg, marks, dark);
            svg.push_str("</g>");
        }
        write!(svg, r##"<text x="72" y="58" text-anchor="middle" font-family="sans-serif" font-size="11" fill="#28374b">{name}</text></g>"##).unwrap();
    }
    svg.push_str("</svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_glyph_is_distinct_and_visible_at_toolbar_size() {
        let mut rendered = HashSet::new();
        for &icon in Icon::ALL {
            assert_eq!(Icon::named(icon.name()), Some(icon));
            let light = rasterize(artwork(icon), 16, false, true);
            let dark = rasterize(artwork(icon), 16, true, true);
            let disabled = rasterize(artwork(icon), 16, true, false);
            assert!(
                rendered.insert(light.data().to_vec()),
                "Duplicate glyph: {icon:?}"
            );
            for state in [&light, &dark, &disabled] {
                assert!(
                    state.pixels().iter().filter(|p| p.alpha() >= 96).count() >= 10,
                    "Glyph has too little coverage: {icon:?}"
                );
                assert!(
                    state.pixels().iter().enumerate().all(|(i, p)| {
                        let (x, y) = (i % 16, i / 16);
                        !(x == 0 || x == 15 || y == 0 || y == 15) || p.alpha() <= 128
                    }),
                    "Glyph runs outside its safe area: {icon:?}"
                );
            }
            assert_ne!(dark.data(), light.data(), "{icon:?} needs a dark palette");
            assert_ne!(
                dark.data(),
                disabled.data(),
                "{icon:?} needs a disabled palette"
            );
        }
    }
}
