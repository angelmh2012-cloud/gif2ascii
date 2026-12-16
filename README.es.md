# gif2ascii

Convierte GIFs en **arte ASCII a color**, conservando la **transparencia**. Reprodúcelo en la terminal o expórtalo como
texto ANSI o como GIF re-renderizado. Un único núcleo en Rust alimenta una **CLI** rápida y una **GUI web**
(WebAssembly) que corre completamente en tu navegador.

**GUI web:** <https://angelmh2012-cloud.github.io/gif2ascii/>  ·  [English README](README.md)

## Características

- Decodificación correcta de GIF: desplazamientos de fotograma, transparencia y todos los métodos de disposal.
- Los píxeles transparentes siguen transparentes: no se dibujan caracteres y el GIF exportado puede conservar el alfa.
- Color de 24 bits, 256 colores o mono; rampas de caracteres (`standard`, `detailed`, `blocks`, `minimal`) o la tuya.
- Brillo, contraste, invertir y corrección de proporción para tu fuente.
- Reproductor en terminal (`q` salir, espacio pausa) que se ajusta al tamaño; los fotogramas se convierten en paralelo.
- Exporta a `.ans` / `.txt` (color ANSI) y a `.gif` animado dibujado con una fuente bitmap incluida.
- Linux, Windows y macOS.

## Instalación

### Arch Linux (AUR)

```sh
yay -S gif2ascii          # o: paru -S gif2ascii
yay -S gif2ascii-git      # última versión de main
```

Cada release adjunta además un paquete ya construido, así que con `pacman` también funciona:

```sh
sudo pacman -U gif2ascii-*.pkg.tar.zst
```

O construye el PKGBUILD del repositorio: `cd packaging/arch/gif2ascii-git && makepkg -si`.

### Windows, Linux, macOS

Descarga el archivo de tu sistema desde [Releases](https://github.com/angelmh2012-cloud/gif2ascii/releases) y deja
`gif2ascii` (o `gif2ascii.exe`) en tu `PATH`.

### Desde el código fuente

```sh
cargo install --git https://github.com/angelmh2012-cloud/gif2ascii gif2ascii
```

## Uso

```sh
gif2ascii gato.gif                                  # reproduce en la terminal (q sale, espacio pausa)
gif2ascii gato.gif -w 60 -o gato.ans                # texto ANSI, fotogramas separados por salto de página (0x0C)
gif2ascii gato.gif --frame 0 | less -R              # imprime un solo fotograma
gif2ascii logo.gif -o logo-ascii.gif --bg transparent --scale 2   # conserva la transparencia en el GIF exportado
gif2ascii gato.gif -c blocks --color ansi256 -i     # bloques, 256 colores, invertido
```

Las opciones son las mismas que en el [README en inglés](README.md#usage); `gif2ascii --help` muestra la lista completa.

## GUI web

El sitio de [`web/`](web) se publica en GitHub Pages con `.github/workflows/pages.yml`. Suelta un GIF, ajusta los
controles, previsualiza con fondo de cuadros/oscuro/claro para ver la transparencia y descarga `.ans`, `.txt` o un GIF.
También muestra el comando equivalente de la CLI. No se sube nada: el módulo WebAssembly corre en tu navegador.

Para activarlo en tu repositorio: **Settings → Pages → Build and deployment → Source: GitHub Actions**.

## Licencia

MIT, ver [LICENSE](LICENSE).
