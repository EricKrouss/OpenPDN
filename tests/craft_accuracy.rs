use craft_cms::Builtin;
use image::{ExtendedColorType, ImageEncoder};
use openpdn::project;

fn profiled_png(profile: Builtin, pixels: &[u8]) -> tempfile::NamedTempFile {
    let file = tempfile::Builder::new().suffix(".png").tempfile().unwrap();
    let mut encoder = image::codecs::png::PngEncoder::new(file.reopen().unwrap());
    encoder
        .set_icc_profile(profile.profile().to_bytes().as_ref().clone())
        .unwrap();
    encoder
        .write_image(
            pixels,
            (pixels.len() / 4) as u32,
            1,
            ExtendedColorType::Rgba8,
        )
        .unwrap();
    file
}

#[test]
fn embedded_linear_rgb_is_converted_on_the_normal_open_path() {
    let file = profiled_png(
        Builtin::LinearSrgb,
        &[128, 64, 32, 97, 0, 128, 255, 0, 255, 255, 255, 255],
    );
    let doc = project::open(file.path()).unwrap();
    // IEC 61966-2-1's transfer curve, evaluated independently.
    let encode = |byte: u8| {
        let linear = f64::from(byte) / 255.;
        let value = if linear <= 0.0031308 {
            12.92 * linear
        } else {
            1.055 * linear.powf(1. / 2.4) - 0.055
        };
        (value * 255.).round() as u8
    };
    let expected = [encode(128), encode(64), encode(32), 97];
    eprintln!(
        "linear ICC import {:?}, expected {expected:?}",
        doc.layers[0].pixels[0]
    );
    for (actual, expected) in doc.layers[0].pixels[0].into_iter().zip(expected) {
        assert!(actual.abs_diff(expected) <= 1);
    }
    assert_eq!(doc.layers[0].pixels[1][3], 0);
    assert_eq!(doc.layers[0].pixels[2], [255; 4]);
}

#[test]
fn postscript_font_alias_keeps_the_requested_face() {
    use openpdn::content::{TextOptions, TextRenderer};
    let mut renderer = TextRenderer::default();
    let normal = renderer
        .layout(
            "iiii WWWW 0123456789",
            &TextOptions {
                family: "Hack".into(),
                ..Default::default()
            },
        )
        .unwrap();
    let alias = renderer
        .layout(
            "iiii WWWW 0123456789",
            &TextOptions {
                family: "Hack-Regular".into(),
                ..Default::default()
            },
        )
        .unwrap();
    eprintln!(
        "font family width {}, PostScript alias width {}",
        normal.lines[0].width, alias.lines[0].width
    );
    assert_eq!(normal.lines[0].width, alias.lines[0].width);
    assert_eq!(normal.lines[0].cursors, alias.lines[0].cursors);
    let mut expected = openpdn::document::Document::new(240, 80, [0; 4]).unwrap();
    let mut actual = expected.clone();
    for (document, family) in [(&mut expected, "Hack"), (&mut actual, "Hack-Regular")] {
        renderer
            .render(
                document,
                "iiii WWWW 0123456789",
                (8, 8),
                [128, 64, 200, 137],
                &TextOptions {
                    family: family.into(),
                    ..Default::default()
                },
            )
            .unwrap();
    }
    assert_eq!(actual.layers[0].pixels, expected.layers[0].pixels);
}

fn perceptual_error(expected: &[[u8; 4]], actual: &[[u8; 4]]) -> craft_render_parity::Report {
    let linear = |pixels: &[[u8; 4]]| {
        pixels
            .iter()
            .flat_map(|p| {
                p[..3].iter().map(|&v| {
                    let s = f32::from(v) / 255.;
                    if s <= 0.04045 {
                        s / 12.92
                    } else {
                        ((s + 0.055) / 1.055).powf(2.4)
                    }
                })
            })
            .collect::<Vec<_>>()
    };
    let expected_rgb = linear(expected);
    let actual_rgb = linear(actual);
    let expected =
        craft_render_parity::Image::new(expected.len() as u32, 1, &expected_rgb).unwrap();
    let actual = craft_render_parity::Image::new(actual.len() as u32, 1, &actual_rgb).unwrap();
    craft_render_parity::compare(&expected, &actual).unwrap()
}

