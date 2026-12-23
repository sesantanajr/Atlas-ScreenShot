// Generates crates/ui/src/icons_data.rs from the Lucide icon set (ISC license, see THIRD-PARTY-NOTICES.md).
//
//   npm pack lucide-static && tar -xzf lucide-static-*.tgz
//   node tools/generate_icons.mjs package/icons crates/ui/src/icons_data.rs
//
// Every shape is flattened to absolute M/L/C/Z commands so the app needs no SVG parser: only a trivial reader.
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const [dir, out] = process.argv.slice(2);
const ICONS = `
app-window arrow-left arrow-up-right bell blend building-2 camera check chevron-down chevron-left chevron-right chevron-up
circle circle-alert circle-check circle-dashed circle-help clipboard-paste clock copy crop download droplets
ellipsis expand external-link eye-off file-text focus folder-open frame globe grid-3x3 hand heart highlighter history
image images info keyboard languages life-buoy lasso layers lightbulb link list-ordered lock maximize-2 minus monitor moon mosaic mouse-pointer-2
move palette panel-top pencil pencil-line pin pin-off pipette play plus power printer qr-code redo-2 refresh-cw repeat rocket rotate-ccw ruler save scan
scan-text search settings-2 shield shield-check slash sliders-horizontal sparkles square square-dashed square-round-corner
rectangle-ellipsis panel-right log-out bring-to-front send-to-back scan-qr-code
stamp sun sun-moon timer trash-2 triangle-alert type undo-2 volume-2 wand-sparkles x zoom-in zoom-out
`.trim().split(/\s+/);

// Drawn for Atlas, because Lucide has no mosaic: a board of solid blocks. Icons are only strokes, so each block is an
// outline and a line that fills it.
const block = (x, y, size = 4.75, stroke = 1.8) => {
  const [l, t, s] = [x + stroke / 2, y + stroke / 2, size - stroke];
  return `<path d="M${l} ${t}h${s}v${s}h${-s}ZM${l + s / 2} ${t}v${s}"/>`;
};
const board = [...Array(16).keys()].map((i) => [i % 4, i >> 2]).filter(([x, y]) => (x + y) % 2 === 0);
const OWN = { mosaic: board.map(([x, y]) => block(2.5 + x * 4.75, 2.5 + y * 4.75)).join("") };

const num = (v) => {
  const s = (Math.round(v * 1000) / 1000).toString();
  return s === "-0" ? "0" : s;
};

function parsePath(d) {
  const tokens = [];
  const re = /([MmLlHhVvCcSsQqTtAaZz])|(-?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?)/g;
  let m;
  // Arc flags may be written without separators ("a2 2 0 012 2"): read them by hand.
  let cmd = null, args = [];
  const need = { M: 2, L: 2, H: 1, V: 1, C: 6, S: 4, Q: 4, T: 2, A: 7, Z: 0 };
  let i = 0;
  while (i < d.length) {
    const ch = d[i];
    if (/[\s,]/.test(ch)) { i++; continue; }
    if (/[a-zA-Z]/.test(ch)) { cmd = ch; args = []; i++; if (cmd === "Z" || cmd === "z") tokens.push([cmd, []]); continue; }
    const up = cmd.toUpperCase();
    if (up === "A" && (args.length === 3 || args.length === 4)) { args.push(+d[i]); i++; }
    else {
      re.lastIndex = i; m = re.exec(d);
      args.push(parseFloat(m[2])); i = re.lastIndex;
    }
    if (args.length === need[up]) {
      tokens.push([cmd, args]); args = [];
      if (cmd === "M") cmd = "L"; else if (cmd === "m") cmd = "l";
    }
  }
  return tokens;
}

