//! Picture clean-up for handwriting, before anything is sent to the model: straightening a page that
//! was photographed at a slant, taking out the ruled lines of a notebook, cropping away desk and
//! margins, finding which way up the page is, and cutting a tall page *between* the lines of text,
//! never through them.
//!
//! Every function works on the "enhanced" picture of [`crate::handwriting::enhance`] (paper white,
//! ink dark) unless it says otherwise.

use image::{DynamicImage, GrayImage, Rgb, RgbImage, imageops::FilterType};

/// Below this grey value a pixel counts as ink.
const INK: u8 = 150;

/// Ink pixels in each row.
pub fn row_ink(g: &GrayImage) -> Vec<u32> {
    let w = g.width().max(1) as usize;
    g.as_raw()
        .chunks(w)
        .map(|r| r.iter().filter(|&&v| v < INK).count() as u32)
        .collect()
}

/// Ink pixels in each column.
pub fn col_ink(g: &GrayImage) -> Vec<u32> {
    let mut c = vec![0u32; g.width() as usize];
    let w = g.width().max(1) as usize;
    for r in g.as_raw().chunks(w) {
        for (x, &v) in r.iter().enumerate() {
            if v < INK {
                c[x] += 1;
            }
        }
    }
    c
}

fn spread(v: &[u32]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let n = v.len() as f64;
    let mean = v.iter().map(|&x| f64::from(x)).sum::<f64>() / n;
    if mean <= 0.0 {
        return 0.0;
    }
    let var = v
        .iter()
        .map(|&x| (f64::from(x) - mean).powi(2))
        .sum::<f64>()
        / n;
    var / (mean * mean)
}

/// Do the text lines run up and down rather than across (a page photographed sideways)? Lines of
/// writing make the ink come in bands; the bands are along the rows for an upright page and along the
/// columns for a sideways one.
pub fn looks_sideways(g: &GrayImage) -> bool {
    spread(&col_ink(g)) > spread(&row_ink(g)) * 1.5
}

/// The slope, in degrees (positive = the lines fall towards the right), of the lines of writing: the
/// angle at which the ink piles up in the thinnest rows. 0.0 when the page is straight enough or
/// there is too little ink to tell. Searches ±10°.
pub fn skew_angle(g: &GrayImage) -> f32 {
    let (w, h) = g.dimensions();
    if w < 40 || h < 40 {
        return 0.0;
    }
    let s = (600.0 / w as f32).min(1.0);
    let small;
    let g = if s < 1.0 {
        small = image::imageops::resize(
            g,
            ((w as f32 * s).round() as u32).max(1),
            ((h as f32 * s).round() as u32).max(1),
            FilterType::Triangle,
        );
        &small
    } else {
        g
    };
    let (sw, sh) = g.dimensions();
    let mut pts: Vec<(f32, f32)> = vec![];
    for (x, y, p) in g.enumerate_pixels() {
        if p.0[0] < INK {
            pts.push((x as f32, y as f32));
        }
    }
    if pts.len() < 200 {
        return 0.0;
    }
    if pts.len() > 150_000 {
        let k = pts.len() / 150_000 + 1;
        pts = pts.into_iter().step_by(k).collect();
    }
    let score = |deg: f32| -> f64 {
        let (sn, cs) = deg.to_radians().sin_cos();
        let off = sw as f32 * sn.abs();
        let nb = (sh as f32 * cs.abs() + off).ceil() as usize + 3;
        let mut b = vec![0u32; nb];
        for &(x, y) in &pts {
            let r = y * cs - x * sn + off;
            let i = r.max(0.0) as usize;
            if i < nb {
                b[i] += 1;
            }
        }
        b.iter().map(|&c| f64::from(c) * f64::from(c)).sum()
    };
    let mut best = (0.0f32, score(0.0));
    let flat = best.1;
    for i in -20..=20 {
        let d = i as f32 * 0.5;
        let sc = score(d);
        if sc > best.1 {
            best = (d, sc);
        }
    }
    let centre = best.0;
    for i in -5..=5 {
        let d = centre + i as f32 * 0.1;
        let sc = score(d);
        if sc > best.1 {
            best = (d, sc);
        }
    }
    // only turn the page when it clearly gains something
    if best.0.abs() < 0.4 || best.1 < flat * 1.02 {
        0.0
    } else {
        best.0
    }
}

