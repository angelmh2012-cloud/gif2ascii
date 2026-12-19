use crate::convert::AsciiFrame;
use crate::error::{Error, Result};
use font8x8::{UnicodeFonts, BASIC_FONTS, BLOCK_FONTS, BOX_FONTS, LATIN_FONTS};
use gif::{DisposalMethod, Encoder, Frame, Repeat};
use std::collections::HashMap;

#[cfg(feature = "parallel")]
use rayon::prelude::*;

/// Settings for re-rendering ASCII frames as an animated GIF.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(default))]
pub struct RenderOptions {
    /// Pixel scale. One cell is `8*scale` x `16*scale` pixels.
    pub scale: u32,
    /// Background colour. `None` keeps the background transparent.
    pub bg: Option<[u8; 3]>,
    /// Force every glyph to this colour (monochrome export).
    pub fg: Option<[u8; 3]>,
    /// Colour quantiser speed, 1 (best) - 30 (fastest).
    pub speed: i32,
    /// Multiplies every frame delay (2.0 = twice as slow).
    pub delay_scale: f32,
}

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions {
            scale: 1,
            bg: Some([0, 0, 0]),
            fg: None,
            speed: 10,
            delay_scale: 1.0,
        }
    }
}

fn glyph(c: char) -> [u8; 8] {
    BASIC_FONTS
        .get(c)
        .or_else(|| BLOCK_FONTS.get(c))
        .or_else(|| BOX_FONTS.get(c))
        .or_else(|| LATIN_FONTS.get(c))
        .unwrap_or([0; 8])
}

/// Draw the frames with an embedded 8x8 bitmap font (doubled vertically so that
/// cells keep the usual 1:2 terminal proportions) and encode an animated GIF.
/// Transparent cells stay transparent when `bg` is `None`.
pub fn render_gif(frames: &[AsciiFrame], o: &RenderOptions) -> Result<Vec<u8>> {
    let first = frames
        .first()
        .ok_or_else(|| Error::Invalid("no frames to render".into()))?;
    let scale = o.scale.clamp(1, 16) as usize;
    let (cw, ch) = (8 * scale, 16 * scale);
    let (pw, ph) = (first.cols * cw, first.rows * ch);
    if pw == 0 || ph == 0 || pw > u16::MAX as usize || ph > u16::MAX as usize {
        return Err(Error::Invalid(format!(
            "rendered image would be {pw}x{ph}px; lower the width or the scale (max 65535px)"
        )));
    }

    // Glyph bitmaps for every distinct character, looked up once.
    let mut glyphs: HashMap<char, [u8; 8]> = HashMap::new();
    for f in frames {
        for c in &f.cells {
            glyphs.entry(c.ch).or_insert_with(|| glyph(c.ch));
        }
    }
    let bg = o.bg.map(|[r, g, b]| [r, g, b, 255]).unwrap_or([0, 0, 0, 0]);
    let dispose = if o.bg.is_some() {
        DisposalMethod::Keep
    } else {
        DisposalMethod::Background
    };
    let speed = o.speed.clamp(1, 30);

    // Drawing + colour quantisation is the expensive part, so frames are built in parallel when possible.
    let build = |f: &AsciiFrame| -> Frame<'static> {
        let mut buf = vec![0u8; pw * ph * 4];
        for px in buf.as_chunks_mut::<4>().0 {
            px.copy_from_slice(&bg);
        }
        for (i, cell) in f.cells.iter().enumerate() {
            if cell.a == 0 || cell.ch == ' ' {
                continue;
            }
            let g = glyphs[&cell.ch];
            let rgb = o.fg.unwrap_or(cell.rgb);
            let color = [rgb[0], rgb[1], rgb[2], 255];
            let (x0, y0) = ((i % f.cols) * cw, (i / f.cols) * ch);
            for py in 0..ch {
                let bits = g[py * 8 / ch];
                if bits == 0 {
                    continue;
                }
                let row = ((y0 + py) * pw + x0) * 4;
                for px in 0..cw {
                    if (bits >> (px * 8 / cw)) & 1 == 1 {
                        buf[row + px * 4..row + px * 4 + 4].copy_from_slice(&color);
                    }
                }
            }
        }
        let mut frame = Frame::from_rgba_speed(pw as u16, ph as u16, &mut buf, speed);
        let ms = (f.delay_ms as f32 * o.delay_scale.max(0.05)).round() as u32;
        frame.delay = ((ms / 10).max(2)).min(u16::MAX as u32) as u16;
        frame.dispose = dispose;
        frame
    };
    #[cfg(feature = "parallel")]
    let built: Vec<Frame<'static>> = frames.par_iter().map(build).collect();
    #[cfg(not(feature = "parallel"))]
    let built: Vec<Frame<'static>> = frames.iter().map(build).collect();

    let mut out = Vec::new();
    {
        let mut enc = Encoder::new(&mut out, pw as u16, ph as u16, &[])?;
        enc.set_repeat(Repeat::Infinite)?;
        for frame in &built {
            enc.write_frame(frame)?;
        }
    }
    Ok(out)
}
