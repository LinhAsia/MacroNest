use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
    time::UNIX_EPOCH,
};

use anyhow::{Context, Result};
use image::{DynamicImage, GenericImageView, ImageReader, imageops::FilterType};
use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

use crate::model::{CrosshairStyle, RgbaColor};

#[derive(Clone, PartialEq, Eq, Hash)]
struct RasterAssetCacheKey {
    path: PathBuf,
    modified_at_nanos: u128,
    len: u64,
}

fn raster_asset_cache() -> &'static Mutex<HashMap<RasterAssetCacheKey, Arc<DynamicImage>>> {
    static CACHE: OnceLock<Mutex<HashMap<RasterAssetCacheKey, Arc<DynamicImage>>>> =
        OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn raster_asset_cache_key(path: &Path) -> Result<RasterAssetCacheKey> {
    let metadata = fs::metadata(path)
        .with_context(|| format!("Failed to read image metadata {}", path.display()))?;
    let modified_at_nanos = metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    Ok(RasterAssetCacheKey {
        path: path.to_path_buf(),
        modified_at_nanos,
        len: metadata.len(),
    })
}

fn load_cached_raster_asset(path: &Path) -> Result<Arc<DynamicImage>> {
    let key = raster_asset_cache_key(path)?;
    if let Some(image) = raster_asset_cache().lock().unwrap().get(&key).cloned() {
        return Ok(image);
    }

    let image = Arc::new(
        ImageReader::open(path)
            .with_context(|| format!("Failed to open image {}", path.display()))?
            .decode()
            .with_context(|| format!("Failed to decode image {}", path.display()))?,
    );

    let mut cache = raster_asset_cache().lock().unwrap();
    // ponytail: Keep only the latest decoded source per path; if cache growth ever matters,
    // replace this with a small LRU keyed by (path, modified_at_nanos, len).
    cache.retain(|existing_key, _| existing_key.path != key.path);
    cache.insert(key, image.clone());
    Ok(image)
}

pub struct RenderedCrosshair {
    pub width: u32,
    pub height: u32,
    pub center_x: i32,
    pub center_y: i32,
    pub rgba: Vec<u8>,
}

#[derive(Clone)]
pub struct RenderedSvgImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub fn render_crosshair(
    style: &CrosshairStyle,
    custom_asset: Option<&Path>,
) -> Result<RenderedCrosshair> {
    if let Some(asset) = custom_asset {
        return render_custom_asset(style, asset);
    }
    render_builtin(style)
}

