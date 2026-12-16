use crate::convert::AsciiFrame;
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(rename_all = "lowercase"))]
pub enum ColorMode {
    /// 24-bit colour (`ESC[38;2;r;g;bm`).
    TrueColor,
    /// xterm 256 colour palette.
    Ansi256,
    /// No colour codes at all.
    Mono,
}

/// Render a frame as text with ANSI colour escapes. Rows are separated by `\n`
/// and each coloured row ends with a reset, so the output is safe to `cat`.
pub fn frame_to_ansi(frame: &AsciiFrame, mode: ColorMode) -> String {
    if mode == ColorMode::Mono {
        return frame_to_text(frame);
    }
    let mut out = String::with_capacity(frame.cells.len() * 8);
    for row in frame.cells.chunks(frame.cols) {
        let mut cur: Option<[u8; 3]> = None;
        for c in row {
            if c.a == 0 || c.ch == ' ' {
                out.push(' ');
                continue;
            }
            let key = quantize(c.rgb, mode);
            if cur != Some(key) {
                cur = Some(key);
                match mode {
                    ColorMode::TrueColor => {
                        let _ = write!(out, "\x1b[38;2;{};{};{}m", c.rgb[0], c.rgb[1], c.rgb[2]);
                    }
                    _ => {
                        let _ = write!(out, "\x1b[38;5;{}m", to_256(c.rgb));
                    }
                }
            }
            out.push(c.ch);
        }
        if cur.is_some() {
            out.push_str("\x1b[0m");
        }
        out.push('\n');
    }
    out
}

/// Plain text, no colour.
pub fn frame_to_text(frame: &AsciiFrame) -> String {
    let mut out = String::with_capacity(frame.cells.len() + frame.rows);
    for row in frame.cells.chunks(frame.cols) {
        let line: String = row.iter().map(|c| if c.a == 0 { ' ' } else { c.ch }).collect();
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out
}

fn quantize(rgb: [u8; 3], mode: ColorMode) -> [u8; 3] {
    if mode == ColorMode::TrueColor {
        rgb
    } else {
        let i = to_256(rgb);
        [i, 0, 0]
    }
}

fn to_256([r, g, b]: [u8; 3]) -> u8 {
    let (ri, gi, bi) = (r as i32, g as i32, b as i32);
    if (ri - gi).abs() < 10 && (gi - bi).abs() < 10 {
        // Grey ramp 232..=255 (8 + 10*i), with the cube ends for near black/white.
        let v = (ri + gi + bi) / 3;
        if v < 4 {
            return 16;
        }
        if v > 246 {
            return 231;
        }
        return 232 + ((v - 8).max(0) * 24 / 240).min(23) as u8;
    }
    let q = |v: i32| ((v * 5 + 127) / 255) as u8;
    16 + 36 * q(ri) + 6 * q(gi) + q(bi)
}
