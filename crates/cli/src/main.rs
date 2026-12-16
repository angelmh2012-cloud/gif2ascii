use clap::{CommandFactory, Parser, ValueEnum};
use clap_complete::Shell;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, queue,
    style::Print,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use gif2ascii_core::{
    charset_preset, convert_animation, decode_gif, frame_to_ansi, render_gif, AsciiFrame, ColorMode, Options,
    RenderOptions,
};
use std::{
    fs::File,
    io::{self, BufReader, Cursor, IsTerminal, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

#[derive(Parser)]
#[command(
    name = "gif2ascii",
    version,
    about = "Convert GIFs to colour ASCII art. Plays in the terminal, or exports .ans/.txt/.gif.",
    after_help = "Examples:\n  gif2ascii cat.gif                      play in the terminal (q quits, space pauses)\n  gif2ascii cat.gif -w 60 -o cat.gif.ans  export ANSI text (frames separated by form feed)\n  gif2ascii logo.gif -o out.gif --bg transparent   re-render as a GIF keeping transparency\n  gif2ascii cat.gif --frame 0 | less -R  print one frame"
)]
struct Cli {
    /// Input GIF file ("-" reads stdin)
    #[arg(required_unless_present = "completions")]
    input: Option<PathBuf>,

    /// Width in characters (default: terminal width when playing, 80 when exporting)
    #[arg(short, long)]
    width: Option<u32>,

    /// Height in characters (default: derived from the image proportions)
    #[arg(short = 'H', long)]
    height: Option<u32>,

    /// Character cell width/height ratio of your font
    #[arg(long, default_value_t = 0.5)]
    aspect: f32,

    /// Preset name (standard, detailed, blocks, minimal) or your own ramp, dark to light
    #[arg(short, long, default_value = "standard")]
    charset: String,

    /// Colour mode for the terminal and for .ans/.txt export
    #[arg(long, value_enum, default_value_t = ColorArg::Truecolor)]
    color: ColorArg,

    /// Swap dark and light (for light backgrounds)
    #[arg(short, long)]
    invert: bool,

    /// Brightness offset, -1.0 to 1.0
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    brightness: f32,

    /// Contrast multiplier, 1.0 = unchanged
    #[arg(long, default_value_t = 1.0)]
    contrast: f32,

    /// Cells with average alpha below this (0-255) are left transparent
    #[arg(long, default_value_t = 128)]
    alpha_threshold: u8,

    /// Write to a file instead of playing ("-" = stdout, ANSI text). Format comes from the extension.
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Force the output format
    #[arg(long, value_enum)]
    format: Option<Format>,

    /// GIF export: pixel scale (a cell is 8x16 px times this)
    #[arg(long, default_value_t = 1)]
    scale: u32,

    /// GIF export: background colour (#rrggbb) or "transparent"
    #[arg(long, default_value = "#000000")]
    bg: String,

    /// GIF export with --color mono: text colour
    #[arg(long, default_value = "#ffffff")]
    fg: String,

    /// Playback / GIF speed multiplier (2 = twice as fast)
    #[arg(long, default_value_t = 1.0)]
    speed: f32,

    /// Play once instead of looping
    #[arg(long)]
    once: bool,

    /// Only convert this frame (0-based) for .ans/.txt/stdout
    #[arg(long)]
    frame: Option<usize>,

    /// Print shell completions and exit
    #[arg(long, value_enum, value_name = "SHELL")]
    completions: Option<Shell>,
}