fn render_builtin(style: &CrosshairStyle) -> Result<RenderedCrosshair> {
    let outline = if style.outline_enabled {
        style.outline_thickness.max(0.0)
    } else {
        0.0
    };
    let horizontal_length = style.horizontal_length.max(0.0);
    let vertical_length = style.vertical_length.max(0.0);
    let ring_extent = if style.ring_enabled {
        style.ring_radius.max(0.0) + (style.ring_thickness.max(0.0) / 2.0) + outline
    } else {
        0.0
    };
    let extent = style.gap.max(0.0)
        + horizontal_length.max(vertical_length)
        + style.thickness.max(1.0)
        + outline.max(ring_extent)
        + style.center_dot_size.max(0.0);
    let canvas_size = ((extent * 2.0) + 24.0).ceil().max(64.0) as u32;
    let mut pixmap = Pixmap::new(canvas_size, canvas_size).context("Failed to create a pixmap")?;
    let cx = (canvas_size / 2) as f32;
    let cy = (canvas_size / 2) as f32;

    let fill_color = style.color.with_alpha(style.opacity);
    let outline_color = style.outline_color.with_alpha(style.opacity);
    let thickness = style.thickness.max(1.0);
    let gap = style.gap.max(0.0);

    let arms = [
        (
            cx - gap - horizontal_length,
            cy - thickness / 2.0,
            horizontal_length,
            thickness,
        ),
        (cx + gap, cy - thickness / 2.0, horizontal_length, thickness),
        (
            cx - thickness / 2.0,
            cy - gap - vertical_length,
            thickness,
            vertical_length,
        ),
        (cx - thickness / 2.0, cy + gap, thickness, vertical_length),
    ];

    if style.outline_enabled && outline > 0.0 {
        for (x, y, w, h) in arms {
            fill_rect(
                &mut pixmap,
                x - outline,
                y - outline,
                w + outline * 2.0,
                h + outline * 2.0,
                outline_color,
                true,
            )?;
        }
    }

    for (x, y, w, h) in arms {
        fill_rect(&mut pixmap, x, y, w, h, fill_color, true)?;
    }

    if style.ring_enabled {
        let ring_radius = style.ring_radius.max(0.0);
        let ring_thickness = style.ring_thickness.max(0.5);
        if ring_radius > 0.0 {
            if style.outline_enabled && outline > 0.0 {
                stroke_circle(
                    &mut pixmap,
                    cx,
                    cy,
                    ring_radius,
                    ring_thickness + outline * 2.0,
                    outline_color,
                )?;
            }
            stroke_circle(
                &mut pixmap,
                cx,
                cy,
                ring_radius,
                ring_thickness,
                style.ring_color.with_alpha(style.opacity),
            )?;
        }
    }

    if style.center_dot {
        let dot = style.center_dot_size.max(1.0);
        if style.outline_enabled && outline > 0.0 {
            fill_rect(
                &mut pixmap,
                cx - dot / 2.0 - outline,
                cy - dot / 2.0 - outline,
                dot + outline * 2.0,
                dot + outline * 2.0,
                outline_color,
                true,
            )?;
        }
        fill_rect(
            &mut pixmap,
            cx - dot / 2.0,
            cy - dot / 2.0,
            dot,
            dot,
            fill_color,
            true,
        )?;
    }

    Ok(RenderedCrosshair {
        width: canvas_size,
        height: canvas_size,
        center_x: (canvas_size / 2) as i32,
        center_y: (canvas_size / 2) as i32,
        rgba: pixmap.data().to_vec(),
    })
}

fn render_custom_asset(style: &CrosshairStyle, path: &Path) -> Result<RenderedCrosshair> {
    let is_svg = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"));

    let target_size = style.custom_scale.clamp(16.0, 4096.0) as u32;

    let pixmap = if is_svg {
        render_svg(path, target_size)?
    } else {
        render_raster(path, target_size)?
    };
    let pixmap = center_pixmap_on_square_canvas(&pixmap, target_size)?;

    let mut rgba = pixmap.data().to_vec();
    apply_global_alpha(&mut rgba, style.opacity);

    Ok(RenderedCrosshair {
        width: pixmap.width(),
        height: pixmap.height(),
        center_x: (pixmap.width() / 2) as i32,
        center_y: (pixmap.height() / 2) as i32,
        rgba,
    })
}

fn center_pixmap_on_square_canvas(source: &Pixmap, canvas_size: u32) -> Result<Pixmap> {
    let canvas_size = canvas_size.max(source.width()).max(source.height()).max(1);
    if source.width() == canvas_size && source.height() == canvas_size {
        return Ok(source.clone());
    }

    let mut canvas =
        Pixmap::new(canvas_size, canvas_size).context("Failed to create centered asset canvas")?;
    let offset_x = ((canvas_size - source.width()) / 2) as usize;
    let offset_y = ((canvas_size - source.height()) / 2) as usize;
    let src_stride = source.width() as usize * 4;
    let dst_stride = canvas.width() as usize * 4;
    let src = source.data();
    let dst = canvas.data_mut();

    for row in 0..source.height() as usize {
        let src_start = row * src_stride;
        let src_end = src_start + src_stride;
        let dst_start = (row + offset_y) * dst_stride + offset_x * 4;
        let dst_end = dst_start + src_stride;
        dst[dst_start..dst_end].copy_from_slice(&src[src_start..src_end]);
    }

    Ok(canvas)
}

fn render_svg(path: &Path, target_size: u32) -> Result<Pixmap> {
    let options = resvg::usvg::Options::default();
    let bytes = fs::read(path).with_context(|| format!("Failed to read SVG {}", path.display()))?;
    let tree = resvg::usvg::Tree::from_data(&bytes, &options)
        .with_context(|| format!("Invalid SVG {}", path.display()))?;
    let size = tree.size();
    let scale = (target_size as f32 / size.width()).min(target_size as f32 / size.height());
    let width = (size.width() * scale).round().max(1.0) as u32;
    let height = (size.height() * scale).round().max(1.0) as u32;
    let mut pixmap = Pixmap::new(width, height).context("Failed to create an SVG pixmap")?;
    let transform = Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(pixmap)
}

