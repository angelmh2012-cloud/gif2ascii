use crate::charset;
use crate::decode::{Animation, RgbaFrame};
use crate::error::{Error, Result};

#[cfg(feature = "parallel")]
use rayon::prelude::*;

/// Conversion settings.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(default))]
pub struct Options {
    /// Output width in characters.
    pub cols: u32,
    /// Output height in characters. `None` keeps the image proportions using `aspect`.
    pub rows: Option<u32>,
    /// Character cell width / height. Terminals are about 0.5.
    pub aspect: f32,
    /// Ramp from darkest to lightest. Empty means the "standard" preset.
    pub charset: String,
    /// Swap dark and light (useful for light backgrounds).
    pub invert: bool,
    /// Added to luminance, -1.0..1.0.
    pub brightness: f32,
    /// Contrast multiplier around mid grey. 1.0 = unchanged.
    pub contrast: f32,
    /// Cells whose average alpha is below this (0-255) become fully transparent.
    pub alpha_threshold: u8,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            cols: 80,
            rows: None,
            aspect: 0.5,
            charset: String::new(),
            invert: false,
            brightness: 0.0,
            contrast: 1.0,
            alpha_threshold: 128,
        }
    }
}

/// One character cell. `a == 0` means the cell is transparent (nothing drawn).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub rgb: [u8; 3],
    pub a: u8,
}

pub struct AsciiFrame {
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<Cell>,
    pub delay_ms: u32,
}

struct Resolved {
    cols: usize,
    rows: usize,
    ramp: Vec<char>,
    invert: bool,
    brightness: f32,
    contrast: f32,
    alpha_threshold: u32,
}

fn resolve(w: usize, h: usize, o: &Options) -> Result<Resolved> {
    if o.cols == 0 {
        return Err(Error::Invalid("width must be at least 1".into()));
    }
    if !(o.aspect.is_finite() && o.aspect > 0.0) {
        return Err(Error::Invalid("aspect must be a positive number".into()));
    }
    let cols = (o.cols as usize).min(w.max(1) * 8).max(1);
    let rows = match o.rows {
        Some(r) if r > 0 => r as usize,
        _ => ((cols as f32) * (h as f32) / (w as f32) * o.aspect).round().max(1.0) as usize,
    };
    if cols * rows > 4_000_000 {
        return Err(Error::Invalid("output is too large".into()));
    }
    let ramp_src = if o.charset.is_empty() {
        charset::preset("standard").unwrap()
    } else {
        &o.charset
    };
    let ramp: Vec<char> = ramp_src.chars().collect();
    Ok(Resolved {
        cols,
        rows,
        ramp,
        invert: o.invert,
        brightness: o.brightness,
        contrast: o.contrast,
        alpha_threshold: o.alpha_threshold as u32,
    })
}

/// Convert every frame. Runs in parallel when the `parallel` feature is on.
pub fn convert_animation(anim: &Animation, opts: &Options) -> Result<Vec<AsciiFrame>> {
    let r = resolve(anim.width as usize, anim.height as usize, opts)?;
    let (w, h) = (anim.width as usize, anim.height as usize);
    #[cfg(feature = "parallel")]
    {
        Ok(anim.frames.par_iter().map(|f| convert_with(f, w, h, &r)).collect())
    }
    #[cfg(not(feature = "parallel"))]
    {
        Ok(anim.frames.iter().map(|f| convert_with(f, w, h, &r)).collect())
    }
}

/// Convert a single frame.
pub fn convert_frame(frame: &RgbaFrame, width: u32, height: u32, opts: &Options) -> Result<AsciiFrame> {
    let r = resolve(width as usize, height as usize, opts)?;
    Ok(convert_with(frame, width as usize, height as usize, &r))
}

fn convert_with(frame: &RgbaFrame, w: usize, h: usize, o: &Resolved) -> AsciiFrame {
    let (cols, rows) = (o.cols, o.rows);
    // Source pixel boundaries of each cell; every cell covers at least one pixel.
    let xb: Vec<(usize, usize)> = (0..cols).map(|c| bounds(c, cols, w)).collect();
    let yb: Vec<(usize, usize)> = (0..rows).map(|r| bounds(r, rows, h)).collect();
    let last = o.ramp.len().saturating_sub(1) as f32;
    let mut cells = Vec::with_capacity(cols * rows);

    for &(y0, y1) in &yb {
        for &(x0, x1) in &xb {
            let (mut sr, mut sg, mut sb, mut sa) = (0u64, 0u64, 0u64, 0u64);
            for y in y0..y1 {
                let row = &frame.rgba[(y * w + x0) * 4..(y * w + x1) * 4];
                for p in row.as_chunks::<4>().0 {
                    let a = p[3] as u64;
                    sr += p[0] as u64 * a;
                    sg += p[1] as u64 * a;
                    sb += p[2] as u64 * a;
                    sa += a;
                }
            }
            let n = ((y1 - y0) * (x1 - x0)) as u64;
            let avg_a = (sa / n) as u32;
            if sa == 0 || avg_a < o.alpha_threshold.max(1) {
                cells.push(Cell {
                    ch: ' ',
                    rgb: [0, 0, 0],
                    a: 0,
                });
                continue;
            }
            let (r, g, b) = ((sr / sa) as u8, (sg / sa) as u8, (sb / sa) as u8);
            let mut l = (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32) / 255.0;
            l = (l - 0.5) * o.contrast + 0.5 + o.brightness;
            l = l.clamp(0.0, 1.0);
            if o.invert {
                l = 1.0 - l;
            }
            let ch = o.ramp[(l * last).round() as usize];
            cells.push(Cell {
                ch,
                rgb: [r, g, b],
                a: 255,
            });
        }
    }
    AsciiFrame {
        cols,
        rows,
        cells,
        delay_ms: frame.delay_ms,
    }
}

fn bounds(i: usize, n: usize, total: usize) -> (usize, usize) {
    let a = i * total / n;
    let b = ((i + 1) * total / n).max(a + 1).min(total);
    (a.min(total - 1), b)
}
