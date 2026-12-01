import { DEMO } from "./demo.js";
import { bounds, formula, joints, parseQuery, point, termsText } from "./fink.js";

const zh = !(navigator.language || "zh").toLowerCase().startsWith("en");
const T = zh
  ? {
      shared: "在 R36S 掌机上用「一笔成式」画出的曲线。每个圆按自己的频率转动，链尾的笔尖画出 z(t)。",
      demo: "这是示例心形。用「一笔成式」分享作品，扫码即可在这里回放。",
      terms: "项数",
      pause: "暂停",
      play: "播放",
      copy: "复制公式",
      copied: "已复制",
      failed: "复制失败，请长按公式手动复制",
      demoName: "心",
      footer: '在 <a href="https://gizlet.io/github.com/idy/fink">Gizlet Store</a> 获取「一笔成式」。源代码：<a href="https://github.com/idy/fink">github.com/idy/fink</a>',
    }
  : {
      shared: "A curve drawn in fInk on an R36S handheld. Each circle turns at its own speed; the last tip draws z(t).",
      demo: "This is a sample heart. Share a drawing from fInk and scan its code to replay it here.",
      terms: "Terms",
      pause: "Pause",
      play: "Play",
      copy: "Copy formula",
      copied: "Copied",
      failed: "Copying failed; press and hold the formula to copy it",
      demoName: "Heart",
      footer: 'Get fInk from the <a href="https://gizlet.io/github.com/idy/fink">Gizlet Store</a>. Source: <a href="https://github.com/idy/fink">github.com/idy/fink</a>',
    };
if (!zh) document.documentElement.lang = "en";

const shared = parseQuery(location.search);
const drawing = shared ?? { ...parseQuery(DEMO), name: T.demoName };
const terms = drawing.terms;
let n = terms.length;
let t = 0;
let playing = !matchMedia("(prefers-reduced-motion: reduce)").matches;

const $ = (id) => document.getElementById(id);
$("name").textContent = drawing.name || "fInk";
document.title = `${drawing.name || "fInk"} · fInk`;
$("note").textContent = shared ? T.shared : T.demo;
$("termsLabel").textContent = T.terms;
$("copy").textContent = T.copy;
$("footer").innerHTML = T.footer;
const slider = $("terms");
slider.max = String(terms.length);
slider.value = String(n);

function renderFormula() {
  $("termsValue").textContent = String(n);
  const box = $("zTerms");
  box.replaceChildren();
  const parts = termsText(terms.slice(0, n), "−");
  if (!parts.length) box.textContent = "0";
  parts.forEach((p, i) => {
    if (i > 0) box.append(" + ");
    const el = document.createElement("i");
    const sup = document.createElement("sup");
    sup.textContent = p.exp;
    el.append(`${p.coef}e`, sup);
    if (p.index === n) el.className = "new";
    box.append(el);
  });
}

async function copy(value) {
  try {
    await navigator.clipboard.writeText(value);
  } catch {
    const area = document.createElement("textarea");
    area.value = value;
    area.setAttribute("readonly", "");
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.append(area);
    area.select();
    const ok = document.execCommand("copy");
    area.remove();
    if (!ok) {
      $("copied").textContent = T.failed;
      return;
    }
  }
  $("copied").textContent = T.copied;
  setTimeout(() => ($("copied").textContent = ""), 1800);
}

$("copy").addEventListener("click", () => copy(formula(terms.slice(0, n))));
slider.addEventListener("input", () => {
  n = Number(slider.value);
  renderFormula();
});
const play = $("play");
play.textContent = playing ? T.pause : T.play;
play.addEventListener("click", () => {
  playing = !playing;
  play.textContent = playing ? T.pause : T.play;
});

// The same arrangement as the handheld (src/plot.rs): the largest scale that
// keeps the curve and every circle on the canvas.
function layout(b, w, h) {
  const pad = 10;
  const s = Math.min((w - 2 * pad) / (b.x1 - b.x0), (h - 2 * pad) / (b.y1 - b.y0));
  return { s, cx: w / 2 - ((b.x0 + b.x1) / 2) * s, cy: h / 2 + ((b.y0 + b.y1) / 2) * s };
}

const canvas = $("machine");
const ctx = canvas.getContext("2d");
let cache = { n: -1 };

function frame(now, last) {
  const dt = Math.min(0.1, (now - last) / 1000) || 0;
  if (playing) t = (t + (2 * Math.PI * dt) / 10) % (2 * Math.PI);
  const dpr = window.devicePixelRatio || 1;
  const w = canvas.clientWidth;
  const h = canvas.clientHeight;
  if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
    canvas.width = Math.round(w * dpr);
    canvas.height = Math.round(h * dpr);
    cache.n = -1;
  }
  if (cache.n !== n) {
    const curve = [];
    for (let i = 0; i < 400; i++) curve.push(point(terms, n, (2 * Math.PI * i) / 400));
    cache = { n, l: layout(bounds(terms, n), w, h), curve };
  }
  const { l, curve } = cache;
  const to = ([x, y]) => [l.cx + x * l.s, l.cy - y * l.s];
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.fillStyle = "#fbf7ef";
  ctx.fillRect(0, 0, w, h);

  const pts = curve.map(to);
  const xs = pts.map((p) => p[0]);
  const ys = pts.map((p) => p[1]);
  const [x0, x1, y0, y1] = [Math.min(...xs) - 10, Math.max(...xs) + 10, Math.min(...ys) - 10, Math.max(...ys) + 10];
  ctx.strokeStyle = "#e6dccb";
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let x = l.cx - Math.floor((l.cx - x0) / 16) * 16; x <= x1; x += 16) ctx.moveTo(x, y0), ctx.lineTo(x, y1);
  for (let y = l.cy - Math.floor((l.cy - y0) / 16) * 16; y <= y1; y += 16) ctx.moveTo(x0, y), ctx.lineTo(x1, y);
  ctx.stroke();

  const chain = joints(terms, n, t).map(to);
  ctx.strokeStyle = "#2d5b8a";
  ctx.lineWidth = 1;
  for (let i = 0; i < chain.length - 1; i++) {
    ctx.globalAlpha = 0.85 - (0.55 * i) / Math.max(1, chain.length - 2);
    ctx.beginPath();
    ctx.arc(chain[i][0], chain[i][1], (terms[i].r / 10) * l.s, 0, 2 * Math.PI);
    ctx.stroke();
  }
  ctx.globalAlpha = 1;

  ctx.lineJoin = ctx.lineCap = "round";
  ctx.strokeStyle = "#c7402d";
  ctx.lineWidth = 2.6;
  ctx.beginPath();
  pts.forEach((p, i) => (i ? ctx.lineTo(...p) : ctx.moveTo(...p)));
  ctx.closePath();
  ctx.stroke();

  ctx.strokeStyle = "#2d5b8a";
  ctx.lineWidth = 1.6;
  ctx.beginPath();
  chain.forEach((p, i) => (i ? ctx.lineTo(...p) : ctx.moveTo(...p)));
  ctx.stroke();
  const pen = chain.at(-1);
  for (const [p, c, rad] of [[chain[0], "#2d5b8a", 2.5], [pen, "#c7402d", 4]]) {
    ctx.fillStyle = c;
    ctx.beginPath();
    ctx.arc(p[0], p[1], rad, 0, 2 * Math.PI);
    ctx.fill();
  }
  requestAnimationFrame((next) => frame(next, now));
}

renderFormula();
requestAnimationFrame((now) => frame(now, now));
