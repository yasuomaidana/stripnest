//! Lossless gang sheets. Enable the `print` feature. All inputs share one
//! pixel pitch and color space. This module returns file contents in memory.

use crate::{Clearance, PackOptions, Packing, Point, PolygonItem, pack_polygons};
use fair_split::round_half_even;
use std::{error::Error, fmt::Write};

/// Straight-alpha RGBA8 artwork, in row-major order from the top left.
/// Every pixel with nonzero alpha is protected, including antialiasing.
pub struct Artwork<'a, K> {
    /// Caller identifier.
    pub key: K,
    /// Source width in pixels. Height is inferred from the slice.
    pub width: u32,
    /// Original unpremultiplied pixels at print resolution.
    pub pixels: &'a [[u8; 4]],
    /// Additional space on all sides of the silhouette, in pixels.
    pub margin: u32,
    /// Permit lossless counterclockwise quarter turns.
    pub may_turn: bool,
}

/// Physical sheet and optional outputs.
pub struct Sheet {
    /// Full film width in pixels.
    pub width: u32,
    /// Common resolution, e.g. 11811 for approximately 300 dpi.
    pub pixels_per_meter: u32,
    /// Additional gaps between protected silhouettes and to the sheet edges.
    pub clearance: Clearance,
    /// Side of four black registration squares in pixels. Zero disables them.
    /// Each end reserves three times this distance including white space.
    pub register: u32,
    /// Also emit the protected outlines as a separate vector file.
    pub cut_mask: bool,
}

/// Matching file contents and utilization on the full sheet.
pub struct PrintFiles<K> {
    /// Lossless RGBA PNG. No cutting lines are drawn here.
    pub print_png: Vec<u8>,
    /// Closed paths in the same physical coordinate system, if requested.
    pub cut_svg: Option<String>,
    /// Protected footprint placement and density, including margins.
    pub packing: Packing<K>,
    /// Fraction of the full sheet occupied by nontransparent artwork pixels
    /// in parts per million. Excludes registration, gaps and knife margins.
    pub ink_density_ppm: u32,
}

type Failure = Box<dyn Error + Send + Sync>;