/// Turn a picture by `deg` degrees so that lines that sloped by `deg` become horizontal (the opposite
/// of [`skew_angle`]); the corners are filled with white and the size stays.
pub fn rotate_by(img: &DynamicImage, deg: f32) -> DynamicImage {
    if deg.abs() < 0.05 {
        return img.clone();
    }
    let src = img.to_rgb8();
    let (w, h) = src.dimensions();
    let (s, c) = deg.to_radians().sin_cos();
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    let mut out = RgbImage::from_pixel(w, h, Rgb([255, 255, 255]));
    for y in 0..h {
        let v = y as f32 + 0.5 - cy;
        for x in 0..w {
            let u = x as f32 + 0.5 - cx;
            let sx = u * c - v * s + cx - 0.5;
            let sy = u * s + v * c + cy - 0.5;
            if sx < 0.0 || sy < 0.0 || sx > (w - 1) as f32 || sy > (h - 1) as f32 {
                continue;
            }
            let (x0, y0) = (sx as u32, sy as u32);
            let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
            let (fx, fy) = (sx - x0 as f32, sy - y0 as f32);
            let (a, b, cc, d) = (
                src.get_pixel(x0, y0).0,
                src.get_pixel(x1, y0).0,
                src.get_pixel(x0, y1).0,
                src.get_pixel(x1, y1).0,
            );
            let mut px = [0u8; 3];
            for k in 0..3 {
                let top = f32::from(a[k]) * (1.0 - fx) + f32::from(b[k]) * fx;
                let bot = f32::from(cc[k]) * (1.0 - fx) + f32::from(d[k]) * fx;
                px[k] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
            }
            out.put_pixel(x, y, Rgb(px));
        }
    }
    DynamicImage::ImageRgb8(out)
}

/// Whiten the ruled lines of lined paper: thin horizontal lines that run across most of the width.
/// Strokes of writing that cross or touch a line are kept (a pixel is cleared only if the paper above
/// and below it is clean). Returns how many rows were treated.
pub fn remove_rules(g: &mut GrayImage) -> usize {
    let (w, h) = g.dimensions();
    if h < 40 || w < 100 {
        return 0;
    }
    let wf = w as f32;
    let (mut dim, mut dark) = (vec![0f32; h as usize], vec![0f32; h as usize]);
    for (y, r) in g.as_raw().chunks(w as usize).enumerate() {
        dim[y] = r.iter().filter(|&&v| v < 235).count() as f32 / wf;
        dark[y] = r.iter().filter(|&&v| v < 110).count() as f32 / wf;
    }
    let at = |v: &[f32], y: i64| v[y.clamp(0, h as i64 - 1) as usize];
    let mut rows = vec![];
    for y in 0..h as i64 {
        let near = (at(&dim, y - 5) + at(&dim, y + 5)) / 2.0;
        if at(&dim, y) >= 0.5 && at(&dark, y) < 0.35 && at(&dim, y) > near + 0.25 {
            rows.push(y as u32);
        }
    }
    for &y in &rows {
        for x in 0..w {
            if g.get_pixel(x, y).0[0] >= 235 {
                continue;
            }
            let up = g.get_pixel(x, y.saturating_sub(4)).0[0];
            let dn = g.get_pixel(x, (y + 4).min(h - 1)).0[0];
            if up >= 225 && dn >= 225 {
                g.put_pixel(x, y, image::Luma([255]));
            }
        }
    }
    rows.len()
}