fn render_raster(path: &Path, target_size: u32) -> Result<Pixmap> {
    let image = load_cached_raster_asset(path)?;
    let resized = fit_image(image.as_ref(), target_size);
    let mut rgba = resized.to_rgba8();
    premultiply_rgba(rgba.as_mut());
    let (width, height) = resized.dimensions();
    let mut pixmap = Pixmap::new(width, height).context("Failed to create a raster pixmap")?;
    pixmap.data_mut().copy_from_slice(rgba.as_raw());
    Ok(pixmap)
}

fn fit_image(image: &DynamicImage, target_size: u32) -> DynamicImage {
    let (width, height) = image.dimensions();
    let scale = (target_size as f32 / width.max(1) as f32)
        .min(target_size as f32 / height.max(1) as f32)
        .max(0.01);
    let resized_width = (width as f32 * scale).round().max(1.0) as u32;
    let resized_height = (height as f32 * scale).round().max(1.0) as u32;
    image.resize_exact(resized_width, resized_height, FilterType::CatmullRom)
}

fn fill_rect(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: RgbaColor,
    anti_alias: bool,
) -> Result<()> {
    let rect = Rect::from_xywh(x, y, width, height).context("Invalid rectangle dimensions")?;
    let mut paint = Paint::default();
    paint.set_color(to_skia_color(color));
    paint.anti_alias = anti_alias;
    pixmap.fill_rect(rect, &paint, Transform::identity(), None);
    Ok(())
}

fn stroke_circle(
    pixmap: &mut Pixmap,
    center_x: f32,
    center_y: f32,
    radius: f32,
    stroke_width: f32,
    color: RgbaColor,
) -> Result<()> {
    if radius <= 0.0 || stroke_width <= 0.0 {
        return Ok(());
    }

    let path = PathBuilder::from_circle(center_x, center_y, radius)
        .context("Invalid circle dimensions")?;
    let mut paint = Paint::default();
    paint.set_color(to_skia_color(color));
    paint.anti_alias = true;
    let stroke = Stroke {
        width: stroke_width,
        ..Default::default()
    };
    pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    Ok(())
}

fn to_skia_color(color: RgbaColor) -> Color {
    Color::from_rgba8(color.r, color.g, color.b, color.a)
}

fn apply_global_alpha(rgba: &mut [u8], alpha: f32) {
    let factor = alpha.clamp(0.0, 1.0);
    if factor >= 1.0 {
        return;
    }
    if factor <= 0.0 {
        rgba.fill(0);
        return;
    }
    for pixel in rgba.chunks_exact_mut(4) {
        pixel[0] = (pixel[0] as f32 * factor).round() as u8;
        pixel[1] = (pixel[1] as f32 * factor).round() as u8;
        pixel[2] = (pixel[2] as f32 * factor).round() as u8;
        pixel[3] = (pixel[3] as f32 * factor).round() as u8;
    }
}

