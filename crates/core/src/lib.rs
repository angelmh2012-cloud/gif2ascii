//! gif2ascii core: shared by the CLI and the WebAssembly GUI.
//!
//! Pipeline: [`decode_gif`] -> [`convert_animation`] -> [`frame_to_ansi`] / [`render_gif`].

mod ansi;
mod charset;
mod convert;
mod decode;
mod error;
mod render;

pub use ansi::{frame_to_ansi, frame_to_text, ColorMode};
pub use charset::{preset as charset_preset, PRESETS as CHARSET_PRESETS};
pub use convert::{convert_animation, convert_frame, AsciiFrame, Cell, Options};
pub use decode::{decode_gif, Animation, RgbaFrame};
pub use error::{Error, Result};
pub use render::{render_gif, RenderOptions};