/// The box `(x, y, width, height)` that holds the writing with a margin round it, or `None` when it
/// would not cut away anything worth cutting (less than 8% of the page). A few specks of dust at the
/// edge do not widen the box: the outermost 0.2% of the ink on each side is ignored.
pub fn ink_box(g: &GrayImage) -> Option<(u32, u32, u32, u32)> {
    let (w, h) = g.dimensions();
    if w < 64 || h < 64 {
        return None;
    }
    let (mut rows, mut cols) = (vec![0u32; h as usize], vec![0u32; w as usize]);
    for (y, r) in g.as_raw().chunks(w as usize).enumerate() {
        for (x, &v) in r.iter().enumerate() {
            if v < 200 {
                rows[y] += 1;
                cols[x] += 1;
            }
        }
    }
    let total: u64 = rows.iter().map(|&c| u64::from(c)).sum();
    if total < 50 {
        return None;
    }
    let edge = |v: &[u32]| -> (usize, usize) {
        let cut = ((total as f64) * 0.002) as u64;
        let (mut acc, mut lo) = (0u64, 0usize);
        for (i, &c) in v.iter().enumerate() {
            acc += u64::from(c);
            if acc > cut {
                lo = i;
                break;
            }
        }
        let (mut acc, mut hi) = (0u64, v.len() - 1);
        for (i, &c) in v.iter().enumerate().rev() {
            acc += u64::from(c);
            if acc > cut {
                hi = i;
                break;
            }
        }
        (lo, hi)
    };
    let (y0, y1) = edge(&rows);
    let (x0, x1) = edge(&cols);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let (px, py) = (
        ((w as f32 * 0.03) as u32).max(12),
        ((h as f32 * 0.03) as u32).max(12),
    );
    let x0 = (x0 as u32).saturating_sub(px);
    let y0 = (y0 as u32).saturating_sub(py);
    let x1 = (x1 as u32 + 1 + px).min(w);
    let y1 = (y1 as u32 + 1 + py).min(h);
    let (bw, bh) = (x1 - x0, y1 - y0);
    if f64::from(bw) * f64::from(bh) > 0.92 * f64::from(w) * f64::from(h) {
        return None;
    }
    Some((x0, y0, bw, bh))
}

/// A picture with high contrast: ink black, paper white, with a short soft ramp so strokes keep
/// their shape. A third way of looking at faint pencil or washed-out ink.
pub fn crisp(g: &GrayImage) -> GrayImage {
    // Otsu's threshold
    let mut hist = [0u64; 256];
    for p in g.pixels() {
        hist[p.0[0] as usize] += 1;
    }
    let total: u64 = hist.iter().sum();
    let sum_all: f64 = hist
        .iter()
        .enumerate()
        .map(|(i, &n)| i as f64 * n as f64)
        .sum();
    let (mut wb, mut sb, mut best, mut thr) = (0u64, 0f64, -1f64, 128i32);
    for (t, &n) in hist.iter().enumerate() {
        wb += n;
        if wb == 0 {
            continue;
        }
        let wf = total - wb;
        if wf == 0 {
            break;
        }
        sb += t as f64 * n as f64;
        let (mb, mf) = (sb / wb as f64, (sum_all - sb) / wf as f64);
        let between = wb as f64 * wf as f64 * (mb - mf).powi(2);
        if between > best {
            best = between;
            // halfway between the two classes, so a faint ink is on the ink side
            thr = ((mb + mf) / 2.0) as i32;
        }
    }
    let mut out = g.clone();
    for p in out.pixels_mut() {
        let v = i32::from(p.0[0]);
        p.0[0] = if v >= thr + 30 {
            255
        } else if v <= thr - 30 {
            0
        } else {
            ((v - (thr - 30)) * 255 / 60).clamp(0, 255) as u8
        };
    }
    out
}

/// Smooth a row profile with a window of ±3 rows.
fn smooth(p: &[u32]) -> Vec<f32> {
    (0..p.len())
        .map(|i| {
            let (a, b) = (i.saturating_sub(3), (i + 4).min(p.len()));
            p[a..b].iter().sum::<u32>() as f32 / (b - a) as f32
        })
        .collect()
}

