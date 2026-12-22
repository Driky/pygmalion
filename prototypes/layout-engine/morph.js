// Bend one Edge route into another without any snap: both are flattened with their rounded corners, then cut at the
// union of both sets of corner positions (as a share of length), so the first and last frames are exactly the real routes.
function flat(r) { if (r.length < 3) return r; const o = [r[0]]; for (let i = 1; i < r.length - 1; i++) { const a = r[i - 1], b = r[i], c = r[i + 1], l = (u, v) => Math.hypot(u[0] - v[0], u[1] - v[1]) || 1, q = Math.min(8, l(a, b) / 2, l(b, c) / 2), m = u => [b[0] + (u[0] - b[0]) * q / l(u, b), b[1] + (u[1] - b[1]) * q / l(u, b)], s = m(a), e = m(c);
  for (let k = 0; k <= 8; k++) { const t = k / 8; o.push([0, 1].map(j => (1 - t) ** 2 * s[j] + 2 * t * (1 - t) * b[j] + t * t * e[j])); } } o.push(r.at(-1)); return o; }
function shares(p) { const L = [0]; for (let i = 1; i < p.length; i++) L.push(L[i - 1] + Math.hypot(p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1])); return L.map(x => x / (L.at(-1) || 1)); }
function pointAt(p, L, t) { let j = 1; while (j < L.length - 1 && L[j] < t) j++; const f = Math.min(1, Math.max(0, (t - L[j - 1]) / ((L[j] - L[j - 1]) || 1))); return [0, 1].map(k => p[j - 1][k] + (p[j][k] - p[j - 1][k]) * f); }
function pairUp(r1, r2) { const a = flat(r1), b = flat(r2), A = shares(a), B = shares(b), T = [...new Set([...A, ...B])].sort((x, y) => x - y); return [T.map(t => pointAt(a, A, t)), T.map(t => pointAt(b, B, t))]; }
if (typeof module !== 'undefined') module.exports = { flat, shares, pointAt, pairUp };
