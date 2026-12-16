import init, { Gif, charset_presets } from "./pkg/gif2ascii.js";

const $ = (id) => document.getElementById(id);
const el = Object.fromEntries(
  ["cols","aspect","brightness","contrast","alpha","charset","custom","invert","monoColor","monoRow","bgColor","fit","size",
   "stage","drop","out","bar","play","scrub","counter","speed","info","export","depth","scope","gscale","gbg","gbgColor",
   "gifDim","cli","banner","file","lang"].map((k) => [k, $(k)])
);

/* ---------- i18n ---------- */
const I18N = {
  es: {
    tagline: "GIF → ASCII a color, con transparencia", navCli: "CLI", secImage: "Imagen", width: "Ancho", chars: "car.",
    aspect: "Proporción del carácter", brightness: "Brillo", contrast: "Contraste", alpha: "Umbral de transparencia",
    secChars: "Caracteres", charset: "Rampa", darkToLight: "de oscuro a claro", invert: "Invertir (fondos claros)",
    secView: "Vista", colorFull: "Color", colorMono: "Mono", monoColor: "Color del texto", stageBg: "Fondo",
    bgChecker: "Cuadros", bgDark: "Oscuro", bgLight: "Claro", bgCustom: "Color", fit: "Ajustar al ancho disponible",
    fontSize: "Tamaño de letra", privacy: "Todo se procesa en tu navegador; el GIF no se sube a ningún servidor.",
    dropTitle: "Suelta un GIF aquí", dropOr: "o elige un archivo", pick: "Elegir GIF…", sample: "Probar con un ejemplo",
    speed: "Velocidad", change: "Cambiar GIF", secExport: "Exportar", depth: "Color", scope: "Fotogramas", scopeAll: "Todos",
    scopeCur: "Solo el actual", copyText: "Copiar texto", ansHint: "Varios fotogramas se separan con un salto de página (0x0C).",
    gifSub: "re-renderizado", gifScale: "Escala", gifBg: "Fondo", gifTransparent: "Transparente", gifSolid: "Color sólido",
    dlGif: "Descargar GIF", cliHint: "El mismo resultado desde la terminal:", copyCmd: "Copiar comando",
    custom: "Personalizada…", pause: "Pausa", play: "Reproducir", frames: "fotogramas", copied: "¡Copiado!", working: "Generando…",
    errNotGif: "Ese archivo no es un GIF.", errWasm: "No se pudo cargar el módulo WebAssembly (¿falta compilar web/pkg?).",
    errTooBig: "La imagen resultante superaría 65535 px: baja el ancho o la escala.",
  },
  en: {
    tagline: "GIF → colour ASCII, with transparency", navCli: "CLI", secImage: "Image", width: "Width", chars: "chars",
    aspect: "Character aspect", brightness: "Brightness", contrast: "Contrast", alpha: "Transparency threshold",
    secChars: "Characters", charset: "Ramp", darkToLight: "dark to light", invert: "Invert (light backgrounds)",
    secView: "View", colorFull: "Colour", colorMono: "Mono", monoColor: "Text colour", stageBg: "Background",
    bgChecker: "Checker", bgDark: "Dark", bgLight: "Light", bgCustom: "Colour", fit: "Fit to available width",
    fontSize: "Font size", privacy: "Everything runs in your browser; the GIF is never uploaded.",
    dropTitle: "Drop a GIF here", dropOr: "or choose a file", pick: "Choose GIF…", sample: "Try an example",
    speed: "Speed", change: "Change GIF", secExport: "Export", depth: "Colour", scope: "Frames", scopeAll: "All",
    scopeCur: "Current only", copyText: "Copy text", ansHint: "Several frames are separated by a form feed (0x0C).",
    gifSub: "re-rendered", gifScale: "Scale", gifBg: "Background", gifTransparent: "Transparent", gifSolid: "Solid colour",
    dlGif: "Download GIF", cliHint: "The same result from the terminal:", copyCmd: "Copy command",
    custom: "Custom…", pause: "Pause", play: "Play", frames: "frames", copied: "Copied!", working: "Working…",
    errNotGif: "That file is not a GIF.", errWasm: "Could not load the WebAssembly module (was web/pkg built?).",
    errTooBig: "The rendered image would exceed 65535 px: lower the width or the scale.",
  },
};
const store = { get: (k) => { try { return localStorage.getItem(k); } catch { return null; } },
                set: (k, v) => { try { localStorage.setItem(k, v); } catch {} } };
