// PROTOTYPE, throwaway. Make room, second version: fits any change into an Arrangement without changing the order of Nodes.
// Keep still is the same code with a shift limit of 0. The layout engine is only asked to draw Edges.
(function (root) {
const GAP = 36, PAD = 28, TITLE = 20;
const copy = o => { const r = {}; for (const k in o) r[k] = o[k].slice(); return r; };
const RULES = { crossing: 400, through: 600, bend: 20, back: 220, shift: .5, each: 20, grow: .25, limit: 'auto' /* the size of what arrives, plus one gap */, finalists: 8 };

function makeRoom(call, rules) {
  const R = { ...RULES, ...rules };

  // ---- the tree of Containers
  function tree(g) {
    const by = new Map(g.nodes.map(n => [n.id, n])), kids = new Map([[undefined, []]]);
    for (const n of g.nodes) if (n.container) kids.set(n.id, []);
    for (const n of g.nodes) kids.get(n.parent ?? undefined).push(n.id);
    const up = id => { const o = []; while (id) { o.push(id); id = by.get(id)?.parent; } return o; };
    const all = id => [id, ...(kids.get(id) || []).flatMap(all)];
    return { by, kids, up, all, top: id => PAD + (by.get(id).label ? TITLE : 0) };
  }

  // ---- the solver: `subject` goes to `spot`, everything else gives way by the least it can
  // Every rule is "u + c <= v" on one axis. What was pushed forwards pushes on forwards, and the same backwards.
  // `sep(j, r)` says on which axis and side sibling j gives way to the subject.
  function solve(t, boxes, subject, spot, fixed, sep, limit) {
    const own = new Set(t.all(subject)), was = boxes[subject], out = copy(boxes);
    if (was) for (const i of own) if (i !== subject && out[i]) { out[i][0] += spot[0] - was[0]; out[i][1] += spot[1] - was[1]; }
    out[subject] = spot.slice();
    const ids = Object.keys(out), others = ids.filter(i => !own.has(i)), leaves = others.filter(i => !t.by.get(i).container);
    const P = t.by.get(subject).parent, gapOf = (a, b, k) => b[k] - a[k] - a[k + 2];
    const lo = [{}, {}], hi = [{}, {}], dl = [{}, {}], dh = [{}, {}], old = boxes;
    for (const k of [0, 1]) for (const i of ids) { lo[k][i] = out[i][k]; hi[k][i] = out[i][k] + out[i][k + 2]; dl[k][i] = dh[k][i] = 0; }
    let bad = false;
    const leafy = i => !t.by.get(i).container;
    const push = (k, i, side, e) => { // side: 'l', 'h' of a Container, or both for a Node
      if (own.has(i) || fixed.has(i)) return bad = true;
      const s = Math.sign(e);
      for (const [v, d, w] of [[lo, dl, 'l'], [hi, dh, 'h']]) if (leafy(i) || w === side) { if (d[k][i] * s < 0) return bad = true; v[k][i] += e; d[k][i] += e; }
    };
    // u is the far edge of a, v the near edge of b
    const rule = (k, ua, sa, vb, sb, c, half) => {
      const val = (i, s) => half ? (lo[k][i] + hi[k][i]) / 2 : (s === 'l' ? lo : hi)[k][i], e = val(ua, sa) + c - val(vb, sb);
      if (e <= .01) return false; const mv = (i, s) => own.has(i) ? 0 : (s === 'l' ? dl : dh)[k][i];
      const a = mv(ua, sa), b = mv(vb, sb);
      if (own.has(ua) || a > 0) push(k, vb, sb, e); else if (own.has(vb) || b < 0) push(k, ua, sa, -e); else push(k, vb, sb, e);
      return true;
    };
    // order of Nodes on each axis, as groups of equal centre
    const order = [0, 1].map(k => { const c = i => old[i][k] + old[i][k + 2] / 2, s = [...leaves].sort((a, b) => c(a) - c(b)), gs = []; for (const i of s) { const g = gs.at(-1); if (g && c(i) - c(g[0]) < 1) g.push(i); else gs.push([i]); } return gs; });
    const active = [], seen = new Set(), add = (a, b, k, c) => { const id = a + '|' + b + '|' + k; if (!seen.has(id)) { seen.add(id); active.push([a, b, k, c]); return true; } return false; };
    const box = i => [lo[0][i], lo[1][i], hi[0][i] - lo[0][i], hi[1][i] - lo[1][i]];
    const pairs = []; for (const [p, ks] of t.kids) { const v = ks.filter(i => out[i]); for (let i = 0; i < v.length; i++) for (let j = i + 1; j < v.length; j++) pairs.push([v[i], v[j]]); }
    for (let round = 0; round < 60 && !bad; round++) {
      let again = false;
      for (let it = 0; it < 80 && !bad; it++) { let ch = false;
        for (const [a, b, k, c] of active) if (rule(k, a, 'h', b, 'l', c)) ch = true;
        for (const k of [0, 1]) {
          const gs = order[k]; for (let q = 1; q < gs.length && !bad; q++) for (const a of gs[q - 1]) for (const b of gs[q]) if (rule(k, a, 'l', b, 'l', 0, true)) ch = true;
          for (const [p, ks] of t.kids) if (p && out[p]) { const o = old[p];
            if (o && !own.has(p)) { // a pushed Container keeps its size and takes its contents along
              if (hi[k][p] - lo[k][p] < o[k + 2] - .01) { const e = o[k + 2] - hi[k][p] + lo[k][p]; if (dl[k][p] > 0) push(k, p, 'h', e); else push(k, p, 'l', -e); ch = true; }
              for (const c of ks) if (out[c] && !own.has(c)) { const up = Math.max(0, dl[k][p]), dn = Math.min(0, dh[k][p]);
                if (up && dl[k][c] < up - .01) { const e = up - dl[k][c]; push(k, c, 'l', e); ch = true; }
                if (dn && dh[k][c] > dn + .01) { const e = dn - dh[k][c]; push(k, c, 'h', e); ch = true; } } }
            for (const c of ks) if (out[c] && !own.has(p)) { const q = own.has(c) ? null : old[c], a = k ? t.top(p) : PAD;
              const sl = q && o ? Math.min(a, q[k] - o[k]) : a, sh = q && o ? Math.min(PAD, o[k] + o[k + 2] - q[k] - q[k + 2]) : PAD;
              if (rule(k, p, 'l', c, 'l', sl)) ch = true; if (rule(k, c, 'h', p, 'h', sh)) ch = true; } }
        }
        if (!ch) break; if (it === 79) bad = true; }
      if (bad) break;
      for (const [a, b] of pairs) { const A = box(a), B = box(b), as = own.has(a) && a === subject, bs = own.has(b) && b === subject; if (own.has(a) && own.has(b)) continue;
        const near = Math.max(gapOf(A, B, 0), gapOf(B, A, 0)), ne2 = Math.max(gapOf(A, B, 1), gapOf(B, A, 1));
        if (as || bs) { const j = as ? b : a, s = sep(j, as ? B : A); if (Math.max(near, ne2) >= s.c - .5) continue; if (add(...(s.after ? [subject, j] : [j, subject]), s.k, s.c)) again = true; continue; }
        const oa = old[a], ob = old[b], g = [0, 1].map(k => Math.max(gapOf(oa, ob, k), gapOf(ob, oa, k))), k = g[0] >= g[1] ? 0 : 1, c = Math.min(GAP, g[k]);
        if (Math.max(near, ne2) >= Math.min(GAP, Math.max(g[0], g[1])) - .5) continue;
        if (add(...(gapOf(oa, ob, k) >= gapOf(ob, oa, k) ? [a, b] : [b, a]), k, c)) again = true; }
      if (!again) break; if (round === 59) bad = true;
    }
    if (bad) return null;
    let max = 0, n = 0, grown = 0; for (const i of others) { out[i] = box(i); const d = Math.hypot(dl[0][i], dl[1][i]); if (leafy(i)) { if (d > .5) n++; max = Math.max(max, d); } else grown += out[i][2] - old[i][2] + out[i][3] - old[i][3]; }
    if (max > limit + .5) return null;
    return { boxes: out, max, n, grown };
  }

  // ---- routes: an Edge that is already drawn is stretched, and only redrawn if that does not work
  const segHit = (p, q, r, m) => { if (Math.max(p[0], q[0]) <= r[0] - m || Math.min(p[0], q[0]) >= r[0] + r[2] + m || Math.max(p[1], q[1]) <= r[1] - m || Math.min(p[1], q[1]) >= r[1] + r[3] + m) return false; if (p[0] === q[0] || p[1] === q[1]) return true;
    let a = 0, b = 1; for (const k of [0, 1]) { const d = q[k] - p[k]; if (!d) continue; const u = (r[k] - m - p[k]) / d, v = (r[k] + r[k + 2] + m - p[k]) / d; a = Math.max(a, Math.min(u, v)); b = Math.min(b, Math.max(u, v)); } return a < b; };
  const crosses = (a, b) => { const o = (p, q, r) => (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]); let n = 0;
    for (let i = 1; i < a.length; i++) for (let j = 1; j < b.length; j++) { const p = a[i - 1], q = a[i], r = b[j - 1], s = b[j]; if (Math.max(p[0], q[0]) < Math.min(r[0], s[0]) || Math.max(r[0], s[0]) < Math.min(p[0], q[0]) || Math.max(p[1], q[1]) < Math.min(r[1], s[1]) || Math.max(r[1], s[1]) < Math.min(p[1], q[1])) continue;
      if (o(p, q, r) * o(p, q, s) < -1e-6 && o(r, s, p) * o(r, s, q) < -1e-6) n++; } return n; };
  const length = r => { let l = 0; for (let i = 1; i < r.length; i++) l += Math.hypot(r[i][0] - r[i - 1][0], r[i][1] - r[i - 1][1]); return l; };
  function through(t, g, boxes, e, r, m = 3) { const skip = new Set([...t.up(e.s), ...t.up(e.t)]); let n = 0; for (const x of g.nodes) if (!x.container && !skip.has(x.id) && boxes[x.id]) for (let i = 1; i < r.length; i++) if (segHit(r[i - 1], r[i], boxes[x.id], m)) { n++; break; } return n; }
  function stretch(t, g, oldB, boxes, e, r, others, quick) {
    const same = (a, b) => Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]) + Math.abs(a[2] - b[2]) + Math.abs(a[3] - b[3]) < .5;
    const sa = oldB[e.s], sb = boxes[e.s], ta = oldB[e.t], tb = boxes[e.t]; if (!sa || !ta) return null;
    const map = (p, a, b) => [0, 1].map(k => Math.abs(p[k] - a[k]) < 1 ? b[k] + p[k] - a[k] : Math.abs(p[k] - a[k] - a[k + 2]) < 1 ? b[k] + b[k + 2] + p[k] - a[k] - a[k + 2] : a[k + 2] === b[k + 2] ? p[k] + b[k] - a[k] : b[k] + (p[k] - a[k]) / a[k + 2] * b[k + 2]);
    const S = map(r[0], sa, sb), T = map(r.at(-1), ta, tb), n = r.length;
    if (same(sa, sb) && same(ta, tb)) return through(t, g, boxes, e, r) ? null : r;
    if (n === 2) { const straight = r[0][0] === r[1][0] || r[0][1] === r[1][1]; const q = [S, T]; if (straight && Math.min(Math.abs(S[0] - T[0]), Math.abs(S[1] - T[1])) > .5) { // same line still possible: slide the port along the side
          const k = r[0][0] === r[1][0] ? 0 : 1, a = Math.max(sb[k], tb[k]) + 8, b = Math.min(sb[k] + sb[k + 2], tb[k] + tb[k + 2]) - 8; if (a > b) return null; S[k] = T[k] = Math.min(b, Math.max(a, S[k])); }
      const j = 1 - (Math.abs(r[0][0] - r[1][0]) > Math.abs(r[0][1] - r[1][1]) ? 1 : 0); if ((q[1][j] - q[0][j]) * (r[1][j] - r[0][j]) <= 0 || length(q) < 14) return null; return through(t, g, boxes, e, q) ? null : q; }
    const ds = [S[0] - r[0][0], S[1] - r[0][1]], dt = [T[0] - r[n - 1][0], T[1] - r[n - 1][1]];
    // runs of points that share a coordinate move together, so corners stay square
    const runs = [0, 1].map(k => { const o = [[0]]; for (let i = 1; i < n; i++) if (Math.abs(r[i][k] - r[i - 1][k]) < .3) o.at(-1).push(i); else o.push([i]); return o; });
    const free = []; const D = [0, 1].map(k => runs[k].map((run, i) => { if (run[0] === 0 && run.at(-1) === n - 1) return Math.abs(ds[k] - dt[k]) > .5 ? NaN : ds[k]; if (run[0] === 0) return ds[k]; if (run.at(-1) === n - 1) return dt[k]; free.push([k, i, run[0] / (n - 1)]); return 0; }));
    if (D.flat().some(Number.isNaN)) return null;
    const build = () => { const q = r.map(p => p.slice()); for (const k of [0, 1]) runs[k].forEach((run, i) => run.forEach(j => q[j][k] += D[k][i])); q[0] = S; q[n - 1] = T; return q; };
    let best = null; const opts = free.map(([k, i, f]) => { const o = [...new Set([f < .5 ? ds[k] : dt[k], f < .5 ? dt[k] : ds[k], 0, (ds[k] + dt[k]) / 2].map(x => Math.round(x * 2) / 2))]; return quick || free.length > 3 ? o.slice(0, 1) : o; });
    const rec = i => { if (i < free.length) { for (const o of opts[i]) { D[free[i][0]][free[i][1]] = o; rec(i + 1); } return; }
      const q = build(); for (const [a, b] of [[0, 1], [n - 1, n - 2]]) { const k = Math.abs(r[b][0] - r[a][0]) > Math.abs(r[b][1] - r[a][1]) ? 0 : 1; if ((q[b][k] - q[a][k]) * Math.sign(r[b][k] - r[a][k]) < 7) return; }
      if (through(t, g, boxes, e, q)) return; let c = length(q); for (const x of others) c += R.crossing * crosses(q, x); if (!best || c < best.c) best = { c, q }; };
    rec(0); return best && best.q;
  }
  // drop repeated points and points on a straight run: TALA refuses them
  const clean = r => { const o = []; for (const p of r) { const a = o.at(-1); if (a && Math.abs(a[0] - p[0]) + Math.abs(a[1] - p[1]) < .1) { continue; } const b = o.at(-2); if (b && Math.abs((a[0] - b[0]) * (p[1] - a[1]) - (a[1] - b[1]) * (p[0] - a[0])) < .5 && (a[0] - b[0]) * (p[0] - a[0]) + (a[1] - b[1]) * (p[1] - a[1]) >= 0) o.pop(); o.push(p); } if (o.length < 2) return r; o[o.length - 1] = r.at(-1); return o; };
  const mid = r => [r[0] + r[2] / 2, r[1] + r[3] / 2];
  // a quick guess of a new Edge, only to compare spots: the engine draws the real one
  function sketch(a, b) { const h = Math.max(b[0] - a[0] - a[2], a[0] - b[0] - b[2]), v = Math.max(b[1] - a[1] - a[3], a[1] - b[1] - b[3]), k = h >= 32 || h > v ? 0 : 1, j = 1 - k, f = mid(b)[k] >= mid(a)[k], p = [], q = [];
    p[k] = f ? a[k] + a[k + 2] : a[k]; q[k] = f ? b[k] : b[k] + b[k + 2]; p[j] = mid(a)[j]; q[j] = mid(b)[j]; const lo = Math.max(a[j], b[j]) + 8, hi = Math.min(a[j] + a[j + 2], b[j] + b[j + 2]) - 8; if (lo <= hi) { p[j] = q[j] = Math.min(hi, Math.max(lo, a[j + 2] < b[j + 2] ? p[j] : q[j])); return [p, q]; }
    const m = (p[k] + q[k]) / 2, u = p.slice(), w = q.slice(); u[k] = w[k] = m; return [p, u, w, q]; }
  function labelAt(r, was, now, l) { // keep a label at the same share of the same stretch
    const c = mid(l); let best = [1e9]; for (let i = 1; i < was.length; i++) { const a = was[i - 1], b = was[i], d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, f = Math.min(1, Math.max(0, ((c[0] - a[0]) * (b[0] - a[0]) + (c[1] - a[1]) * (b[1] - a[1])) / d / d)), p = [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f], z = Math.hypot(p[0] - c[0], p[1] - c[1]); if (z < best[0]) best = [z, i, f, c[0] - p[0], c[1] - p[1]]; }
    const [, i, f, x, y] = best, a = now[i - 1], b = now[i]; return [a[0] + (b[0] - a[0]) * f + x - l[2] / 2, a[1] + (b[1] - a[1]) * f + y - l[3] / 2, l[2], l[3]]; }

  function routes(t, g, prev, boxes, quick) {
    const out = {}, labels = {}, redraw = [], byE = new Map(g.edges.map(e => [e.id, e]));
    const es = g.edges.filter(e => prev.out.routes[e.id] && prev.g.edges.some(x => x.id === e.id && x.s === e.s && x.t === e.t));
    for (const e of es) { const r = prev.out.routes[e.id], q = stretch(t, g, prev.out.boxes, boxes, e, r, quick ? [] : Object.values(out), quick); if (!q) continue;
      const l = prev.out.labels[e.id]; if (l) { const c = q === r ? l : labelAt(r, r, q, l); if (g.nodes.some(n => !n.container && boxes[n.id] && over(c, boxes[n.id], -1))) continue; labels[e.id] = c; } out[e.id] = q === r ? r : clean(q); }
    for (const e of g.edges) if (!out[e.id]) redraw.push(e);
    return { out, labels, redraw };
  }
  const over = (a, b, m) => a[0] < b[0] + b[2] + m && b[0] < a[0] + a[2] + m && a[1] < b[1] + b[3] + m && b[1] < a[1] + a[3] + m;
  // Lower is better. Everything is counted in px of Edge.
  function judge(cx, t, g, boxes, rs) { const M = cx.dir === 'down' ? 1 : 0; let c = 0; const v = g.edges.map(e => rs[e.id]); const d = { x: 0, th: 0, len: 0, bends: 0, back: 0 };
    g.edges.forEach((e, i) => { const r = v[i]; if (!r) { c += 2000; return; } d.len += length(r); for (let j = 1; j < r.length; j++) { const w = Math.abs(r[j][0] - r[j - 1][0]), h = Math.abs(r[j][1] - r[j - 1][1]); if (Math.min(w, h) > 1 && w + h > 100) c += R.crossing; } /* TALA sometimes falls back to a long slanted line */ d.bends += r.length - 2; d.th += through(t, g, boxes, e, r, 0); if (cx.flow) { const a = boxes[e.s], b = boxes[e.t]; if (!t.up(e.t).includes(e.s) && !t.up(e.s).includes(e.t) && mid(b)[M] < mid(a)[M] + 10) d.back++; } for (let j = i + 1; j < v.length; j++) if (v[j]) d.x += crosses(r, v[j]); });
    d.cost = c + d.len + R.crossing * d.x + R.through * d.th + R.bend * d.bends + R.back * d.back; return d; }
  function guess(cx, t, g, prev, boxes) { const q = routes(t, g, prev, boxes, true); for (const e of q.redraw) q.out[e.id] = boxes[e.s] && boxes[e.t] ? sketch(boxes[e.s], boxes[e.t]) : undefined; const g2 = { ...g, edges: g.edges.filter(e => q.out[e.id]) }; return judge(cx, t, g2, boxes, q.out).cost; }
  function draw(cx, t, g, prev, boxes) { const q = routes(t, g, prev, boxes, false);
    const r = call({ engine: cx.engine, mode: 'place', dir: cx.dir, seeds: [1], nodes: cx.engine === 'shoal' ? g.nodes.map(n => n.container ? { ...n, label: '' } : n) : g.nodes, /* else the adapter grows Shoal's Containers */ edges: g.edges, prev: { nodes: g.nodes, edges: g.edges, out: { boxes, routes: q.out, labels: q.labels, ranks: {}, note: '' } }, pins: {} }); if (r.error) throw Error(r.error);
    return { g, out: { ...r.out, raw: null, boxes }, m: r.metrics, redrawn: q.redraw.length }; }

  const price = s => R.shift * s.max + R.each * s.n + R.grow * s.grown;
  // ---- where a new or arriving Node can go
  function spots(cx, t, g, boxes, id, size, fixed, limit, hint) {
    const M = cx.dir === 'down' ? 1 : 0, own = new Set(t.all(id)), P = t.by.get(id).parent, home = P && boxes[P], sib = t.kids.get(P).filter(i => boxes[i] && !own.has(i)).map(i => boxes[i]);
    const links = g.edges.flatMap(e => own.has(e.s) && !own.has(e.t) && boxes[e.t] ? [[boxes[e.t], 1, e]] : own.has(e.t) && !own.has(e.s) && boxes[e.s] ? [[boxes[e.s], 0, e]] : []);
    const need = (e, k) => Math.max(GAP, e.label && k === 0 ? e.label.length * 6.6 + 40 : 0);
    const inner = k => home ? [home[k] + (k ? t.top(P) : PAD), home[k] + home[k + 2] - PAD - size[k]] : [-Infinity, Infinity];
    const line = k => { const v = [], [a, b] = inner(k), put = x => { x = Math.max(a, home ? Math.min(x, Math.max(b, a) + size[k] + GAP) : x); if (Number.isFinite(x) && !v.some(y => Math.abs(y - x) < 3)) v.push(x); };
      if (hint) put(hint[k]);
      const pre = links.filter(l => !l[1]), post = links.filter(l => l[1]);
      if (pre.length && post.length) { const u = Math.max(...pre.map(l => l[0][k] + l[0][k + 2])), w = Math.min(...post.map(l => l[0][k])); put((u + w - size[k]) / 2); }
      for (const [r, , e] of links) { put(r[k] + r[k + 2] / 2 - size[k] / 2); put(r[k] + r[k + 2] + need(e, k)); put(r[k] - size[k] - need(e, k)); }
      if (links.length) put(links.reduce((s, l) => s + mid(l[0])[k], 0) / links.length - size[k] / 2);
      const o = [...sib].sort((p, q) => p[k] - q[k]); for (const r of o) { put(r[k] + r[k + 2] / 2 - size[k] / 2); put(r[k] - size[k] - GAP); put(r[k] + r[k + 2] + GAP); }
      if (home) { put(a); put(b); } if (!v.length) put(0); return v; };
    const res = [], xs = line(0), ys = line(1), clear = (a, b) => Math.max(b[0] - a[0] - a[2], a[0] - b[0] - b[2], b[1] - a[1] - a[3], a[1] - b[1] - b[3]);
    const lk = new Map(); for (const [r, o, e] of links) { const other = own.has(e.s) ? e.t : e.s; for (const j of t.up(other)) if (t.by.get(j).parent === P) lk.set(j, [o, e]); }
    const rough = s => { let c = 0; for (const [r, o] of links) { const m = mid(s), q = mid(r); c += Math.abs(m[0] - q[0]) + Math.abs(m[1] - q[1]); if (cx.flow && (o ? q[M] - m[M] : m[M] - q[M]) < 10) c += R.back; } if (!links.length && sib.length) c = Math.min(...sib.map(r => Math.hypot(mid(r)[0] - mid(s)[0], mid(r)[1] - mid(s)[1]))); for (const r of sib) if (clear(s, r) < GAP - .5) c += 40; return c; };
    let list = []; for (const x of xs) for (const y of ys) list.push([x, y, ...size]); list = list.map(s => [rough(s), s]).sort((a, b) => a[0] - b[0]).slice(0, 170).map(x => x[1]);
    if (!home && sib.length) { const e = k => [Math.min(...sib.map(r => r[k])) - GAP - size[k], Math.max(...sib.map(r => r[k] + r[k + 2])) + GAP]; for (const x of e(0)) list.push([x, ys[0], ...size]); for (const y of e(1)) list.push([xs[0], y, ...size]); } // outside everything there is always a place
    for (const s of list) { const tight = sib.some(r => clear(s, r) < GAP - .5);
      for (const k of tight ? (limit ? [0, 1] : []) : [M]) for (const swap of tight ? [0, 1] : [0]) { // the Nodes in the way give way along k
        const sep = (j, r) => { const l = lk.get(j), c = l ? need(l[1], k) : GAP; let after = mid(r)[k] >= mid(s)[k] - .01; if (Math.abs(mid(r)[k] - mid(s)[k]) < 1 && swap) after = !after; if (l && k === M && cx.flow) after = !!l[0]; return { k, after, c: tight ? c : GAP }; };
        const z = solve(t, boxes, id, s, fixed, sep, limit); if (z) res.push({ ...z, spot: s, gap: z.n > 0 }); if (swap === 0 && !sib.some(r => Math.abs(mid(r)[k] - mid(s)[k]) < 1)) break; } }
    return res;
  }
  // Nodes put by hand never move, and neither does a Container around one, though it can grow.
  const held = prev => new Set(Object.keys(prev.hand || {}));

  function choose(cx, t, g, prev, list) { // guess first, then let the engine draw the best few and compare the real thing
    for (const s of list) s.c = guess(cx, t, g, prev, s.boxes) + price(s); list.sort((a, b) => a.c - b.c);
    const pick = []; for (const s of list) { if (pick.length >= R.finalists) break; if (!pick.some(p => Math.abs(p.spot[0] - s.spot[0]) + Math.abs(p.spot[1] - s.spot[1]) < 12 && p.gap === s.gap)) pick.push(s); }
    // spots that move nothing keep their own places in the shortlist, so Make room is never beaten by them
    let free = pick.filter(s => !s.gap).length; for (const s of list) { if (free >= 6) break; if (!s.gap && !pick.some(p => Math.abs(p.spot[0] - s.spot[0]) + Math.abs(p.spot[1] - s.spot[1]) < 12)) { pick.push(s); free++; } } return pick; }
  function finish(cx, t, g, prev, s) { const a = draw(cx, t, g, prev, s.boxes), d = judge(cx, t, g, s.boxes, a.out.routes); return { ...s, a, cost: d.cost + 60 * a.m.label_hits + price(s), d }; }

  // The direction only counts if this Arrangement follows it: at least 4 Edges in 5 do. True for Shoal, rarely for TALA.
  function flows(cx, p) { if (!cx.dir) return false; const M = cx.dir === 'down' ? 1 : 0, b = p.out.boxes, v = p.g.edges.filter(e => b[e.s] && b[e.t]); return v.filter(e => mid(b[e.t])[M] > mid(b[e.s])[M] + 10).length >= .8 * v.length; }

  // last resort: Containers grow over whatever is next to them, and the author is told
  function widen(t, b, id) { for (let q = t.by.get(id).parent; q; q = t.by.get(q).parent) { const c = b[q], ks = t.kids.get(q).filter(i => b[i]).map(i => b[i]), x0 = Math.min(c[0], ...ks.map(r => r[0] - PAD)), y0 = Math.min(c[1], ...ks.map(r => r[1] - PAD)); b[q] = [x0, y0, Math.max(c[0] + c[2], ...ks.map(r => r[0] + r[2] + PAD)) - x0, Math.max(c[1] + c[3], ...ks.map(r => r[1] + r[3] + PAD)) - y0]; } }

  // The whole change, one Node at a time. Only the Nodes known so far take part in each step.
  function fit(cx, prev, g, opt = {}) {
    cx = { ...cx, flow: flows(cx, prev) };
    const want = opt.limit ?? R.limit, lim = (...d) => want === 'auto' ? Math.max(...d) + GAP : want, notes = [], P0 = new Map(prev.g.nodes.map(n => [n.id, n])), hand = { ...prev.hand }, was = { ...prev.was };
    for (const i in hand) if (!g.nodes.some(n => n.id === i)) delete hand[i];
    for (const n of prev.g.nodes) if (!g.nodes.some(x => x.id === n.id)) was[n.id] = { box: prev.out.boxes[n.id], parent: n.parent };
    const T = tree(g), boxes = {}, arrive = [];
    for (const n of g.nodes) { const p = P0.get(n.id), b = prev.out.boxes[n.id]; if (!b) { if (!n.parent || prev.out.boxes[n.parent] ) arrive.push(n.id); } else { boxes[n.id] = b.slice(); if ((p.parent ?? null) !== (n.parent ?? null)) arrive.push(n.id); } }
    { const whole = arrive.filter(i => !boxes[i]), inside = i => T.up(i).slice(1).some(p => whole.includes(p)); for (let i = arrive.length - 1; i >= 0; i--) if (inside(arrive[i])) arrive.splice(i, 1); } // a new Container brings its contents along, new or not
    const later = new Set(arrive.flatMap(i => T.all(i)));
    let cur = { ...prev, hand, was }; const jobs = [];
    const partial = ok => ({ ...g, nodes: g.nodes.filter(n => ok.has(n.id)), edges: g.edges.filter(e => ok.has(e.s) && ok.has(e.t)) });
    const ok = new Set(g.nodes.filter(n => !later.has(n.id)).map(n => n.id));
    const settle = (sub, list, what) => { const t = tree(sub), pick = choose(cx, t, sub, cur, list).map(s => finish(cx, t, sub, cur, s)).sort((a, b) => a.cost - b.cost), b = pick[0]; cur = { ...b.a, hand, was, last: b }; notes.push({ ...what, gap: b.gap, max: Math.round(b.max), n: b.n, spot: b.spot, still: pick.find(s => !s.gap)?.cost - b.cost }); if (opt.trace) opt.trace({ ...what, pick, all: list }); return pick; };
    let sub = partial(ok); const t0 = tree(sub);
    { const b = {}; for (const i of ok) if (boxes[i]) b[i] = boxes[i]; cur = { ...cur, g: { ...prev.g, nodes: prev.g.nodes.filter(n => ok.has(n.id)) }, out: { ...prev.out, boxes: b } }; }
    // 1. Nodes put somewhere by hand in this Transition, then Nodes that change size
    const sized = g.nodes.filter(n => ok.has(n.id) && !n.container && P0.get(n.id) && (P0.get(n.id).w !== n.w || P0.get(n.id).h !== n.h)).map(n => n.id);
    for (const id of [...Object.keys(opt.at || {}).filter(i => ok.has(i)), ...sized]) { const o = cur.out.boxes[id], n = T.by.get(id), at = opt.at?.[id], base = n.container ? [o[2], o[3]] : [n.w, n.h], list = [];
      const fixed = held({ hand }); fixed.delete(id);
      const tries = at ? [[at[0], at[1]]] : hand[id] ? [[mid(o)[0] - n.w / 2, mid(o)[1] - n.h / 2]] : [[mid(o)[0] - n.w / 2, mid(o)[1] - n.h / 2], [o[0], mid(o)[1] - n.h / 2], [o[0] + o[2] - n.w, mid(o)[1] - n.h / 2], [mid(o)[0] - n.w / 2, o[1]], [mid(o)[0] - n.w / 2, o[1] + o[3] - n.h]];
      const spot = [...tries[0], ...base];
      for (const [q, xy] of tries.entries()) for (const k of at ? [0, 1] : [2]) { const s = [...xy, ...base], sep = (j, r) => { if (k < 2) return { k, after: mid(r)[k] >= mid(s)[k], c: GAP }; const g2 = [0, 1].map(a => Math.max(r[a] - o[a] - o[a + 2], o[a] - r[a] - r[a + 2])), a = g2[0] >= g2[1] ? 0 : 1; return { k: a, after: r[a] + r[a + 2] / 2 >= mid(o)[a], c: Math.min(GAP, g2[a]) }; };
        const z = solve(t0, cur.out.boxes, id, s, fixed, sep, at ? lim(...base) : want === 0 ? 0 : Infinity); if (z) { list.push({ ...z, spot: s, gap: z.n > 0, grown: z.grown + q * 40 }); } if (!at && z && q === 0) break; }
      if (!list.length && at && want !== 0) for (const k of [0, 1]) { const s = spot, z = solve(t0, cur.out.boxes, id, s, fixed, (j, r) => ({ k, after: mid(r)[k] >= mid(s)[k], c: GAP }), Infinity); if (z) list.push({ ...z, spot: s, gap: z.n > 0 }); }
      if (!list.length) { const b = copy(cur.out.boxes); for (const i of t0.all(id)) if (i !== id) { b[i][0] += spot[0] - o[0]; b[i][1] += spot[1] - o[1]; } b[id] = spot; widen(t0, b, id); list.push({ boxes: b, spot, max: 0, n: 0, grown: 0, gap: false }); notes.push({ id, forced: true }); }
      if (at) hand[id] = opt.pin?.includes(id) ? 'pinned' : 'placed'; settle(sub, list, { id, what: at ? 'by hand' : 'size' }); }
    if (!notes.length) { cur = { ...draw(cx, t0, sub, cur, cur.out.boxes), hand, was }; }
    // 2. Nodes that are new or change Container, best connected first
    while (arrive.length) { const links = i => { const own = new Set(T.all(i)); return g.edges.filter(e => own.has(e.s) && ok.has(e.t) || own.has(e.t) && ok.has(e.s)).length; };
      arrive.sort((a, b) => links(b) - links(a)); const id = arrive.shift(), own = T.all(id), n = T.by.get(id); let size, block = {};
      const old = own.every(i => boxes[i]) ? boxes[id] : null;
      if (old) { size = [old[2], old[3]]; if (!n.container) size = P0.get(id).w === n.w && P0.get(id).h === n.h ? size : [n.w, n.h]; for (const i of own) block[i] = boxes[i]; }
      else if (own.length === 1 && !n.container) { size = [n.w, n.h]; block[id] = [0, 0, ...size]; }
      else { const has = new Set(own), r = call({ engine: cx.engine, mode: 'fresh', dir: cx.dir, seeds: [1, 2, 3], nodes: g.nodes.filter(x => has.has(x.id)).map(x => x.id === id ? { ...x, parent: undefined } : x), edges: g.edges.filter(e => has.has(e.s) && has.has(e.t)), prev: null, pins: {} }); if (r.error) throw Error(r.error); block = r.out.boxes; if (own.length === 1) block[id] = [0, 0, Math.max(140, block[id]?.[2] || 0), Math.max(100, block[id]?.[3] || 0)]; size = [block[id][2], block[id][3]]; }
      own.forEach(i => ok.add(i)); sub = partial(ok); const t = tree(sub), fixed = held({ hand }), at = opt.at?.[id] || opt.same?.[id], w = was[id];
      const list0 = (l, f, h) => { let v = []; const base = cur.out.boxes;
        if (at || w && !old && w.parent === n.parent) { const s = [...(at || w.box.slice(0, 2)), ...size]; const sep = k => (j, r) => ({ k, after: mid(r)[k] >= mid(s)[k], c: at ? GAP : 12 });
          for (const k of [0, 1]) { const z = solve(t, base, id, s, f, sep(k), at ? l : 0); if (z) v.push({ ...z, spot: s, gap: z.n > 0 }); } if (v.length) return v; }
        return spots(cx, t, sub, base, id, size, f, l, h); };
      const limit = lim(...size); let list = list0(limit, fixed, old); if (!list.length && want !== 0) { list = list0(Infinity, fixed, old); if (list.length) notes.push({ id, beyond: true }); }
      if (!list.length) { // nowhere to go without moving a Node placed by hand, or without moving anything for Keep still
        list = spots(cx, { ...t, by: new Map([...t.by, [id, { ...n, parent: undefined }]]), kids: new Map([...t.kids].map(([k, v]) => [k, k === undefined ? [...v, id] : v.filter(x => x !== id)])) }, sub, cur.out.boxes, id, size, new Set(), 0, null).map(s => s); notes.push({ id, forced: true });
        const h = n.parent && cur.out.boxes[n.parent]; if (h) { list = [[h[0] + PAD, h[1] + h[3]], [h[0] + h[2], h[1] + t.top(n.parent)]].map(p => { const b = copy(cur.out.boxes), s = [...p, ...size]; b[id] = s; widen(t, b, id); return { boxes: b, spot: s, max: 0, n: 0, grown: 0, gap: false }; }); } }
      for (const s of list) for (const i of own) if (i !== id) s.boxes[i] = [block[i][0] - block[id][0] + s.spot[0], block[i][1] - block[id][1] + s.spot[1], block[i][2], block[i][3]];
      if (old) for (const s of list) s.grown += .4 * Math.hypot(s.spot[0] - old[0], s.spot[1] - old[1]); // it would rather not travel far
      if (opt.at?.[id]) hand[id] = opt.pin?.includes(id) ? 'pinned' : 'placed';
      if (opt.only) return { cur, t, sub, list, id };
      settle(sub, list, { id, what: old ? 'container' : 'new' }); delete was[id]; }
    return { ...cur, g, notes, hand, was };
  }

  // Two Arrangements are lined up so that the typical Node does not move.
  const med = v => [...v].sort((a, b) => a - b)[v.length >> 1] || 0;
  function rearrange(cx, prev, g) { const pins = {}; if (prev) for (const i in prev.hand || {}) if (prev.hand[i] === 'pinned' && g.nodes.some(n => n.id === i)) pins[i] = prev.out.boxes[i].slice(0, 2);
    const r = call({ engine: cx.engine, mode: 'fresh', dir: cx.dir, seeds: [1, 2, 3], nodes: g.nodes, edges: g.edges, prev: prev && { nodes: prev.g.nodes, edges: prev.g.edges, out: { ...prev.out, raw: null } }, pins }); if (r.error) throw Error(r.error); const o = { ...r.out, raw: null };
    if (prev) { const p = Object.keys(pins), ids = p.length ? p : g.nodes.filter(n => !n.container && prev.out.boxes[n.id]).map(n => n.id), d = [0, 1].map(k => med(ids.map(i => mid(prev.out.boxes[i])[k] - mid(o.boxes[i])[k]))); for (const q of [...Object.values(o.boxes), ...Object.values(o.labels)]) { q[0] += d[0]; q[1] += d[1]; } for (const q of Object.values(o.routes)) for (const x of q) { x[0] += d[0]; x[1] += d[1]; } }
    return { g, out: o, m: r.metrics, hand: Object.fromEntries(Object.keys(pins).map(i => [i, 'pinned'])), was: {}, notes: [] }; }

  // An early insert reaches every later moment of a stretch without a Rearrange. One spot is chosen for all of them together,
  // so that the insert causes no extra motion later on.
  function insertAll(cx, before, after, opt = {}) { // before: solved moments, after: the same moments with the new Nodes in their graph
    const fresh = after[0].nodes.filter(n => !before[0].out.boxes[n.id]); if (fresh.length !== 1) return before.map((p, i) => fit(cx, p, after[i], opt));
    cx = { ...cx, flow: flows(cx, before[0]) }; const id = fresh[0].id, o = before.map((p, i) => fit(cx, p, after[i], { ...opt, only: true })), n = o.length, want = opt.limit ?? R.limit, limit = want === 'auto' ? Math.max(...o[0].list[0].spot.slice(2)) + GAP : want, tries = [];
    for (const [q, x] of o.entries()) { for (const s of choose(cx, x.t, x.sub, x.cur, x.list)) if (!tries.some(p => Math.abs(p[0] - s.spot[0]) + Math.abs(p[1] - s.spot[1]) < 6)) tries.push(s.spot); }
    let best = null; for (const s of tries) { let cost = 0; const res = []; for (const [q, x] of o.entries()) {
          const lists = x.list.filter(z => Math.abs(z.spot[0] - s[0]) + Math.abs(z.spot[1] - s[1]) < .5); if (!lists.length) for (const k of [0, 1]) { const z = solve(x.t, x.cur.out.boxes, id, s, held({ hand: x.cur.hand }), (j, r) => ({ k, after: mid(r)[k] >= mid(s)[k], c: GAP }), limit); if (z) lists.push({ ...z, spot: s, gap: z.n > 0 }); }
          if (!lists.length) { cost = Infinity; break; }
          const extra = z => { const p = res.at(-1); if (!p) return 0; let e = 0; for (const i in p.boxes) if (z.boxes[i] && before[q].out.boxes[i] && before[q - 1].out.boxes[i]) { const f = (b, u, k) => b[i][k] - u.out.boxes[i][k]; e += Math.hypot(f(z.boxes, before[q], 0) - f(p.boxes, before[q - 1], 0), f(z.boxes, before[q], 1) - f(p.boxes, before[q - 1], 1)); } return e; };
          let b = null; for (const z of lists) { z.c2 = guess(cx, x.t, x.sub, x.cur, z.boxes) + price(z) + 2 * extra(z); if (!b || z.c2 < b.c2) b = z; } const f = finish(cx, x.t, x.sub, x.cur, b); cost += f.cost + 2 * extra(b); res.push(f); }
        if (cost < Infinity && (!best || cost < best.cost)) best = { cost, res }; }
    if (!best) return before.map((p, i) => fit(cx, p, after[i], opt));
    return best.res.map((f, i) => ({ ...f.a, g: after[i], hand: o[i].cur.hand, was: o[i].cur.was, notes: [{ id, what: 'new', gap: f.gap, max: Math.round(f.max), n: f.n, spot: f.spot }] })); }

  // Every moment of a Timeline. A step may carry `at` (put by hand), `pin`. `re` maps step names to a Rearrange (and its engine).
  function timeline(list, engine, dir, how, re = new Map()) {
    const cx = { engine, dir }, out = [], L = how === 'still' ? { limit: 0 } : {};
    list.forEach((g, i) => { if (re.get(g.name)) cx.engine = re.get(g.name) === true ? cx.engine : re.get(g.name); let s = i === 0 || how === 'again' || re.has(g.name) ? rearrange({ ...cx }, out[i - 1], g) : fit({ ...cx }, out[i - 1], g, { ...L, ...(g.still ? { limit: 0 } : {}), at: g.drag && Object.fromEntries(Object.entries(g.drag).map(([id, d]) => [id, [0, 1].map(k => out[i - 1].out.boxes[id][k] + d[k])])), pin: g.pin });
      if (i === 0 && g.hold) s.hand = { ...g.hold }; s.cx = { ...cx }; out.push(s); }); return out; }
  // Plan ahead: one layout of every Node the Timeline will hold, each shown once it is present. Its space is kept free before that.
  // Size changes, Container changes and drags are still fitted in by Make room.
  function planned(list, engine, dir) { const cx = { engine, dir }, U = new Map(), E = new Map(); for (const g of list) { for (const n of g.nodes) if (!U.has(n.id)) U.set(n.id, n); else if (n.container && !U.get(n.id).container) U.set(n.id, { ...n, parent: U.get(n.id).parent }); for (const e of g.edges) if (!E.has(e.id)) E.set(e.id, e); }
    const u = rearrange(cx, null, { nodes: [...U.values()], edges: [...E.values()] }), out = []; let pure = true;
    list.forEach((g, i) => { const p = out[i - 1], hand = p?.hand || g.hold || {}; pure &&= !g.drag && g.nodes.every(n => { const q = U.get(n.id); return (q.parent ?? null) === (n.parent ?? null) && q.w === n.w && q.h === n.h; }); let s;
      if (pure) { const only = (o, l) => Object.fromEntries(l.filter(x => o[x.id]).map(x => [x.id, o[x.id]])), b = only(u.out.boxes, g.nodes); s = { ...draw(cx, tree(g), g, { g, out: { ...u.out, boxes: b, routes: only(u.out.routes, g.edges), labels: only(u.out.labels, g.edges) } }, b), hand: { ...hand }, was: {}, notes: [] }; }
      else s = fit({ ...cx }, p, g, { same: Object.fromEntries(g.nodes.filter(n => !p.out.boxes[n.id]).map(n => [n.id, u.out.boxes[n.id].slice(0, 2)])), at: g.drag && Object.fromEntries(Object.entries(g.drag).map(([id, d]) => [id, [0, 1].map(k => p.out.boxes[id][k] + d[k])])) });
      s.cx = { ...cx }; out.push(s); }); return out; }
  function earlyInsert(base, j, withIt, how, re = new Map()) { const L = how === 'still' ? { limit: 0 } : {}, res = base.slice(0, j); let i = j - 1;
    if (how === 'again') { const o = []; withIt.forEach((g, q) => o.push(rearrange(base[0].cx, o[q - 1], g))); return o; }
    while (i < base.length) { let z = i; while (z + 1 < base.length && !re.has(base[z + 1].g.name)) z++; const b = base.slice(i, z + 1); res.push(...insertAll(b[0].cx, b, b.map((_, q) => withIt[i + q + 1]), L).map(s => ({ ...s, cx: b[0].cx }))); i = z + 1; } return res; }
  return { crosses, segHit, overBox: over, stretch, sketch, draw, fit, rearrange, planned, timeline, earlyInsert, insertAll, judge, tree, length };
}
if (typeof module !== 'undefined') module.exports = { makeRoom, RULES }; else root.makeRoom = makeRoom;
})(typeof window === 'undefined' ? globalThis : window);