#[test]
fn render_comparison_measures_the_import_error_and_detects_a_regression() {
    let source = [[128, 64, 32, 97]];
    let expected = [[188, 137, 99, 97]];
    let file = profiled_png(Builtin::LinearSrgb, bytemuck::cast_slice(&source));
    let actual = project::open(file.path()).unwrap();
    let before = perceptual_error(&expected, &source);
    let after = perceptual_error(&expected, &actual.layers[0].pixels);
    eprintln!("ICC error before: {before}; after: {after}");
    assert!(before.max_delta_e > 20.);
    assert!(after.within(&craft_render_parity::Tolerance::BASELINE));
    assert!(!before.within(&craft_render_parity::Tolerance::BASELINE));
    assert_eq!(actual.layers[0].pixels[0][3], expected[0][3]);
}

#[test]
fn curve_renderer_tracks_dense_cubic_coverage() {
    use kurbo::{CubicBez, ParamCurve, Point};
    use openpdn::{
        document::Document,
        line::{CurveMode, LineDash, LineOptions},
    };
    use tiny_skia::{LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, StrokeDash, Transform};

    let points = [
        [32.5f32, 128.5],
        [32.5, 1.5],
        [223.5, 255.5],
        [223.5, 128.5],
    ];
    let p = points.map(|p| Point::new(f64::from(p[0]), f64::from(p[1])));
    let cubic = CubicBez::new(p[0], p[1], p[2], p[3]);
    let start = (p[0].x, p[0].y + 0.4999);
    let end = (p[3].x, p[3].y - 0.4999);
    let width = 2.5;
    let pattern = vec![2. * width, 2. * width];
    let mut dense = PathBuilder::new();
    dense.move_to(start.0 as f32, start.1 as f32);
    for i in 0..=8192 {
        let point = cubic.eval(i as f64 / 8192.);
        dense.line_to(point.x as f32, point.y as f32);
    }
    dense.line_to(end.0 as f32, end.1 as f32);
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    let raster = |path: tiny_skia::Path, dash| {
        let mut pixmap = Pixmap::new(256, 256).unwrap();
        pixmap.stroke_path(
            &path,
            &paint,
            &Stroke {
                width,
                line_cap: LineCap::Square,
                line_join: LineJoin::Round,
                dash,
                ..Default::default()
            },
            Transform::identity(),
            None,
        );
        pixmap
            .pixels()
            .iter()
            .map(|p| p.alpha())
            .collect::<Vec<_>>()
    };
    let reference = raster(dense.finish().unwrap(), StrokeDash::new(pattern, width));
    let mut document = Document::new(256, 256, [0; 4]).unwrap();
    document
        .draw_curve(
            points,
            [255; 4],
            &LineOptions {
                mode: CurveMode::Bezier,
                width,
                dash: LineDash::Dash,
                ..Default::default()
            },
        )
        .unwrap();
    let current: Vec<_> = document.layers[0].pixels.iter().map(|p| p[3]).collect();
    let error = |mask: &[u8]| {
        mask.iter()
            .zip(&reference)
            .map(|(a, b)| u64::from(a.abs_diff(*b)))
            .sum::<u64>()
    };
    let current_error = error(&current);
    let mean_error = current_error as f64 / reference.len() as f64;
    eprintln!("Dense cubic alpha error={current_error}, mean={mean_error:.6}");
    // The previous polyline path produced 3852 total error (0.0588 per pixel).
    // This independently sampled curve checks the normal drawing entry point.
    assert!(mean_error < 0.02);
}