let lang = store.get("lang") || ((navigator.language || "es").toLowerCase().startsWith("es") ? "es" : "en");
const t = (k) => I18N[lang][k] ?? I18N.es[k] ?? k;
function applyI18n() {
  document.documentElement.lang = lang;
  document.querySelectorAll("[data-i18n]").forEach((n) => (n.textContent = t(n.dataset.i18n)));
  el.lang.textContent = lang === "es" ? "EN" : "ES";
  const custom = el.charset.querySelector('option[value="__custom"]');
  if (custom) custom.textContent = t("custom");
  setPlayIcon();
}

/* ---------- state ---------- */
const S = { gif: null, ascii: null, frame: 0, playing: !matchMedia("(prefers-reduced-motion: reduce)").matches,
            timer: 0, deb: 0, name: "gif", aspect: 0.5, presets: [] };

const mono = () => document.querySelector('input[name="color"]:checked').value === "mono";
const hexRgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const base = () => S.name.replace(/\.gif$/i, "") || "gif";

function charsetValue() {
  if (el.charset.value === "__custom") return el.custom.value;
  return (S.presets.find(([n]) => n === el.charset.value) || [0, ""])[1];
}
function convOpts() {
  return { cols: +el.cols.value, aspect: +el.aspect.value, charset: charsetValue(), invert: el.invert.checked,
           brightness: +el.brightness.value / 100, contrast: +el.contrast.value, alpha_threshold: +el.alpha.value };
}

/* ---------- banner ---------- */
function showError(msg) { el.banner.textContent = msg; el.banner.hidden = false; }
function clearError() { el.banner.hidden = true; }

/* ---------- layout / preview ---------- */
function charRatio() {
  const c = (charRatio.c ||= document.createElement("canvas").getContext("2d"));
  c.font = `100px ${getComputedStyle(el.out).fontFamily}`;
  return c.measureText("M").width / 100;
}
function layout() {
  if (!S.ascii) return;
  const cw = charRatio();
  let fs;
  if (el.fit.checked) {
    fs = Math.max(3, Math.min(24, (el.stage.clientWidth - 28) / (S.ascii.cols() * cw)));
    el.size.value = fs;
  } else fs = +el.size.value;
  el.size.disabled = el.fit.checked;
  $("o-size").textContent = fs.toFixed(1);
  el.out.style.fontSize = fs + "px";
  el.out.style.lineHeight = (fs * cw) / S.aspect + "px";
}
function paintColors() {
  el.out.style.color = mono() ? el.monoColor.value : "#fff";
  el.monoRow.hidden = !mono();
}
function show(i) {
  S.frame = i;
  el.out.innerHTML = S.ascii.frame_html(i, mono());
  el.scrub.value = i;
  el.counter.textContent = `${i + 1} / ${S.ascii.frame_count()}`;
}
function setPlayIcon() {
  el.play.textContent = S.playing ? "❚❚" : "▶";
  el.play.setAttribute("aria-label", S.playing ? t("pause") : t("play"));
}
function schedule() {
  clearTimeout(S.timer);
  if (!S.playing || !S.ascii || S.ascii.frame_count() < 2) return;
  const wait = Math.max(10, S.ascii.delay_ms(S.frame) / +el.speed.value);
  S.timer = setTimeout(() => {
    show((S.frame + 1) % S.ascii.frame_count());
    schedule();
  }, wait);
}
function setPlaying(p) { S.playing = p; setPlayIcon(); schedule(); }

function convert() {
  if (!S.gif) return;
  try {
    const a = S.gif.convert(JSON.stringify(convOpts()));
    S.ascii?.free();
    S.ascii = a;
    S.aspect = +el.aspect.value;
    clearError();
  } catch (e) { showError(String(e.message || e)); return; }
  const n = S.ascii.frame_count();
  el.scrub.max = n - 1;
  S.frame = Math.min(S.frame, n - 1);
  paintColors();
  layout();
  show(S.frame);
  el.info.textContent = `${S.gif.width()}×${S.gif.height()} px · ${n} ${t("frames")} · ${S.ascii.cols()}×${S.ascii.rows()} ${t("chars")}`;
  updateGifDim();
  updateCli();
  schedule();
}
const requestConvert = () => { clearTimeout(S.deb); S.deb = setTimeout(convert, 40); };