function arcToCubics(x1, y1, rx, ry, phi, fa, fs, x2, y2) {
  if (rx === 0 || ry === 0) return [[x1, y1, x2, y2, x2, y2]];
  const sin = Math.sin((phi * Math.PI) / 180), cos = Math.cos((phi * Math.PI) / 180);
  const dx = (x1 - x2) / 2, dy = (y1 - y2) / 2;
  const xp = cos * dx + sin * dy, yp = -sin * dx + cos * dy;
  rx = Math.abs(rx); ry = Math.abs(ry);
  const l = (xp * xp) / (rx * rx) + (yp * yp) / (ry * ry);
  if (l > 1) { rx *= Math.sqrt(l); ry *= Math.sqrt(l); }
  const sq = Math.max(0, (rx * rx * ry * ry - rx * rx * yp * yp - ry * ry * xp * xp) / (rx * rx * yp * yp + ry * ry * xp * xp));
  const co = (fa === fs ? -1 : 1) * Math.sqrt(sq);
  const cxp = (co * rx * yp) / ry, cyp = (-co * ry * xp) / rx;
  const cx = cos * cxp - sin * cyp + (x1 + x2) / 2, cy = sin * cxp + cos * cyp + (y1 + y2) / 2;
  const ang = (ux, uy, vx, vy) => {
    const a = Math.atan2(ux * vy - uy * vx, ux * vx + uy * vy);
    return a;
  };
  const t1 = ang(1, 0, (xp - cxp) / rx, (yp - cyp) / ry);
  let dt = ang((xp - cxp) / rx, (yp - cyp) / ry, (-xp - cxp) / rx, (-yp - cyp) / ry);
  if (!fs && dt > 0) dt -= 2 * Math.PI;
  if (fs && dt < 0) dt += 2 * Math.PI;
  const n = Math.max(1, Math.ceil(Math.abs(dt) / (Math.PI / 2) - 1e-9));
  const d = dt / n, k = (4 / 3) * Math.tan(d / 4), res = [];
  let a = t1;
  const pt = (c, s) => [cos * rx * c - sin * ry * s + cx, sin * rx * c + cos * ry * s + cy];
  for (let i = 0; i < n; i++) {
    const c1 = Math.cos(a), s1 = Math.sin(a), c2 = Math.cos(a + d), s2 = Math.sin(a + d);
    const p1 = pt(c1 - k * s1, s1 + k * c1), p2 = pt(c2 + k * s2, s2 - k * c2), p = pt(c2, s2);
    res.push([...p1, ...p2, ...p]); a += d;
  }
  return res;
}

function flatten(d) {
  let x = 0, y = 0, sx = 0, sy = 0, px = 0, py = 0, prev = "", o = "";
  const C = (a) => { o += "C" + a.map(num).join(" "); x = a[4]; y = a[5]; };
  for (const [c, a0] of parsePath(d)) {
    const rel = c === c.toLowerCase(), up = c.toUpperCase(), a = a0.slice();
    if (rel && up !== "Z") {
      if (up === "H") a[0] += x; else if (up === "V") a[0] += y;
      else if (up === "A") { a[5] += x; a[6] += y; }
      else for (let i = 0; i < a.length; i += 2) { a[i] += x; a[i + 1] += y; }
    }
    if (up === "M") { x = sx = a[0]; y = sy = a[1]; o += `M${num(x)} ${num(y)}`; }
    else if (up === "L") { x = a[0]; y = a[1]; o += `L${num(x)} ${num(y)}`; }
    else if (up === "H") { x = a[0]; o += `L${num(x)} ${num(y)}`; }
    else if (up === "V") { y = a[0]; o += `L${num(x)} ${num(y)}`; }
    else if (up === "C") { px = a[2]; py = a[3]; C(a); }
    else if (up === "S") {
      const c1 = /[CS]/.test(prev) ? [2 * x - px, 2 * y - py] : [x, y];
      px = a[0]; py = a[1]; C([...c1, ...a]);
    } else if (up === "Q" || up === "T") {
      const q = up === "Q" ? [a[0], a[1]] : /[QT]/.test(prev) ? [2 * x - px, 2 * y - py] : [x, y];
      const e = up === "Q" ? [a[2], a[3]] : a;
      px = q[0]; py = q[1];
      C([x + (2 / 3) * (q[0] - x), y + (2 / 3) * (q[1] - y), e[0] + (2 / 3) * (q[0] - e[0]), e[1] + (2 / 3) * (q[1] - e[1]), ...e]);
    } else if (up === "A") {
      for (const s of arcToCubics(x, y, a[0], a[1], a[2], a[3], a[4], a[5], a[6])) C(s);
    } else if (up === "Z") { o += "Z"; x = sx; y = sy; }
    prev = up;
  }
  return o;
}