/// The emptiest row near `pos` (within `win` rows): the middle of the gap between two lines of text.
fn gap_near(s: &[f32], pos: u32, win: u32) -> u32 {
    let lo = pos.saturating_sub(win) as usize;
    let hi = ((pos + win) as usize).min(s.len().saturating_sub(1));
    let mut best = (f32::MAX, u32::MAX, pos);
    for (y, &v) in s.iter().enumerate().take(hi + 1).skip(lo) {
        let d = (y as i64 - i64::from(pos)).unsigned_abs() as u32;
        // the emptiest row wins; among equally empty ones the nearest to where it was wanted
        if v + 0.01 < best.0 || ((v - best.0).abs() <= 0.01 && d < best.1) {
            best = (v, d, y as u32);
        }
    }
    best.2
}

/// Strips like [`crate::handwriting::strips`] but with every cut moved into the emptiest row nearby,
/// so that no line of text is cut in half. `rows` is the ink count of each row. Falls back to the
/// plain strips if the moved cuts would make something odd (a strip far larger than planned, no
/// overlap, a wrong order).
pub fn line_strips(width: u32, height: u32, rows: &[u32]) -> Vec<(u32, u32)> {
    let base = crate::handwriting::strips(width, height);
    if base.len() < 2 || rows.len() != height as usize {
        return base;
    }
    let s = smooth(rows);
    let planned = base[0].1;
    let win = (planned / 9).max(20);
    let mut out: Vec<(u32, u32)> = vec![];
    let last = base.len() - 1;
    for (i, &(t, hh)) in base.iter().enumerate() {
        let top = if i == 0 { 0 } else { gap_near(&s, t, win) };
        let end = if i == last {
            height
        } else {
            gap_near(&s, t + hh, win)
        };
        if end <= top + 60 {
            return base;
        }
        out.push((top, end - top));
    }
    let ok = out
        .windows(2)
        .all(|w| w[1].0 > w[0].0 && w[1].0 < w[0].0 + w[0].1)
        && out
            .iter()
            .all(|&(_, hh)| hh as f32 <= planned as f32 * 1.35)
        && out.last().is_some_and(|l| l.0 + l.1 == height);
    if ok { out } else { base }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Luma;

    /// A page of `lines` text lines, each a row of dark dashes, sloping by `slope` pixels per pixel.
    fn page(w: u32, h: u32, lines: u32, slope: f32) -> GrayImage {
        let mut g = GrayImage::from_pixel(w, h, Luma([255]));
        let gap = h / (lines + 1);
        for l in 1..=lines {
            let y0 = (l * gap) as f32;
            let mut x = 40u32;
            while x + 14 < w - 40 {
                for dx in 0..12 {
                    let y = y0 + (x + dx) as f32 * slope;
                    for t in 0..6 {
                        let yy = (y as i64 + t).clamp(0, i64::from(h) - 1) as u32;
                        g.put_pixel(x + dx, yy, Luma([20]));
                    }
                }
                x += 18;
            }
        }
        g
    }

    #[test]
    fn a_straight_page_is_left_alone_and_a_slanted_one_is_measured() {
        let straight = page(800, 900, 12, 0.0);
        assert_eq!(skew_angle(&straight), 0.0);
        // lines falling 0.05 per pixel to the right: about 2.9 degrees
        let slanted = page(800, 900, 8, 0.05);
        let a = skew_angle(&slanted);
        assert!((a - 2.86).abs() < 0.5, "measured {a}");
        let back = rotate_by(&DynamicImage::ImageLuma8(slanted), a);
        let again = skew_angle(&back.to_luma8());
        assert!(again.abs() < 0.5, "after straightening: {again}");
        // a picture with almost no ink says nothing
        assert_eq!(
            skew_angle(&GrayImage::from_pixel(300, 300, Luma([255]))),
            0.0
        );
    }

    #[test]
    fn straightening_keeps_the_size_and_whitens_the_corners() {
        let img = DynamicImage::ImageLuma8(page(400, 300, 5, 0.0));
        let r = rotate_by(&img, 5.0);
        assert_eq!((r.width(), r.height()), (400, 300));
        assert_eq!(r.to_luma8().get_pixel(0, 0).0[0], 255);
        assert_eq!(rotate_by(&img, 0.0).to_luma8(), img.to_luma8());
    }

    #[test]
    fn ruled_lines_go_but_strokes_across_them_stay() {
        let mut g = GrayImage::from_pixel(600, 200, Luma([255]));
        for y in [50u32, 100, 150] {
            for x in 0..600 {
                g.put_pixel(x, y, Luma([200]));
            }
        }
        // a downstroke of ink crossing the line at y=100
        for y in 80..120 {
            for x in 300..304 {
                g.put_pixel(x, y, Luma([10]));
            }
        }
        let n = remove_rules(&mut g);
        assert_eq!(n, 3);
        assert_eq!(g.get_pixel(100, 100).0[0], 255, "the rule is gone");
        assert_eq!(g.get_pixel(301, 100).0[0], 10, "the stroke stays");
        assert_eq!(g.get_pixel(301, 90).0[0], 10);
        // a page of plain text has no rules to remove
        let mut t = page(600, 400, 6, 0.0);
        let before = t.clone();
        remove_rules(&mut t);
        assert_eq!(t, before);
    }

    #[test]
    fn the_desk_and_margins_are_cropped_but_a_full_page_is_not() {
        let mut g = GrayImage::from_pixel(800, 800, Luma([255]));
        for y in 300..420 {
            for x in 250..560 {
                if (x / 6 + y / 6) % 2 == 0 {
                    g.put_pixel(x, y, Luma([15]));
                }
            }
        }
        // two specks of dust at the corner do not widen the box
        g.put_pixel(2, 2, Luma([0]));
        g.put_pixel(3, 2, Luma([0]));
        let (x, y, w, h) = ink_box(&g).expect("cropped");
        assert!(
            (200..=250).contains(&x) && (250..=300).contains(&y),
            "{x},{y}"
        );
        assert!(w < 450 && h < 260, "{w}x{h}");
        assert!(
            ink_box(&page(800, 900, 12, 0.0)).is_none() || {
                let b = ink_box(&page(800, 900, 12, 0.0)).unwrap();
                b.2 * b.3 < 800 * 900
            }
        );
        assert!(ink_box(&GrayImage::from_pixel(800, 800, Luma([255]))).is_none());
    }

    #[test]
    fn sideways_pages_are_noticed() {
        let up = page(800, 900, 12, 0.0);
        assert!(!looks_sideways(&up));
        let side = DynamicImage::ImageLuma8(up).rotate90().to_luma8();
        assert!(looks_sideways(&side));
    }

    #[test]
    fn strips_are_cut_in_the_gaps_between_lines() {
        // 40 lines of text, 100 px apart; text occupies 40 rows at the middle of every 100
        let (w, h) = (1000u32, 4000u32);
        let rows: Vec<u32> = (0..h)
            .map(|y| {
                if (30..70).contains(&(y % 100)) {
                    300
                } else {
                    0
                }
            })
            .collect();
        let cuts = line_strips(w, h, &rows);
        assert!(cuts.len() >= 3, "{cuts:?}");
        for &(t, hh) in &cuts {
            for edge in [t, t + hh] {
                if edge != 0 && edge != h {
                    assert!(
                        !(30..70).contains(&(edge % 100)),
                        "cut through a line at {edge}: {cuts:?}"
                    );
                }
            }
        }
        assert_eq!(cuts[0].0, 0);
        assert_eq!(cuts.last().map(|l| l.0 + l.1), Some(h));
        assert!(
            cuts.windows(2).all(|w| w[1].0 < w[0].0 + w[0].1),
            "{cuts:?}"
        );
        // a short page stays whole, and a profile of the wrong size is ignored
        assert_eq!(line_strips(1000, 900, &vec![0; 900]), vec![(0, 900)]);
        assert_eq!(
            line_strips(1000, 4000, &[1, 2, 3]),
            crate::handwriting::strips(1000, 4000)
        );
    }

    #[test]
    fn crisp_makes_ink_black_and_paper_white() {
        let mut g = GrayImage::from_pixel(100, 100, Luma([235]));
        for x in 10..40 {
            for y in 10..20 {
                g.put_pixel(x, y, Luma([140])); // faint pencil
            }
        }
        let c = crisp(&g);
        assert_eq!(c.get_pixel(20, 15).0[0], 0);
        assert_eq!(c.get_pixel(80, 80).0[0], 255);
    }
}