/* ---------- loading ---------- */
async function loadBytes(bytes, name) {
  if (!(bytes[0] === 0x47 && bytes[1] === 0x49 && bytes[2] === 0x46)) throw new Error(t("errNotGif"));
  const g = new Gif(bytes);
  S.gif?.free();
  S.gif = g;
  S.name = name;
  S.frame = 0;
  for (const n of [el.drop]) n.hidden = true;
  for (const n of [el.out, el.bar, el.info, el.export]) n.hidden = false;
  convert();
}
async function loadFile(file) {
  try { await loadBytes(new Uint8Array(await file.arrayBuffer()), file.name); }
  catch (e) { showError(String(e.message || e)); }
}
async function loadSample() {
  try {
    const r = await fetch("sample.gif");
    await loadBytes(new Uint8Array(await r.arrayBuffer()), "sample.gif");
  } catch (e) { showError(String(e.message || e)); }
}
function backToDrop() {
  clearTimeout(S.timer);
  el.drop.hidden = false;
  for (const n of [el.out, el.bar, el.info, el.export]) n.hidden = true;
}

/* ---------- export ---------- */
function download(name, data, type) {
  const url = URL.createObjectURL(new Blob([data], { type }));
  const a = Object.assign(document.createElement("a"), { href: url, download: name });
  document.body.append(a); a.click(); a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 2000);
}
const ansiMode = () => (mono() ? "mono" : el.depth.value);
const ansiFrame = () => (el.scope.value === "current" ? S.frame : -1);
function flash(btn, text) {
  const old = btn.textContent; btn.textContent = text;
  setTimeout(() => (btn.textContent = old), 1200);
}
function gifOpts() {
  return { scale: +el.gscale.value, bg: el.gbg.value === "color" ? hexRgb(el.gbgColor.value) : null,
           fg: mono() ? hexRgb(el.monoColor.value) : null, speed: 10, delay_scale: 1 / +el.speed.value };
}
function gifPx() {
  if (!S.ascii) return [0, 0];
  const s = +el.gscale.value;
  return [S.ascii.cols() * 8 * s, S.ascii.rows() * 16 * s];
}
function updateGifDim() {
  const [w, h] = gifPx();
  const big = w > 65535 || h > 65535;
  el.gifDim.textContent = big ? t("errTooBig") : `${w} × ${h} px`;
  $("dl-gif").disabled = big;
}
function updateCli() {
  const q = (s) => (/^[\w@%+=:,./-]+$/.test(s) ? s : `'${s.replace(/'/g, "'\\''")}'`);
  const o = convOpts();
  const common = ["gif2ascii", q(S.name), "-w", o.cols];
  if (o.aspect !== 0.5) common.push("--aspect", o.aspect);
  if (el.charset.value !== "standard") common.push("-c", el.charset.value === "__custom" ? q(o.charset) : el.charset.value);
  if (o.invert) common.push("-i");
  if (o.brightness !== 0) common.push("--brightness", o.brightness);
  if (o.contrast !== 1) common.push("--contrast", o.contrast);
  if (o.alpha_threshold !== 128) common.push("--alpha-threshold", o.alpha_threshold);
  const color = mono() ? ["--color", "mono"] : el.depth.value === "ansi256" ? ["--color", "ansi256"] : [];
  const ans = [...common, ...color, "-o", q(base() + ".ans")];
  const gif = [...common, ...color, "--scale", el.gscale.value, "--bg", el.gbg.value === "color" ? q(el.gbgColor.value) : "transparent"];
  if (mono()) gif.push("--fg", q(el.monoColor.value));
  gif.push("-o", q(base() + "-ascii.gif"));
  el.cli.textContent = ans.join(" ") + "\n" + gif.join(" ");
  el.cli.style.whiteSpace = "pre-wrap";
}

/* ---------- wiring ---------- */
function bindRange(id, fmt) {
  const out = $("o-" + id);
  const upd = () => (out.textContent = fmt(+el[id].value));
  el[id].addEventListener("input", () => { upd(); requestConvert(); });
  upd();
}
bindRange("cols", (v) => v);
bindRange("aspect", (v) => v.toFixed(2));
bindRange("brightness", (v) => v);
bindRange("contrast", (v) => v.toFixed(2));
bindRange("alpha", (v) => v);
el.size.addEventListener("input", () => { layout(); });
el.fit.addEventListener("change", layout);
el.invert.addEventListener("change", requestConvert);
el.custom.addEventListener("input", requestConvert);
el.charset.addEventListener("change", () => { el.custom.hidden = el.charset.value !== "__custom"; requestConvert(); });
document.querySelectorAll('input[name="color"]').forEach((r) => r.addEventListener("change", () => { paintColors(); if (S.ascii) { show(S.frame); updateCli(); } }));
el.monoColor.addEventListener("input", () => { paintColors(); updateCli(); });
document.querySelectorAll('input[name="bg"]').forEach((r) =>
  r.addEventListener("change", () => {
    const v = document.querySelector('input[name="bg"]:checked').value;
    el.stage.className = "stage " + v;
    el.bgColor.hidden = v !== "custom";
    el.stage.style.background = v === "custom" ? el.bgColor.value : "";
  }));