function shapes(svg) {
  let o = "";
  const attr = (t, k, def = 0) => { const m = new RegExp(`\\s${k}="([^"]*)"`).exec(t); return m ? m[1] : def; };
  for (const [tag, name] of svg.matchAll(/<(path|circle|ellipse|rect|line|polyline|polygon)\b[^>]*>/g)) {
    const n = (k, def = 0) => parseFloat(attr(tag, k, def));
    if (name === "path") o += flatten(attr(tag, "d"));
    else if (name === "circle" || name === "ellipse") {
      const cx = n("cx"), cy = n("cy"), rx = name === "circle" ? n("r") : n("rx"), ry = name === "circle" ? n("r") : n("ry");
      o += flatten(`M${cx - rx} ${cy}a${rx} ${ry} 0 1 0 ${2 * rx} 0a${rx} ${ry} 0 1 0 ${-2 * rx} 0Z`);
    } else if (name === "rect") {
      const x = n("x"), y = n("y"), w = n("width"), h = n("height");
      const rx = Math.min(parseFloat(attr(tag, "rx", attr(tag, "ry", 0))), w / 2), ry = Math.min(parseFloat(attr(tag, "ry", rx)), h / 2);
      o += rx > 0
        ? flatten(`M${x + rx} ${y}h${w - 2 * rx}a${rx} ${ry} 0 0 1 ${rx} ${ry}v${h - 2 * ry}a${rx} ${ry} 0 0 1 ${-rx} ${ry}h${-(w - 2 * rx)}a${rx} ${ry} 0 0 1 ${-rx} ${-ry}v${-(h - 2 * ry)}a${rx} ${ry} 0 0 1 ${rx} ${-ry}Z`)
        : flatten(`M${x} ${y}h${w}v${h}h${-w}Z`);
    } else if (name === "line") o += `M${n("x1")} ${n("y1")}L${n("x2")} ${n("y2")}`;
    else {
      const p = attr(tag, "points").trim().split(/[\s,]+/).map(Number);
      for (let i = 0; i < p.length; i += 2) o += `${i ? "L" : "M"}${num(p[i])} ${num(p[i + 1])}`;
      if (name === "polygon") o += "Z";
    }
  }
  return o;
}

const missing = ICONS.filter((n) => !OWN[n] && !existsSync(join(dir, `${n}.svg`)));
if (missing.length) { console.error("Missing icons: " + missing.join(", ")); process.exit(1); }
const pascal = (n) => n.split("-").map((p) => p[0].toUpperCase() + p.slice(1)).join("");
let rs = `// @generated by tools/generate_icons.mjs from Lucide (ISC license). Do not edit by hand.\n\n`;
rs += `/// Stroke icons drawn in a 24×24 box.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Icon {\n${ICONS.map((n) => `    ${pascal(n)},`).join("\n")}\n}\n\n`;
rs += `impl Icon {\n    pub const ALL: &'static [Icon] = &[\n${ICONS.map((n) => `        Icon::${pascal(n)},`).join("\n")}\n    ];\n\n`;
rs += `    /// Absolute M/L/C/Z path commands.\n    pub const fn path(self) -> &'static str {\n        match self {\n`;
for (const n of ICONS) rs += `            Icon::${pascal(n)} => "${shapes(OWN[n] ?? readFileSync(join(dir, `${n}.svg`), "utf8"))}",\n`;
rs += `        }\n    }\n}\n`;
writeFileSync(out, rs);
console.log(`${ICONS.length} icons, ${(rs.length / 1024).toFixed(0)} KB`);
