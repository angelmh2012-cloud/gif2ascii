use gif::{DisposalMethod, Encoder, Frame, Repeat};
use gif2ascii_core::*;

type Spec = (u16, u16, u16, u16, Vec<u8>, DisposalMethod);

/// Build a GIF from (left, top, w, h, rgba, dispose) frames on a w x h screen.
fn make_gif(w: u16, h: u16, frames: &[Spec]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = Encoder::new(&mut out, w, h, &[]).unwrap();
        enc.set_repeat(Repeat::Infinite).unwrap();
        for (l, t, fw, fh, rgba, d) in frames {
            let mut px = rgba.clone();
            let mut f = Frame::from_rgba(*fw, *fh, &mut px);
            f.left = *l;
            f.top = *t;
            f.dispose = *d;
            f.delay = 5;
            enc.write_frame(&f).unwrap();
        }
    }
    out
}

fn solid(w: usize, h: usize, c: [u8; 4]) -> Vec<u8> {
    (0..w * h).flat_map(|_| c).collect()
}

fn px(a: &Animation, f: usize, x: usize, y: usize) -> [u8; 4] {
    let i = (y * a.width as usize + x) * 4;
    a.frames[f].rgba[i..i + 4].try_into().unwrap()
}

#[test]
fn decode_keeps_pixels_under_transparent_and_honours_disposal() {
    let red = solid(4, 4, [255, 0, 0, 255]);
    // 2x2 patch at (1,1): top-left transparent, rest green. Disposed to background afterwards.
    let mut patch = solid(2, 2, [0, 255, 0, 255]);
    patch[0..4].copy_from_slice(&[0, 0, 0, 0]);
    let gif = make_gif(
        4,
        4,
        &[
            (0, 0, 4, 4, red, DisposalMethod::Keep),
            (1, 1, 2, 2, patch, DisposalMethod::Background),
            (0, 0, 1, 1, solid(1, 1, [0, 0, 255, 255]), DisposalMethod::Keep),
        ],
    );
    let a = decode_gif(&gif[..]).unwrap();
    assert_eq!((a.width, a.height, a.frames.len()), (4, 4, 3));
    // Frame 1: transparent patch pixel shows the red underneath, others are green.
    assert_eq!(px(&a, 1, 1, 1), [255, 0, 0, 255]);
    assert_eq!(px(&a, 1, 2, 2), [0, 255, 0, 255]);
    // Frame 2: the patch area was disposed to background (transparent), the rest is still red.
    assert_eq!(px(&a, 2, 2, 2)[3], 0);
    assert_eq!(px(&a, 2, 3, 3), [255, 0, 0, 255]);
    assert_eq!(px(&a, 2, 0, 0), [0, 0, 255, 255]);
    assert_eq!(a.frames[0].delay_ms, 50);
}

#[test]
fn restore_previous_disposal() {
    let red = solid(4, 4, [255, 0, 0, 255]);
    let gif = make_gif(
        4,
        4,
        &[
            (0, 0, 4, 4, red, DisposalMethod::Keep),
            (0, 0, 2, 2, solid(2, 2, [0, 255, 0, 255]), DisposalMethod::Previous),
            (3, 3, 1, 1, solid(1, 1, [0, 0, 255, 255]), DisposalMethod::Keep),
        ],
    );
    let a = decode_gif(&gif[..]).unwrap();
    assert_eq!(px(&a, 1, 0, 0), [0, 255, 0, 255]);
    // Green patch is undone before frame 2 is drawn.
    assert_eq!(px(&a, 2, 0, 0), [255, 0, 0, 255]);
    assert_eq!(px(&a, 2, 3, 3), [0, 0, 255, 255]);
}

#[test]
fn transparent_cells_stay_empty_and_luminance_maps_to_ramp() {
    let mut rgba = solid(8, 4, [255, 255, 255, 255]); // white
    for y in 0..4 {
        for x in 0..4 {
            rgba[(y * 8 + x) * 4 + 3] = 0; // left half transparent
        }
    }
    let gif = make_gif(8, 4, &[(0, 0, 8, 4, rgba, DisposalMethod::Keep)]);
    let a = decode_gif(&gif[..]).unwrap();
    let opts = Options {
        cols: 2,
        rows: Some(1),
        ..Default::default()
    };
    let f = &convert_animation(&a, &opts).unwrap()[0];
    assert_eq!(f.cells[0].a, 0);
    assert_eq!(f.cells[0].ch, ' ');
    assert_eq!(f.cells[1].ch, '@');
    assert_eq!(f.cells[1].rgb, [255, 255, 255]);
    let inv = Options { invert: true, ..opts };
    assert_eq!(convert_animation(&a, &inv).unwrap()[0].cells[1].ch, ' ');
}

#[test]
fn ansi_and_text_output() {
    let gif = make_gif(
        2,
        2,
        &[(0, 0, 2, 2, solid(2, 2, [200, 100, 50, 255]), DisposalMethod::Keep)],
    );
    let a = decode_gif(&gif[..]).unwrap();
    let f = &convert_animation(
        &a,
        &Options {
            cols: 2,
            rows: Some(1),
            ..Default::default()
        },
    )
    .unwrap()[0];
    let tc = frame_to_ansi(f, ColorMode::TrueColor);
    assert!(tc.contains("\x1b[38;2;200;100;50m") && tc.ends_with("\x1b[0m\n"));
    assert!(frame_to_ansi(f, ColorMode::Ansi256).contains("\x1b[38;5;"));
    assert!(!frame_to_ansi(f, ColorMode::Mono).contains('\x1b'));
}

#[test]
fn rendered_gif_round_trips_with_transparency() {
    let red = solid(16, 16, [255, 0, 0, 255]);
    let gif = make_gif(
        16,
        16,
        &[
            (0, 0, 16, 16, red.clone(), DisposalMethod::Keep),
            (0, 0, 16, 16, red, DisposalMethod::Keep),
        ],
    );
    let a = decode_gif(&gif[..]).unwrap();
    let frames = convert_animation(
        &a,
        &Options {
            cols: 4,
            ..Default::default()
        },
    )
    .unwrap();
    let (cols, rows) = (frames[0].cols as u32, frames[0].rows as u32);
    let out = render_gif(
        &frames,
        &RenderOptions {
            bg: None,
            ..Default::default()
        },
    )
    .unwrap();
    let b = decode_gif(&out[..]).unwrap();
    assert_eq!((b.width, b.height, b.frames.len()), (cols * 8, rows * 16, 2));
    assert_eq!(px(&b, 0, 0, 0)[3], 0, "background must stay transparent");
    let opaque = (0..(b.width * b.height) as usize)
        .filter(|i| b.frames[0].rgba[i * 4 + 3] != 0)
        .count();
    assert!(opaque > 0, "glyph pixels must be drawn");
}

#[test]
fn rejects_bad_input() {
    assert!(decode_gif(&b"not a gif"[..]).is_err());
    let gif = make_gif(2, 2, &[(0, 0, 2, 2, solid(2, 2, [1, 2, 3, 255]), DisposalMethod::Keep)]);
    let a = decode_gif(&gif[..]).unwrap();
    assert!(convert_animation(
        &a,
        &Options {
            cols: 0,
            ..Default::default()
        }
    )
    .is_err());
    assert!(render_gif(&[], &RenderOptions::default()).is_err());
}
