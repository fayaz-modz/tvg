use anyhow::{Context, Result};
use std::path::Path;

pub fn svg_to_raster(svg: &str, output: &Path, extra_font_paths: &[std::path::PathBuf], scale: f32) -> Result<()> {
    let ext = output.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let is_png = ext == "png";
    let is_jpg = ext == "jpg" || ext == "jpeg";
    if !is_png && !is_jpg {
        anyhow::bail!("unsupported raster format: .{ext}");
    }

    let mut fontdb = resvg::usvg::fontdb::Database::new();
    fontdb.load_system_fonts();

    // Load any downloaded/cached fonts (Google Fonts or user-supplied)
    for path in extra_font_paths {
        fontdb.load_font_file(path).ok();
    }

    // Set generic family aliases - prefer loaded custom fonts first if they match
    fontdb.set_serif_family("FreeSerif".to_string());
    fontdb.set_sans_serif_family("FreeSans".to_string());
    fontdb.set_monospace_family("FreeMono".to_string());

    println!("Loaded {} fonts (system + {} custom)", fontdb.len(), extra_font_paths.len());

    let mut opt = resvg::usvg::Options::default();
    opt.font_family = "FreeSans".to_string();
    opt.fontdb = std::sync::Arc::new(fontdb);
    let tree = resvg::usvg::Tree::from_str(svg, &opt)
        .context("failed to parse SVG for rasterization")?;

    let size = tree.size();
    let scale = scale.max(0.1);
    let w = (size.width() * scale).ceil() as u32;
    let h = (size.height() * scale).ceil() as u32;
    if w == 0 || h == 0 {
        anyhow::bail!("SVG has zero dimensions ({w}x{h}) at scale {scale}");
    }

    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)
        .context("failed to create pixmap")?;

    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    if is_png {
        let png_bytes = pixmap.encode_png()
            .context("failed to encode PNG")?;
        std::fs::write(output, png_bytes)
            .context("failed to write PNG")?;
    } else {
        let raw = pixmap.data();
        let img = image::RgbaImage::from_raw(w, h, raw.to_vec())
            .context("failed to create image buffer")?;
        let rgb = image::DynamicImage::ImageRgba8(img).to_rgb8();
        rgb.save_with_format(output, image::ImageFormat::Jpeg)
            .context("failed to write JPEG")?;
    }

    Ok(())
}