el.bgColor.addEventListener("input", () => (el.stage.style.background = el.bgColor.value));
el.play.addEventListener("click", () => setPlaying(!S.playing));
el.scrub.addEventListener("input", () => { setPlaying(false); show(+el.scrub.value); });
el.speed.addEventListener("change", () => { schedule(); updateCli(); });
el.depth.addEventListener("change", updateCli);
el.gscale.addEventListener("change", () => { updateGifDim(); updateCli(); });
el.gbg.addEventListener("change", () => { el.gbgColor.hidden = el.gbg.value !== "color"; updateCli(); });
el.gbgColor.addEventListener("input", updateCli);
$("pick").addEventListener("click", () => el.file.click());
$("change").addEventListener("click", backToDrop);
$("sample").addEventListener("click", loadSample);
el.file.addEventListener("change", () => { if (el.file.files[0]) loadFile(el.file.files[0]); el.file.value = ""; });
el.lang.addEventListener("click", () => { lang = lang === "es" ? "en" : "es"; store.set("lang", lang); applyI18n(); if (S.ascii) convert(); });

$("dl-ans").addEventListener("click", () => download(base() + ".ans", S.ascii.to_ansi(ansiMode(), ansiFrame()), "text/plain;charset=utf-8"));
$("dl-txt").addEventListener("click", () => download(base() + ".txt", S.ascii.to_ansi(ansiMode(), ansiFrame()), "text/plain;charset=utf-8"));
$("copy").addEventListener("click", async (e) => {
  try { await navigator.clipboard.writeText(S.ascii.to_ansi("mono", S.frame)); flash(e.currentTarget, t("copied")); }
  catch (err) { showError(String(err.message || err)); }
});
$("copyCli").addEventListener("click", async (e) => {
  try { await navigator.clipboard.writeText(el.cli.textContent); flash(e.currentTarget, t("copied")); }
  catch (err) { showError(String(err.message || err)); }
});
$("dl-gif").addEventListener("click", async (e) => {
  const btn = e.currentTarget, old = btn.textContent;
  btn.disabled = true; btn.textContent = t("working");
  await new Promise((r) => requestAnimationFrame(() => setTimeout(r, 0)));
  try { download(base() + "-ascii.gif", S.ascii.to_gif(JSON.stringify(gifOpts())), "image/gif"); clearError(); }
  catch (err) { showError(String(err.message || err)); }
  btn.textContent = old; btn.disabled = false; updateGifDim();
});

// drag & drop anywhere
for (const ev of ["dragenter", "dragover"]) window.addEventListener(ev, (e) => { e.preventDefault(); el.stage.classList.add("drag"); });
for (const ev of ["dragleave", "drop"]) window.addEventListener(ev, (e) => { e.preventDefault(); if (ev === "drop" || !e.relatedTarget) el.stage.classList.remove("drag"); });
window.addEventListener("drop", (e) => { const f = e.dataTransfer?.files?.[0]; if (f) loadFile(f); });

// keyboard
window.addEventListener("keydown", (e) => {
  if (!S.ascii || e.target.closest("input,select,textarea,button")) return;
  if (e.key === " ") { e.preventDefault(); setPlaying(!S.playing); }
  else if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
    setPlaying(false);
    const n = S.ascii.frame_count();
    show((S.frame + (e.key === "ArrowRight" ? 1 : n - 1)) % n);
  }
});
new ResizeObserver(() => layout()).observe(el.stage);

/* ---------- start ---------- */
try {
  await init();
  S.presets = JSON.parse(charset_presets());
  el.charset.replaceChildren(
    ...S.presets.map(([n, r]) => Object.assign(document.createElement("option"), { value: n, textContent: `${n}  ${r.length > 14 ? r.slice(0, 14) + "…" : r}` })),
    Object.assign(document.createElement("option"), { value: "__custom" })
  );
  applyI18n();
  setPlayIcon();
} catch (e) {
  applyI18n();
  showError(t("errWasm") + " " + (e.message || e));
}
