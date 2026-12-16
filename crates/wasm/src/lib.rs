use gif2ascii_core::{
    convert_animation, decode_gif, frame_to_ansi, render_gif, Animation, AsciiFrame, ColorMode, Options, RenderOptions,
    CHARSET_PRESETS,
};
use wasm_bindgen::prelude::*;

fn err<E: std::fmt::Display>(e: E) -> JsError {
    JsError::new(&e.to_string())
}

/// A decoded GIF kept in memory so that settings can be changed without re-decoding.
#[wasm_bindgen]
pub struct Gif {
    anim: Animation,
}

#[wasm_bindgen]
impl Gif {
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<Gif, JsError> {
        Ok(Gif {
            anim: decode_gif(bytes).map_err(err)?,
        })
    }
    pub fn width(&self) -> u32 {
        self.anim.width
    }
    pub fn height(&self) -> u32 {
        self.anim.height
    }
    pub fn frame_count(&self) -> usize {
        self.anim.frames.len()
    }
    /// `opts_json` is a JSON object of conversion options (all fields optional).
    pub fn convert(&self, opts_json: &str) -> Result<Ascii, JsError> {
        let opts: Options = serde_json::from_str(opts_json).map_err(err)?;
        Ok(Ascii {
            frames: convert_animation(&self.anim, &opts).map_err(err)?,
        })
    }
}

/// Converted frames, ready to preview or export.
#[wasm_bindgen]
pub struct Ascii {
    frames: Vec<AsciiFrame>,
}

#[wasm_bindgen]
impl Ascii {
    pub fn cols(&self) -> usize {
        self.frames[0].cols
    }
    pub fn rows(&self) -> usize {
        self.frames[0].rows
    }
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }
    pub fn delay_ms(&self, i: usize) -> u32 {
        self.frames[i].delay_ms
    }

    /// HTML for a `<pre>`: coloured `<span>` runs, escaped. `mono` skips the colours.
    pub fn frame_html(&self, i: usize, mono: bool) -> String {
        let f = &self.frames[i];
        let mut out = String::with_capacity(f.cells.len() * 4);
        for (r, row) in f.cells.chunks(f.cols).enumerate() {
            if r > 0 {
                out.push('\n');
            }
            let mut open: Option<[u8; 3]> = None;
            for c in row {
                if c.a == 0 || c.ch == ' ' {
                    out.push(' ');
                    continue;
                }
                if !mono && open != Some(c.rgb) {
                    if open.is_some() {
                        out.push_str("</span>");
                    }
                    out.push_str(&format!(
                        "<span style=\"color:#{:02x}{:02x}{:02x}\">",
                        c.rgb[0], c.rgb[1], c.rgb[2]
                    ));
                    open = Some(c.rgb);
                }
                match c.ch {
                    '<' => out.push_str("&lt;"),
                    '>' => out.push_str("&gt;"),
                    '&' => out.push_str("&amp;"),
                    ch => out.push(ch),
                }
            }
            if open.is_some() {
                out.push_str("</span>");
            }
        }
        out
    }

    /// ANSI/plain text. `mode`: "truecolor", "ansi256" or "mono". `frame < 0` exports
    /// every frame separated by a form feed (0x0C).
    pub fn to_ansi(&self, mode: &str, frame: i32) -> Result<String, JsError> {
        let mode = match mode {
            "truecolor" => ColorMode::TrueColor,
            "ansi256" => ColorMode::Ansi256,
            "mono" => ColorMode::Mono,
            other => return Err(err(format!("unknown colour mode '{other}'"))),
        };
        if frame >= 0 {
            let f = self
                .frames
                .get(frame as usize)
                .ok_or_else(|| err("frame out of range"))?;
            return Ok(frame_to_ansi(f, mode));
        }
        Ok(self
            .frames
            .iter()
            .map(|f| frame_to_ansi(f, mode))
            .collect::<Vec<_>>()
            .join("\x0c"))
    }

    /// Re-render as an animated GIF. `opts_json` = {scale, bg:[r,g,b]|null, fg:[r,g,b]|null, speed, delay_scale}.
    pub fn to_gif(&self, opts_json: &str) -> Result<Vec<u8>, JsError> {
        let opts: RenderOptions = serde_json::from_str(opts_json).map_err(err)?;
        render_gif(&self.frames, &opts).map_err(err)
    }
}

/// JSON list of `[name, ramp]` character presets.
#[wasm_bindgen]
pub fn charset_presets() -> String {
    serde_json::to_string(CHARSET_PRESETS).unwrap_or_else(|_| "[]".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BALL: &[u8] = include_bytes!("../../../tests/fixtures/ball.gif");

    // JsError is not Debug, so `.ok().expect()` is intentional here.
    #[allow(clippy::ok_expect)]
    #[test]
    fn preview_and_export_paths() {
        let gif = Gif::new(BALL).ok().expect("decode");
        assert_eq!((gif.width(), gif.height(), gif.frame_count()), (96, 64, 12));
        // Partial JSON: every missing field falls back to its default.
        let a = gif.convert(r#"{"cols":24,"invert":true}"#).ok().expect("convert");
        assert_eq!((a.cols(), a.frame_count()), (24, 12));
        let html = a.frame_html(3, false);
        assert!(html.contains("<span style=\"color:#") && html.contains('\n'));
        assert!(!a.frame_html(3, true).contains("<span"));
        assert!(a.to_ansi("truecolor", -1).ok().unwrap().contains('\x0c'));
        assert!(!a.to_ansi("mono", 0).ok().unwrap().contains('\x1b'));
        let gif_bytes = a
            .to_gif(r#"{"scale":1,"bg":null,"fg":[0,255,0]}"#)
            .ok()
            .expect("render");
        assert_eq!(&gif_bytes[..3], b"GIF");
    }
}
