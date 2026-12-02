//! Normalize tagged raster imports into the editor's sRGB working space.
use crate::document::Pixel;
use anyhow::{Context, Result};
use craft_cms::{Builtin, ColorSpace, Profile, TransformOptions, transform};

pub(crate) fn import_to_srgb(pixels: &mut [Pixel], icc: &[u8]) -> Result<()> {
    let profile = Profile::parse(icc).context("Could not read the image's embedded ICC profile")?;
    let source = match profile.color_space {
        ColorSpace::Rgb => profile,
        ColorSpace::Gray => profile
            .gray_as_rgb()
            .context("The embedded gray ICC profile has no usable tone curve")?,
        // The image decoders have already converted CMYK and other source spaces
        // to RGB. Applying their original profile to those RGB values is invalid.
        _ => return Ok(()),
    };
    let destination = Builtin::Srgb.profile();
    if source.same_bytes(destination) {
        return Ok(());
    }
    let conversion = transform::cached(&source, destination, TransformOptions::default())
        .context("Could not convert the image's embedded ICC profile to sRGB")?;
    // Transform into a separate buffer so a rejected profile cannot leave
    // partially converted pixels. Alpha is copied verbatim, including zero.
    let mut converted = vec![[0; 4]; pixels.len()];
    conversion
        .convert_u8(
            bytemuck::cast_slice(pixels),
            4,
            bytemuck::cast_slice_mut(&mut converted),
            4,
            true,
        )
        .context("Could not convert the image's colors to sRGB")?;
    pixels.copy_from_slice(&converted);
    Ok(())
}