fn premultiply_rgba(rgba: &mut [u8]) {
    for pixel in rgba.chunks_exact_mut(4) {
        let alpha = pixel[3] as u32;
        if alpha == 255 {
            continue;
        }
        if alpha == 0 {
            pixel[0] = 0;
            pixel[1] = 0;
            pixel[2] = 0;
            continue;
        }
        pixel[0] = ((pixel[0] as u32 * alpha + 127) / 255) as u8;
        pixel[1] = ((pixel[1] as u32 * alpha + 127) / 255) as u8;
        pixel[2] = ((pixel[2] as u32 * alpha + 127) / 255) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_builtin_supports_ring_only_crosshair() {
        let style = CrosshairStyle {
            horizontal_length: 0.0,
            vertical_length: 0.0,
            center_dot: false,
            ring_enabled: true,
            ring_radius: 14.0,
            ring_thickness: 3.0,
            ..CrosshairStyle::default()
        };

        let rendered = render_crosshair(&style, None).expect("render ring crosshair");
        assert!(rendered.rgba.chunks_exact(4).any(|px| px[3] > 0));
    }

    #[test]
    fn apply_global_alpha_scales_rgb_and_alpha() {
        let mut rgba = vec![200, 100, 50, 128];
        apply_global_alpha(&mut rgba, 0.25);
        assert_eq!(rgba, vec![50, 25, 13, 32]);

        // Boundary: factor >= 1.0 (fast return, untouched)
        let mut unchanged = vec![200, 100, 50, 128];
        apply_global_alpha(&mut unchanged, 1.0);
        assert_eq!(unchanged, vec![200, 100, 50, 128]);

        // Boundary: factor <= 0.0 (fast zero fill)
        let mut zeroed = vec![200, 100, 50, 128];
        apply_global_alpha(&mut zeroed, 0.0);
        assert_eq!(zeroed, vec![0, 0, 0, 0]);
    }

    #[test]
    fn premultiply_rgba_scales_rgb_by_alpha() {
        let mut pixels = vec![
            255, 128, 64, 255, // alpha 255 -> untouched
            255, 128, 64, 0,   // alpha 0 -> all zeros
            200, 100, 50, 128, // alpha 128 -> scaled
        ];
        premultiply_rgba(&mut pixels);
        assert_eq!(pixels[0..4], [255, 128, 64, 255]);
        assert_eq!(pixels[4..8], [0, 0, 0, 0]);
        // 200 * 128 + 127 / 255 = 100; 100 * 128 + 127 / 255 = 50; 50 * 128 + 127 / 255 = 25
        assert_eq!(pixels[8..12], [100, 50, 25, 128]);
    }

    #[test]
    fn inline_svg_text_renders_visible_pixels_with_system_fonts() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="220" height="68" viewBox="0 0 220 68"><text x="110" y="34" text-anchor="middle" font-family="Segoe UI, Arial, sans-serif" font-size="16" fill="#FFFFFF">Hell Ember</text></svg>"##;
        let rendered = render_svg_image(svg, 220, 68, 1.0, 0.0).expect("render inline svg");
        assert!(
            rendered.rgba.chunks_exact(4).any(|px| px[3] > 0),
            "expected SVG <text> to render non-transparent pixels"
        );
    }
}

pub fn render_svg_image(
    path_or_code: &str,
    target_width: u32,
    target_height: u32,
    opacity: f32,
    rotation: f32,
) -> Result<RenderedSvgImage> {
    let trimmed = path_or_code.trim();
    let is_code = trimmed.starts_with('<') || trimmed.contains("<svg");

    let pixmap = if is_code {
        render_svg_code_to_pixmap(trimmed, target_width, target_height)?
    } else {
        let path = Path::new(path_or_code);
        let is_svg = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("svg"));

        if is_svg {
            render_svg_to_pixmap(path, target_width, target_height)?
        } else {
            render_raster_to_pixmap(path, target_width, target_height)?
        }
    };

    let pixmap = if rotation.abs() >= f32::EPSILON {
        rotate_pixmap(&pixmap, rotation)?
    } else {
        pixmap
    };

    let mut rgba = pixmap.data().to_vec();
    if (opacity - 1.0).abs() > f32::EPSILON {
        apply_global_alpha(&mut rgba, opacity);
    }

    Ok(RenderedSvgImage {
        width: pixmap.width(),
        height: pixmap.height(),
        rgba,
    })
}

fn svg_fontdb() -> &'static Arc<resvg::usvg::fontdb::Database> {
    static FONT_DB: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();
    FONT_DB.get_or_init(|| {
        let mut db = resvg::usvg::fontdb::Database::new();
        db.load_system_fonts();
        db.set_sans_serif_family("Segoe UI");
        Arc::new(db)
    })
}

fn svg_usvg_options() -> resvg::usvg::Options<'static> {
    let mut options = resvg::usvg::Options::default();
    options.font_family = "Segoe UI".to_owned();
    options.fontdb = Arc::clone(svg_fontdb());
    options
}

fn render_svg_code_to_pixmap(code: &str, target_width: u32, target_height: u32) -> Result<Pixmap> {
    let options = svg_usvg_options();
    let tree = resvg::usvg::Tree::from_data(code.as_bytes(), &options)
        .context("Invalid SVG inline code")?;
    render_svg_tree_to_pixmap(&tree, target_width, target_height)
}