/// Pack irregular artwork and export it at exactly one output pixel per
/// input pixel. Transparent padding can overlap. No interpolation, color
/// conversion, thresholding of faint ink or resizing is performed.
///
/// For packing and cutting only, enclose each image in a stepped outline
/// of up to 16 horizontal bands, bridging disconnected islands and filling
/// holes. Expand by the image margin using a square. This can reserve extra
/// film. Use [pack_polygons] directly for custom vector outlines.
///
/// # Errors
///
/// Rejects empty jobs, malformed or fully transparent images, invalid sheet
/// geometry, packing errors and canvas allocation or PNG encoding failures.
pub fn render<K: Clone>(
    sheet: &Sheet,
    images: &[Artwork<'_, K>],
    options: PackOptions,
) -> Result<PrintFiles<K>, Failure> {
    render_inner(sheet, images, |w, items, c| {
        Ok(pack_polygons(w, items, c, options)?)
    })
}

/// Render with a custom layout engine or saved placements. The callback receives
/// the exact protected footprints, film width and clearances including marks.
/// Its result must be in input order. The renderer checks every pose again and
/// recomputes keys, length and density before writing either output. Store these
/// placements for replay. The returned layout has zero internal rounds.
///
/// # Errors
///
/// In addition to [render] errors, rejects infeasible or missing placements.
pub fn render_with<K: Clone>(
    sheet: &Sheet,
    images: &[Artwork<'_, K>],
    layout: impl FnOnce(i64, &[PolygonItem<'_, K>], Clearance) -> Result<Packing<K>, crate::PackError>,
) -> Result<PrintFiles<K>, Failure> {
    render_inner(sheet, images, |w, items, c| {
        let candidate = layout(w, items, c)?;
        let poses: Vec<_> = candidate
            .placements
            .iter()
            .map(|p| ((p.x, p.y), p.turned))
            .collect();
        crate::validate_polygon_layout(w, items, c, &poses)?
            .ok_or_else(|| "invalid external placement".into())
    })
}

fn render_inner<K: Clone>(
    sheet: &Sheet,
    images: &[Artwork<'_, K>],
    layout: impl FnOnce(i64, &[PolygonItem<'_, K>], Clearance) -> Result<Packing<K>, Failure>,
) -> Result<PrintFiles<K>, Failure> {
    let w = i64::from(sheet.width);
    let mark = i64::from(sheet.register);
    if images.is_empty()
        || sheet.pixels_per_meter == 0
        || w == 0
        || w < 5 * mark
        || sheet.clearance.end < 0
    {
        return Err("invalid sheet dimensions, registration, resolution or empty job".into());
    }
    let mut clearance = sheet.clearance;
    clearance.end = clearance
        .end
        .checked_add(3 * mark)
        .ok_or(crate::PackError::Overflow)?;
    let mut ink = 0i128;
    let mut rings = Vec::new();
    for (i, image) in images.iter().enumerate() {
        let (ring, count) =
            outline(image).ok_or_else(|| format!("invalid or transparent artwork at index {i}"))?;
        rings.push(ring);
        ink += count;
    }
    let items: Vec<_> = images
        .iter()
        .zip(&rings)
        .map(|(img, ring)| PolygonItem::new(img.key.clone(), ring).with_may_turn(img.may_turn))
        .collect();
    let packing = layout(w, &items, clearance)?;
    let h = packing.strip_length;
    let height = u32::try_from(h)?;
    let area = i128::from(w) * i128::from(h);
    let ink_density_ppm = u32::try_from(round_half_even(ink * 1_000_000, area)?)?;
    let len = usize::try_from(area)?;
    let mut canvas = Vec::new();
    canvas.try_reserve_exact(len)?;
    canvas.resize(len, [0u8; 4]);
    let mut svg = sheet
        .cut_mask
        .then(|| svg_header(w, h, sheet.pixels_per_meter));
    // Both outputs share the same transform. A rotated pixel occupies the
    // cell immediately left of the rotated lower-left corner.
    let mut put = |x: i64, y: i64, color| canvas[((h - 1 - y) * w + x) as usize] = color;
    for (i, image) in images.iter().enumerate() {
        let p = &packing.placements[i];
        let (ox, oy) = items[i].place_path(i, p, &[(0, 0)])?[0];
        for (row, line) in image.pixels.rchunks_exact(image.width as usize).enumerate() {
            for (col, &rgba) in line.iter().enumerate() {
                if rgba[3] == 0 {
                    continue;
                }
                let (x, y) = (col as i64, row as i64);
                if p.turned {
                    put(ox - y - 1, oy + x, rgba)
                } else {
                    put(ox + x, oy + y, rgba)
                }
            }
        }
        if let Some(s) = &mut svg {
            s.push_str("<path d=\"M");
            for (x, y) in items[i].place_path(i, p, &rings[i])? {
                write!(s, "{x},{} ", h - y)?;
            }
            s.push_str("Z\"/>");
        }
    }
    for x in mark..2 * mark {
        for y in mark..2 * mark {
            for a in [x, w - 1 - x] {
                for b in [y, h - 1 - y] {
                    put(a, b, [0, 0, 0, 255])
                }
            }
        }
    }
    if let Some(s) = &mut svg {
        s.push_str("</svg>")
    }
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, sheet.width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_pixel_dims(Some(png::PixelDimensions {
        xppu: sheet.pixels_per_meter,
        yppu: sheet.pixels_per_meter,
        unit: png::Unit::Meter,
    }));
    let mut writer = encoder.write_header()?;
    writer.write_image_data(canvas.as_flattened())?;
    writer.finish()?;
    Ok(PrintFiles {
        print_png: bytes,
        cut_svg: svg,
        packing,
        ink_density_ppm,
    })
}

// Build the horizontal envelope of expanded bands. Overlapping bands
// contribute both extremes. Bridge gaps so the knife sees one simple ring.
fn outline<K>(image: &Artwork<'_, K>) -> Option<(Vec<Point>, i128)> {
    let width = image.width as usize;
    if width == 0 || !image.pixels.len().is_multiple_of(width) {
        return None;
    }
    let height = image.pixels.len() / width;
    let margin = i64::from(image.margin);
    let mut count = 0;
    let mut bands = Vec::new();
    let mut events = Vec::new();
    let rows = height.div_ceil(16).max(1);
    for (i, band) in image.pixels.rchunks(rows * width).enumerate() {
        let (mut left, mut right, mut bottom, mut top) = (i64::MAX, 0, i64::MAX, 0);
        for (j, line) in band.rchunks_exact(width).enumerate() {
            let y = (i * rows + j) as i64;
            for (x, px) in line.iter().enumerate() {
                if px[3] != 0 {
                    count += 1;
                    left = left.min(x as i64 - margin);
                    right = right.max(x as i64 + 1 + margin);
                    bottom = bottom.min(y - margin);
                    top = top.max(y + 1 + margin);
                }
            }
        }
        if left < right {
            bands.push((left, right, bottom, top));
            events.extend([bottom, top])
        }
    }
    events.sort_unstable();
    events.dedup();
    let mut west = Vec::new();
    let mut east = Vec::new();
    let mut prev = None;
    for &y in events.iter().take(events.len().saturating_sub(1)) {
        let (mut l, mut r) = (i64::MAX, i64::MIN);
        for &(a, b, lo, hi) in &bands {
            if lo <= y && y < hi {
                l = l.min(a);
                r = r.max(b)
            }
        }
        if let Some((a, b)) = prev {
            if l >= r {
                continue;
            }
            if l >= b || r <= a {
                l = l.min(a);
                r = r.max(b)
            }
            if a != l {
                west.extend([(a, y), (l, y)])
            }
            if b != r {
                east.extend([(b, y), (r, y)])
            }
        } else {
            west.push((l, y));
            east.push((r, y));
        }
        prev = Some((l, r));
    }
    let (a, b) = prev?;
    let top = *events.last()?;
    east.push((b, top));
    west.push((a, top));
    east.extend(west.into_iter().rev());
    Some((east, count))
}

fn svg_header(width: i64, height: i64, pixels_per_meter: u32) -> String {
    let mm = |px: i64| {
        let n = i128::from(px) * 1_000_000_000 / i128::from(pixels_per_meter);
        format!("{}.{:06}mm", n / 1_000_000, n % 1_000_000)
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {width} {height}" fill="none" stroke="black">"#,
        mm(width),
        mm(height)
    )
}