#[derive(Clone, Copy, ValueEnum)]
enum ColorArg {
    Truecolor,
    Ansi256,
    Mono,
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Format {
    Ans,
    Txt,
    Gif,
}

impl From<ColorArg> for ColorMode {
    fn from(c: ColorArg) -> Self {
        match c {
            ColorArg::Truecolor => ColorMode::TrueColor,
            ColorArg::Ansi256 => ColorMode::Ansi256,
            ColorArg::Mono => ColorMode::Mono,
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("gif2ascii: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    if let Some(shell) = cli.completions {
        clap_complete::generate(shell, &mut Cli::command(), "gif2ascii", &mut io::stdout());
        return Ok(());
    }
    let input = cli.input.as_deref().expect("clap enforces input");
    let anim = if input == Path::new("-") {
        let mut buf = Vec::new();
        io::stdin().lock().read_to_end(&mut buf)?;
        decode_gif(Cursor::new(buf))?
    } else {
        let f = File::open(input).map_err(|e| format!("{}: {e}", input.display()))?;
        decode_gif(BufReader::new(f))?
    };

    let to_file = cli.output.is_some();
    let interactive = !to_file && io::stdout().is_terminal();
    // On Windows this switches the console to ANSI mode so colour codes are not printed literally.
    #[cfg(windows)]
    if interactive {
        let _ = crossterm::ansi_support::supports_ansi();
    }

    // Size: fit the terminal when playing, 80 columns otherwise.
    let aspect = cli.aspect;
    let (mut cols, mut rows) = (cli.width, cli.height);
    if interactive {
        let (tc, tr) = terminal::size().unwrap_or((80, 24));
        let max_rows = (tr as u32).saturating_sub(1).max(1);
        let c = cols.unwrap_or(tc as u32).min(tc as u32);
        rows = Some(rows.unwrap_or(max_rows).min(max_rows));
        // Keep proportions: shrink the width if the height is the limit.
        if cli.height.is_none() {
            let by_rows = (max_rows as f32 * anim.width as f32 / (anim.height as f32 * aspect)).floor() as u32;
            cols = Some(c.min(by_rows.max(1)));
            rows = None;
        } else {
            cols = Some(c);
        }
    }
    let opts = Options {
        cols: cols.unwrap_or(80),
        rows,
        aspect,
        charset: charset_preset(&cli.charset)
            .map(str::to_string)
            .unwrap_or_else(|| cli.charset.clone()),
        invert: cli.invert,
        brightness: cli.brightness,
        contrast: cli.contrast,
        alpha_threshold: cli.alpha_threshold,
    };
    let frames = convert_animation(&anim, &opts)?;
    let mode: ColorMode = cli.color.into();
    if cli.speed <= 0.0 {
        return Err("--speed must be greater than 0".into());
    }

    if let Some(out) = &cli.output {
        let fmt = cli
            .format
            .or_else(|| format_from_ext(out))
            .ok_or("cannot tell the format: use a .ans, .txt or .gif extension or --format")?;
        return export(&cli, &frames, out, fmt, mode);
    }
    if !interactive {
        // Piped: print a single frame.
        let f = pick_frame(&frames, cli.frame)?;
        io::stdout().write_all(frame_to_ansi(f, mode).as_bytes())?;
        return Ok(());
    }
    if let Some(i) = cli.frame {
        let f = pick_frame(&frames, Some(i))?;
        io::stdout().write_all(frame_to_ansi(f, mode).as_bytes())?;
        return Ok(());
    }
    play(&frames, mode, cli.speed, cli.once)?;
    Ok(())
}

fn format_from_ext(p: &Path) -> Option<Format> {
    if p == Path::new("-") {
        return Some(Format::Ans);
    }
    match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "gif" => Some(Format::Gif),
        "ans" => Some(Format::Ans),
        "txt" => Some(Format::Txt),
        _ => None,
    }
}

fn pick_frame(frames: &[AsciiFrame], i: Option<usize>) -> Result<&AsciiFrame, String> {
    let i = i.unwrap_or(0);
    frames
        .get(i)
        .ok_or_else(|| format!("frame {i} does not exist (the GIF has {} frames)", frames.len()))
}

fn parse_color(s: &str) -> Result<Option<[u8; 3]>, String> {
    let t = s.trim().trim_start_matches('#');
    if t.eq_ignore_ascii_case("transparent") || t.eq_ignore_ascii_case("none") {
        return Ok(None);
    }
    let bad = || format!("invalid colour '{s}': use #rrggbb or 'transparent'");
    let t = match t.len() {
        3 => t.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 => t.to_string(),
        _ => return Err(bad()),
    };
    let v = u32::from_str_radix(&t, 16).map_err(|_| bad())?;
    Ok(Some([(v >> 16) as u8, (v >> 8) as u8, v as u8]))
}

fn export(
    cli: &Cli,
    frames: &[AsciiFrame],
    out: &Path,
    fmt: Format,
    mode: ColorMode,
) -> Result<(), Box<dyn std::error::Error>> {
    let bytes: Vec<u8> = match fmt {
        Format::Gif => {
            let ro = RenderOptions {
                scale: cli.scale,
                bg: parse_color(&cli.bg)?,
                fg: if mode == ColorMode::Mono {
                    Some(parse_color(&cli.fg)?.unwrap_or([255, 255, 255]))
                } else {
                    None
                },
                speed: 10,
                delay_scale: 1.0 / cli.speed,
            };
            let slice = match cli.frame {
                Some(i) => std::slice::from_ref(pick_frame(frames, Some(i))?),
                None => frames,
            };
            render_gif(slice, &ro)?
        }
        Format::Ans | Format::Txt => {
            let sel: Vec<&AsciiFrame> = match cli.frame {
                Some(i) => vec![pick_frame(frames, Some(i))?],
                None => frames.iter().collect(),
            };
            // Several frames are separated by a form feed (0x0C).
            sel.iter()
                .map(|f| frame_to_ansi(f, mode))
                .collect::<Vec<_>>()
                .join("\x0c")
                .into_bytes()
        }
    };
    if out == Path::new("-") {
        if fmt == Format::Gif {
            return Err("refusing to write a binary GIF to stdout; give a file name".into());
        }
        io::stdout().write_all(&bytes)?;
    } else {
        std::fs::write(out, &bytes).map_err(|e| format!("{}: {e}", out.display()))?;
        eprintln!(
            "wrote {} ({} frame{}, {} bytes)",
            out.display(),
            if cli.frame.is_some() { 1 } else { frames.len() },
            if cli.frame.is_some() || frames.len() == 1 {
                ""
            } else {
                "s"
            },
            bytes.len()
        );
    }
    Ok(())
}

struct TermGuard;
impl TermGuard {
    fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen, Hide, Clear(ClearType::All))?;
        Ok(TermGuard)
    }
}
impl Drop for TermGuard {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

fn play(frames: &[AsciiFrame], mode: ColorMode, speed: f32, once: bool) -> io::Result<()> {
    let rendered: Vec<String> = frames
        .iter()
        .map(|f| frame_to_ansi(f, mode).replace('\n', "\r\n"))
        .collect();
    let _guard = TermGuard::enter()?;
    let mut out = io::BufWriter::new(io::stdout());
    let mut i = 0usize;
    let mut paused = false;
    loop {
        queue!(out, MoveTo(0, 0), Print(&rendered[i]))?;
        out.flush()?;
        let wait = if paused {
            Duration::from_secs(3600)
        } else {
            Duration::from_millis(((frames[i].delay_ms as f32 / speed) as u64).max(10))
        };
        let deadline = std::time::Instant::now() + wait;
        loop {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if !event::poll(left)? {
                break;
            }
            match event::read()? {
                Event::Key(k) if k.kind == KeyEventKind::Press => match k.code {
                    KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                    KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => return Ok(()),
                    KeyCode::Char(' ') => {
                        paused = !paused;
                        break;
                    }
                    _ => {}
                },
                Event::Resize(..) => {
                    queue!(out, Clear(ClearType::All))?;
                    break;
                }
                _ => {}
            }
        }
        if paused {
            continue;
        }
        i += 1;
        if i == frames.len() {
            if once {
                return Ok(());
            }
            i = 0;
        }
    }
}