#[test]
fn tagged_rgb_import_agrees_with_an_independent_icc_engine() {
    use moxcms::{ColorProfile, Layout, RenderingIntent, TransformOptions};
    let pixels: Vec<u8> = (0..64)
        .flat_map(|i| {
            [
                (i * 53 % 256) as u8,
                (i * 97 % 256) as u8,
                (i * 151 % 256) as u8,
                (i * 61 % 256) as u8,
            ]
        })
        .collect();
    for profile in [
        Builtin::Srgb,
        Builtin::LinearSrgb,
        Builtin::DisplayP3,
        Builtin::AdobeRgbCompat,
        Builtin::ProPhotoCompat,
    ] {
        let bytes = profile.profile().to_bytes();
        let reference_profile = ColorProfile::new_from_slice(&bytes).unwrap();
        let reference = reference_profile
            .create_transform_8bit(
                Layout::Rgba,
                &ColorProfile::new_srgb(),
                Layout::Rgba,
                TransformOptions {
                    rendering_intent: RenderingIntent::RelativeColorimetric,
                    ..Default::default()
                },
            )
            .unwrap();
        let mut expected = vec![0; pixels.len()];
        reference.transform(&pixels, &mut expected).unwrap();
        let file = profiled_png(profile, &pixels);
        let actual = project::open(file.path()).unwrap();
        let actual = bytemuck::cast_slice::<[u8; 4], u8>(&actual.layers[0].pixels);
        let max_error = actual
            .as_chunks::<4>()
            .0
            .iter()
            .zip(expected.as_chunks::<4>().0)
            .flat_map(|(a, b)| a[..3].iter().zip(&b[..3]).map(|(&a, &b)| a.abs_diff(b)))
            .max()
            .unwrap();
        for (actual, original) in actual
            .as_chunks::<4>()
            .0
            .iter()
            .zip(pixels.as_chunks::<4>().0)
        {
            assert_eq!(actual[3], original[3]);
        }
        eprintln!("{profile:?} import versus moxcms, max byte error={max_error}");
        assert!(max_error <= 2, "{profile:?}: {max_error}");
    }
}

#[test]
fn untagged_images_and_srgb_samples_keep_their_bytes() {
    let pixels = [17, 43, 111, 0, 128, 129, 130, 128, 253, 254, 255, 255];
    let untagged = tempfile::Builder::new().suffix(".png").tempfile().unwrap();
    image::codecs::png::PngEncoder::new(untagged.reopen().unwrap())
        .write_image(&pixels, 3, 1, ExtendedColorType::Rgba8)
        .unwrap();
    for file in [untagged, profiled_png(Builtin::Srgb, &pixels)] {
        let document = project::open(file.path()).unwrap();
        assert_eq!(
            bytemuck::cast_slice::<[u8; 4], u8>(&document.layers[0].pixels),
            pixels
        );
        let mut saved = std::io::Cursor::new(Vec::new());
        project::write_project(&document, &mut saved).unwrap();
        saved.set_position(0);
        let reopened = project::read_project(saved).unwrap();
        assert_eq!(reopened.layers[0].pixels, document.layers[0].pixels);
    }
}

#[test]
fn gray_profile_uses_its_tone_curve_and_keeps_alpha() {
    let file = tempfile::Builder::new().suffix(".png").tempfile().unwrap();
    let mut encoder = image::codecs::png::PngEncoder::new(file.reopen().unwrap());
    encoder
        .set_icc_profile(Builtin::GrayGamma22.profile().to_bytes().as_ref().clone())
        .unwrap();
    encoder
        .write_image(&[64, 17, 128, 0, 192, 255], 3, 1, ExtendedColorType::La8)
        .unwrap();
    let doc = project::open(file.path()).unwrap();
    for (pixel, (gray, alpha)) in
        doc.layers[0]
            .pixels
            .iter()
            .zip([(64u8, 17), (128, 0), (192, 255)])
    {
        let linear = (f64::from(gray) / 255.).powf(2.2);
        let expected = ((1.055 * linear.powf(1. / 2.4) - 0.055) * 255.).round() as u8;
        assert!(
            pixel[..3].iter().all(|&v| v.abs_diff(expected) <= 1),
            "{pixel:?} versus {expected}"
        );
        assert_eq!(pixel[3], alpha);
    }
}
