# gif2ascii

Convert GIFs to **colour ASCII art**, keeping **transparency**. Play the result in your terminal or export it as
ANSI text or as a re-rendered GIF. One Rust core powers both a fast **CLI** and a **web GUI** (WebAssembly) that runs
entirely in your browser.

**Web GUI:** <https://angelmh2012-cloud.github.io/gif2ascii/>  ·  [Léeme en español](README.es.md)

## Features

- Correct GIF decoding: frame offsets, transparency and all disposal methods (optimised GIFs look right).
- Transparent pixels stay transparent: no characters are drawn there, and the GIF export can keep the alpha channel.
- 24-bit colour, 256 colours or mono; character ramps (`standard`, `detailed`, `blocks`, `minimal`) or your own.
- Brightness, contrast, invert, aspect-ratio correction for your font.
- Terminal player (`q` quit, space pause) that fits your terminal; frames are converted in parallel.
- Export to `.ans` / `.txt` (ANSI colour) and to an animated `.gif` rendered with a built-in bitmap font.
- Linux, Windows and macOS. Windows Terminal / modern conhost handle the colour codes.

## Install

### Arch Linux (AUR)

```sh
yay -S gif2ascii          # or: paru -S gif2ascii
yay -S gif2ascii-git      # latest main
```

Each release also attaches a ready-made package, so plain `pacman` works too:

```sh
sudo pacman -U gif2ascii-*.pkg.tar.zst
```

Or build the PKGBUILD from this repository: `cd packaging/arch/gif2ascii-git && makepkg -si`.

### Windows, Linux, macOS

Download the archive for your system from the [Releases](https://github.com/angelmh2012-cloud/gif2ascii/releases) page
and put `gif2ascii` (or `gif2ascii.exe`) somewhere on your `PATH`.

### From source (any platform with Rust)

```sh
cargo install --git https://github.com/angelmh2012-cloud/gif2ascii gif2ascii
```

## Usage

```sh
gif2ascii cat.gif                                   # play in the terminal (q quits, space pauses)
gif2ascii cat.gif -w 60 -o cat.ans                  # ANSI text, frames separated by form feed (0x0C)
gif2ascii cat.gif --frame 0 | less -R               # print a single frame
gif2ascii logo.gif -o logo-ascii.gif --bg transparent --scale 2   # keep transparency in the exported GIF
gif2ascii cat.gif -c blocks --color ansi256 -i      # block characters, 256 colours, inverted
cat cat.gif | gif2ascii - -w 80                     # read from stdin
```

| Option | Meaning |
|--------|---------|
| `-w, --width` / `-H, --height` | Size in characters. Default: terminal size when playing, 80 when exporting. |
| `--aspect` | Character width/height of your font (default `0.5`). |
| `-c, --charset` | `standard`, `detailed`, `blocks`, `minimal`, or your own ramp from dark to light. |
| `--color` | `truecolor` (default), `ansi256`, `mono`. |
| `-i, --invert`, `--brightness`, `--contrast` | Tone controls. |
| `--alpha-threshold` | Cells with average alpha below this (0-255) stay empty. Default 128. |
| `-o, --output` | `.ans`, `.txt` or `.gif`; `-` writes ANSI text to stdout. |
| `--scale`, `--bg`, `--fg` | GIF export: pixel scale, background (`#rrggbb` or `transparent`), text colour for `--color mono`. |
| `--speed` | Playback / export speed multiplier. |
| `--once`, `--frame N` | Play once; only convert one frame. |
| `--completions <shell>` | Print completions for bash, zsh, fish, elvish or powershell. |

Run `gif2ascii --help` for the full list.

### Output formats

- **`.ans` / `.txt`** – text with ANSI colour escapes (`--color mono` gives plain text). With several frames they are
  joined by a form feed character (`0x0C`), so `--frame N` is the easy way to get one frame.
- **`.gif`** – the ASCII drawn again as an animated GIF: each cell is 8×16 px × `--scale`. Transparent cells and the
  background stay transparent with `--bg transparent`.

## Web GUI

The site in [`web/`](web) is published to GitHub Pages by `.github/workflows/pages.yml`. Drop a GIF, tweak the sliders,
preview it with a checkerboard/dark/light background to see transparency, then download `.ans`, `.txt` or a GIF. It also
prints the equivalent CLI command. Nothing is uploaded: the WebAssembly module runs in your browser.

To enable it on your fork: **Settings → Pages → Build and deployment → Source: GitHub Actions**.

Run it locally:

```sh
rustup target add wasm32-unknown-unknown && cargo install wasm-pack
wasm-pack build crates/wasm --release --target web --out-dir ../../web/pkg --out-name gif2ascii
python3 -m http.server -d web 8000     # open http://localhost:8000
```

## Project layout

```
crates/core   gif2ascii-core  decode → convert → ANSI / GIF render (no I/O, also built for wasm)
crates/cli    gif2ascii       the command-line tool (clap, crossterm)
crates/wasm   gif2ascii-wasm  wasm-bindgen bindings used by the web GUI
web/          static GUI (HTML/CSS/JS) deployed to GitHub Pages
packaging/    PKGBUILDs for the AUR
```

Why Rust? It gives native speed on Linux (frames are converted in parallel), a single static-ish binary on Windows,
and the very same core compiles to WebAssembly for the GUI.

## Development

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
```

## Releasing

Tag `vX.Y.Z` and push. The release workflow builds binaries for Linux (x86_64, aarch64), Windows and macOS, an Arch
package, and (optionally) updates the AUR. Bump `version` in `Cargo.toml` first.

## License

MIT, see [LICENSE](LICENSE).