fn render_svg_to_pixmap(path: &Path, target_width: u32, target_height: u32) -> Result<Pixmap> {
    let options = svg_usvg_options();
    let bytes = fs::read(path).with_context(|| format!("Failed to read SVG {}", path.display()))?;
    let tree = resvg::usvg::Tree::from_data(&bytes, &options)
        .with_context(|| format!("Invalid SVG {}", path.display()))?;
    render_svg_tree_to_pixmap(&tree, target_width, target_height)
}

fn render_svg_tree_to_pixmap(
    tree: &resvg::usvg::Tree,
    target_width: u32,
    target_height: u32,
) -> Result<Pixmap> {
    let size = tree.size();
    let (out_w, out_h) = resolve_dimensions(
        size.width().round() as u32,
        size.height().round() as u32,
        target_width,
        target_height,
    );
    let scale_x = out_w as f32 / size.width();
    let scale_y = out_h as f32 / size.height();
    let mut pixmap =
        Pixmap::new(out_w.max(1), out_h.max(1)).context("Failed to create SVG pixmap")?;
    let transform = Transform::from_scale(scale_x, scale_y);
    resvg::render(tree, transform, &mut pixmap.as_mut());
    Ok(pixmap)
}

fn resolve_dimensions(
    intrinsic_w: u32,
    intrinsic_h: u32,
    target_w: u32,
    target_h: u32,
) -> (u32, u32) {
    const MAX: u32 = 2048;
    match (target_w, target_h) {
        (0, 0) => (intrinsic_w.min(MAX), intrinsic_h.min(MAX)),
        (w, 0) => {
            let h = if intrinsic_w > 0 {
                ((w as f32 / intrinsic_w as f32) * intrinsic_h as f32)
                    .round()
                    .max(1.0) as u32
            } else {
                w
            };
            (w, h)
        }
        (0, h) => {
            let w = if intrinsic_h > 0 {
                ((h as f32 / intrinsic_h as f32) * intrinsic_w as f32)
                    .round()
                    .max(1.0) as u32
            } else {
                h
            };
            (w, h)
        }
        (w, h) => (w, h),
    }
}

fn render_raster_to_pixmap(path: &Path, target_width: u32, target_height: u32) -> Result<Pixmap> {
    let image = load_cached_raster_asset(path)?;
    let (iw, ih) = image.dimensions();
    let (out_w, out_h) = resolve_dimensions(iw, ih, target_width, target_height);
    let resized = image.resize_exact(out_w.max(1), out_h.max(1), FilterType::CatmullRom);
    let mut rgba = resized.to_rgba8();
    premultiply_rgba(rgba.as_mut());
    let (w, h) = resized.dimensions();
    let mut pixmap = Pixmap::new(w, h).context("Failed to create raster pixmap")?;
    pixmap.data_mut().copy_from_slice(rgba.as_raw());
    Ok(pixmap)
}

fn rotate_pixmap(src: &Pixmap, rotation: f32) -> Result<Pixmap> {
    use tiny_skia::{FilterQuality, Paint, Pattern, SpreadMode};

    let w = src.width();
    let h = src.height();

    let rad = rotation.to_radians();
    let cos_a = rad.cos().abs();
    let sin_a = rad.sin().abs();
    let out_w = (w as f32 * cos_a + h as f32 * sin_a).round().max(1.0) as u32;
    let out_h = (w as f32 * sin_a + h as f32 * cos_a).round().max(1.0) as u32;

    let mut dest = Pixmap::new(out_w, out_h).context("Failed to create rotated pixmap")?;

    let transform = Transform::from_translate(-(w as f32) / 2.0, -(h as f32) / 2.0)
        .post_rotate(rotation)
        .post_translate(out_w as f32 / 2.0, out_h as f32 / 2.0);

    let paint = Paint {
        shader: Pattern::new(
            src.as_ref(),
            SpreadMode::Pad,
            FilterQuality::Bilinear,
            1.0,
            transform,
        ),
        ..Default::default()
    };

    let rect = Rect::from_xywh(0.0, 0.0, out_w as f32, out_h as f32).context("Invalid rect")?;
    dest.fill_rect(rect, &paint, Transform::identity(), None);

    Ok(dest)
}
