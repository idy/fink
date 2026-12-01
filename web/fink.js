// The share link's format and the series maths, shared by the page and its
// test. Mirrors src/share.rs and src/fourier.rs; both are checked against
// web/fixture.txt.

export const MAX_TERMS = 60;
export const MAX_FREQ = 40;
export const NAME_MAX = 16;

/** Terms `[{k, r, phase}]` from `1+615+173-2+40-42…` (r in tenths, φ in hundredths). */
export function parseTerms(text) {
  const s = String(text ?? "").replace(/ /g, "+");
  const numbers = [];
  let cur = "";
  for (const c of s) {
    if ((c === "+" || c === "-") && cur !== "") {
      numbers.push(cur);
      cur = "";
    }
    if (!/[0-9+-]/.test(c)) return null;
    cur += c;
  }
  if (cur !== "") numbers.push(cur);
  if (numbers.some((n) => !/^[+-]?[0-9]+$/.test(n))) return null;
  if (numbers.length % 3 !== 0 || numbers.length / 3 > MAX_TERMS) return null;
  const terms = [];
  for (let i = 0; i < numbers.length; i += 3) {
    const k = parseInt(numbers[i], 10);
    if (k === 0 || Math.abs(k) > MAX_FREQ) return null;
    const r = parseInt(numbers[i + 1], 10);
    const phase = Math.max(-314, Math.min(314, parseInt(numbers[i + 2], 10)));
    terms.push(r > 0 ? { k, r, phase } : { k, r: 0, phase: 0 });
  }
  return terms;
}

/** The drawing in a query string, read raw so `+` keeps its meaning. */
export function parseQuery(search) {
  const fields = {};
  for (const part of String(search).replace(/^\?/, "").split("&")) {
    const at = part.indexOf("=");
    if (at < 0) continue;
    fields[part.slice(0, at)] = part.slice(at + 1);
  }
  if (fields.v !== "1") return null;
  const terms = parseTerms(fields.z);
  if (!terms || terms.length === 0) return null;
  let name = "";
  try {
    name = decodeURIComponent((fields.n ?? "").replace(/\+/g, "%20"));
  } catch {
    name = "";
  }
  return { name: [...name].slice(0, NAME_MAX).join(""), terms };
}

function tenths(v) {
  return v % 10 === 0 ? String(v / 10) : `${Math.trunc(v / 10)}.${v % 10}`;
}

function hundredths(v) {
  const s = `${Math.trunc(v / 100)}.${String(v % 100).padStart(2, "0")}`;
  return s.replace(/0+$/, "").replace(/\.$/, "");
}

function times(k, v, minus) {
  const sign = k < 0 ? minus : "";
  return Math.abs(k) === 1 ? `${sign}${v}` : `${sign}${Math.abs(k)}${v}`;
}

/** Each non-zero term as `{index, coef, exp}`: `coef` e^`exp`, written with `minus`. */
export function termsText(terms, minus = "-") {
  const out = [];
  terms.forEach((t, i) => {
    if (t.r <= 0) return;
    let exp = times(t.k, "it", minus);
    if (t.phase > 0) exp = `i(${times(t.k, "t", minus)} + ${hundredths(t.phase)})`;
    if (t.phase < 0) exp = `i(${times(t.k, "t", minus)} ${minus} ${hundredths(-t.phase)})`;
    out.push({ index: i + 1, coef: tenths(t.r), exp });
  });
  return out;
}

/** `z(t) = …` as plain text to copy; the same text as src/share.rs. */
export function formula(terms) {
  const body = termsText(terms).map((t) => `${t.coef}e^(${t.exp})`);
  return `z(t) = ${body.length ? body.join(" + ") : "0"}`;
}

/** The chain's joints at `t` with the first `n` terms, y up: the centre, then each tip. */
export function joints(terms, n, t) {
  const pts = [[0, 0]];
  let [x, y] = [0, 0];
  for (const term of terms.slice(0, n)) {
    const a = term.k * t + term.phase / 100;
    x += (term.r / 10) * Math.cos(a);
    y += (term.r / 10) * Math.sin(a);
    pts.push([x, y]);
  }
  return pts;
}

/** The point at `t` with the first `n` terms, y up. */
export function point(terms, n, t) {
  return joints(terms, n, t).at(-1);
}

/** The box the curve and its circles cover over one turn, y up. */
export function bounds(terms, n) {
  const b = { x0: -1, y0: -1, x1: 1, y1: 1 };
  const grow = ([x, y], r) => {
    b.x0 = Math.min(b.x0, x - r);
    b.x1 = Math.max(b.x1, x + r);
    b.y0 = Math.min(b.y0, y - r);
    b.y1 = Math.max(b.y1, y + r);
  };
  for (let i = 0; i < 180; i++) {
    const pts = joints(terms, n, (2 * Math.PI * i) / 180);
    pts.forEach((p, j) => grow(p, j < pts.length - 1 ? terms[j].r / 10 : 0));
  }
  return b;
}
