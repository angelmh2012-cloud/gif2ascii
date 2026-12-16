use crate::error::{Error, Result};
use gif::DisposalMethod;
use std::io::Read;

/// One fully composited frame (RGBA, straight alpha), the size of the logical screen.
pub struct RgbaFrame {
    pub rgba: Vec<u8>,
    pub delay_ms: u32,
}

pub struct Animation {
    pub width: u32,
    pub height: u32,
    pub frames: Vec<RgbaFrame>,
}

/// Decode a GIF into fully composited RGBA frames.
///
/// Honours per-frame offsets, transparency and the three disposal methods, so
/// optimised GIFs (that only store the changed rectangle) come out right.
pub fn decode_gif<R: Read>(reader: R) -> Result<Animation> {
    let mut opts = gif::DecodeOptions::new();
    opts.set_color_output(gif::ColorOutput::RGBA);
    let mut dec = opts.read_info(reader)?;
    let (w, h) = (dec.width() as usize, dec.height() as usize);
    if w == 0 || h == 0 {
        return Err(Error::Decode("image has zero size".into()));
    }

    let mut canvas = vec![0u8; w * h * 4];
    let mut frames = Vec::new();
    // State describing how to dispose of the *previous* frame.
    let mut prev_dispose = DisposalMethod::Any;
    let mut prev_rect = (0usize, 0usize, 0usize, 0usize);
    let mut prev_snapshot: Option<Vec<u8>> = None;

    while let Some(frame) = dec.read_next_frame()? {
        match prev_dispose {
            DisposalMethod::Background => clear_rect(&mut canvas, w, prev_rect),
            DisposalMethod::Previous => {
                if let Some(s) = prev_snapshot.take() {
                    canvas = s;
                }
            }
            _ => {}
        }
        prev_snapshot = (frame.dispose == DisposalMethod::Previous).then(|| canvas.clone());

        let (fl, ft) = (frame.left as usize, frame.top as usize);
        let (fw, fh) = (frame.width as usize, frame.height as usize);
        for y in 0..fh {
            let cy = ft + y;
            if cy >= h {
                break;
            }
            let copy_w = fw.min(w.saturating_sub(fl));
            for x in 0..copy_w {
                let s = (y * fw + x) * 4;
                if frame.buffer[s + 3] != 0 {
                    let d = (cy * w + fl + x) * 4;
                    canvas[d..d + 4].copy_from_slice(&frame.buffer[s..s + 4]);
                }
            }
        }

        let delay_ms = if frame.delay <= 1 { 100 } else { frame.delay as u32 * 10 };
        frames.push(RgbaFrame {
            rgba: canvas.clone(),
            delay_ms,
        });
        prev_dispose = frame.dispose;
        prev_rect = (fl, ft, fw, fh);
    }

    if frames.is_empty() {
        return Err(Error::Decode("GIF has no frames".into()));
    }
    Ok(Animation {
        width: w as u32,
        height: h as u32,
        frames,
    })
}

fn clear_rect(canvas: &mut [u8], w: usize, (l, t, rw, rh): (usize, usize, usize, usize)) {
    let h = canvas.len() / 4 / w;
    for y in t..(t + rh).min(h) {
        let x1 = (l + rw).min(w);
        if l < x1 {
            canvas[(y * w + l) * 4..(y * w + x1) * 4].fill(0);
        }
    }
}
