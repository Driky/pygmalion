// PROTOTYPE, throwaway. Plan ahead, second version. Every step is compact, and uses the arrangement of the last one:
// who stands left of or above whom never changes. So an addition only expands what is around it.
(function (root) {
const GAP = 36, PAD = 28, TITLE = 20, FAR = 56;
function makePlan(call, R, opts = {}) {
  const W = { bent: 30, box: 1, all: .6, moved: 14, far: .12, ...opts };
  const union = list => { const N = new Map(), E = new Map(); for (const g of list) { for (const n of g.nodes) { const o = N.get(n.id); if (!o || n.container && !o.container) N.set(n.id, n); } for (const e of g.edges) if (!E.has(e.id)) E.set(e.id, e); } return { nodes: [...N.values()], edges: [...E.values()] }; };
  const gapOf = (a, b, k) => b[k] - a[k] - a[k + 2], mid = (r, k) => r[k] + r[k + 2] / 2;
  // on which axis two neighbours are kept apart, and which one comes first
  function relations(t, boxes) { const rel = new Map(); for (const ks of t.kids.values()) for (let i = 0; i < ks.length; i++) for (let j = i + 1; j < ks.length; j++) { const a = ks[i], b = ks[j], A = boxes[a], B = boxes[b]; if (!A || !B) continue; const g = [0, 1].map(k => Math.max(gapOf(A, B, k), gapOf(B, A, k))), k = g[0] >= g[1] ? 0 : 1, first = gapOf(A, B, k) >= gapOf(B, A, k); rel.set(a + '|' + b, { k, a: first ? a : b, b: first ? b : a, gap: g[k] }); } return rel; }

  // Shift Nodes, Containers, or everything beyond one of them, as long as the picture gets better: short straight Edges, small Containers, little motion.
  function tidy(g, boxes, rel, ref, max = 40) {
    const t = R.tree(g), leaf = g.nodes.filter(n => !n.container || !t.kids.get(n.id).length).map(n => n.id), isLeaf = new Set(leaf), pos = {}; for (const i of leaf) { const n = t.by.get(i), b = boxes[i]; pos[i] = n.container ? [b[0], b[1], 140, 100] : b.slice(); }
    const conts = g.nodes.filter(n => !isLeaf.has(n.id)).map(n => n.id).sort((a, b) => t.up(b).length - t.up(a).length), under = {}; for (const n of g.nodes) under[n.id] = t.all(n.id).filter(i => isLeaf.has(i));
    const pairs = []; for (const ks of t.kids.values()) for (let i = 0; i < ks.length; i++) for (let j = i + 1; j < ks.length; j++) { const r = rel.get(ks[i] + '|' + ks[j]) || rel.get(ks[j] + '|' + ks[i]); if (!r) continue; let c = Math.max(GAP, Math.min(FAR, r.gap)); for (const e of g.edges) { const s = t.up(e.s), u = t.up(e.t); if (s.includes(r.a) && u.includes(r.b) || s.includes(r.b) && u.includes(r.a)) c = Math.max(c, e.label && r.k === 0 ? e.label.length * 6.6 + 44 : 48); } pairs.push({ ...r, c }); }
    const B = {}, fill = () => { for (const i of leaf) B[i] = pos[i]; for (const c of conts) { let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9; for (const i of t.kids.get(c)) { const b = B[i]; if (b[0] < x0) x0 = b[0]; if (b[1] < y0) y0 = b[1]; if (b[0] + b[2] > x1) x1 = b[0] + b[2]; if (b[1] + b[3] > y1) y1 = b[1] + b[3]; } B[c] = [x0 - PAD, y0 - PAD - (t.by.get(c).label ? TITLE : 0), x1 - x0 + 2 * PAD, y1 - y0 + 2 * PAD + (t.by.get(c).label ? TITLE : 0)]; } };
    const energy = () => { fill(); let e = 0; for (const p of pairs) { const v = p.c - gapOf(B[p.a], B[p.b], p.k); if (v > .01) e += 60 * v + 200; }
      for (const d of g.edges) { const a = B[d.s], b = B[d.t], h = Math.max(gapOf(a, b, 0), gapOf(b, a, 0)), v = Math.max(gapOf(a, b, 1), gapOf(b, a, 1)); // straight if the two sides face each other
        const inX = v > 0 && -h >= 20, inY = h > 0 && -v >= 20, small = (k) => Math.abs(mid(a, k) - mid(b, k)); e += Math.max(0, h) + Math.max(0, v); if (!inX && !inY) e += W.bent + .3 * Math.min(small(0), small(1)); else e += .15 * Math.min(small(inX ? 0 : 1), 60) + (small(inX ? 0 : 1) > 1 ? 4 : 0); }
      let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9; for (const i of t.kids.get(undefined)) { const b = B[i]; x0 = Math.min(x0, b[0]); y0 = Math.min(y0, b[1]); x1 = Math.max(x1, b[0] + b[2]); y1 = Math.max(y1, b[1] + b[3]); } e += W.all * (x1 - x0 + y1 - y0); for (const c of conts) e += W.box * (B[c][2] + B[c][3]);
      if (ref) for (const i of leaf) if (ref[i]) { const d = Math.abs(mid(pos[i], 0) - mid(ref[i], 0)) + Math.abs(mid(pos[i], 1) - mid(ref[i], 1)); if (d > .5) e += W.moved + W.far * d; }
      return e; };
    let cur = energy(); const items = g.nodes.map(n => n.id), shift = (ids, k, d) => { for (const i of ids) pos[i][k] += d; };
    for (let round = 0; round < max; round++) { const before = cur;
      for (const id of items) for (const k of [0, 1]) { fill(); const b = B[id], own = new Set(t.all(id)), sib = t.kids.get(t.by.get(id).parent ?? undefined), ds = new Set(), put = d => { d = Math.round(d * 4) / 4; if (Math.abs(d) > .4) ds.add(d); };
          for (const e of g.edges) if (own.has(e.s) !== own.has(e.t)) { const [i, o] = own.has(e.s) ? [e.s, e.t] : [e.t, e.s]; put(mid(B[o], k) - mid(B[i], k)); }
          for (const p of pairs) if (p.k === k && (p.a === id || p.b === id)) { const s = gapOf(B[p.a], B[p.b], k) - p.c; put(p.a === id ? s : -s); } for (const s of sib) if (s !== id && B[s]) put(mid(B[s], k) - mid(b, k)); if (ref?.[id]) put(mid(ref[id], k) - mid(b, k));
          const beyond = sib.filter(s => mid(B[s], k) >= mid(b, k)).flatMap(s => under[s]), behind = sib.filter(s => mid(B[s], k) <= mid(b, k)).flatMap(s => under[s]), out = leaf.filter(i => mid(B[i], k) >= mid(b, k)), groups = [under[id], beyond, behind, out, leaf.filter(i => mid(B[i], k) <= mid(b, k))];
          let best = null; for (const d of ds) for (const ids of groups) { shift(ids, k, d); const e = energy(); if (e < cur - .5 && (!best || e < best.e)) best = { e, ids, d }; shift(ids, k, -d); }
          if (best) { shift(best.ids, k, best.d); cur = best.e; } }
      if (before - cur < 1) break; }
    fill(); const o = {}; for (const i in B) o[i] = B[i].slice(); return { boxes: o, energy: cur };
  }
  // The engine's final picture is only a starting point: each block may move to a better side of something it is connected to,
  // if that makes both the first and the last step better.
  function relocate(list, U, boxes) { const t = R.tree(U), first = list[0], last = list.at(-1), cut = (b, g) => Object.fromEntries(g.nodes.map(n => [n.id, b[n.id].slice()])), value = (b, rel, max) => { const z = tidy(last, cut(b, last), rel), y = tidy(first, cut({ ...b, ...z.boxes }, first), rel, null, max); return { e: z.energy + y.energy, b: { ...b, ...z.boxes } }; };
    let rel = relations(t, boxes), cur = value(boxes, rel); const tops = t.kids.get(undefined);
    const top = x => t.up(x).at(-1), near = new Map(tops.map(i => [i, new Set()])); for (const e of U.edges) { const a = top(e.s), b = top(e.t); if (a !== b) { near.get(a).add(b); near.get(b).add(a); } }
    const hanging = (i, O) => { const s = new Set([i]), q = [i]; while (q.length) for (const n of near.get(q.pop())) if (n !== O && !s.has(n)) { s.add(n); q.push(n); } return s; }; // what is connected to the rest only through i
    const quick = 5;
    for (let pass = 0; pass < 2; pass++) { let ch = false; for (const i of tops) { let best = null; const tried = new Set(), inI = new Set(t.all(i));
        for (const e of last.edges) if (inI.has(e.s) !== inI.has(e.t)) { const [m, o] = inI.has(e.s) ? [e.s, e.t] : [e.t, e.s], O = top(o), B = cur.b; if (!B[i] || !B[O] || !B[m] || !B[o]) continue; const h = hanging(i, O);
          for (const set of h.size > 1 && h.size <= tops.length / 2 ? [h, new Set([i])] : [new Set([i])]) for (const k of [0, 1]) for (const after of [0, 1]) { const j = 1 - k, id = o + k + after + set.size; if (tried.has(id)) continue; tried.add(id); const p = B[i].slice(); p[k] = after ? B[O][k] + B[O][k + 2] + FAR : B[O][k] - B[i][k + 2] - FAR; p[j] += mid(B[o], j) - mid(B[m], j); const d = [p[0] - B[i][0], p[1] - B[i][1]]; if (Math.abs(d[0]) + Math.abs(d[1]) < 20) continue;
            const b = { ...B }; for (const q of set) for (const x of t.all(q)) if (b[x]) b[x] = [b[x][0] + d[0], b[x][1] + d[1], b[x][2], b[x][3]]; const r = new Map(rel);
            for (const c of set) for (const q of tops) if (!set.has(q) && b[q] && b[c]) { const g = [0, 1].map(k => Math.max(gapOf(b[c], b[q], k), gapOf(b[q], b[c], k))), free = Math.max(...g) >= 0, a = free ? (g[0] >= g[1] ? 0 : 1) : k, cFirst = free ? gapOf(b[c], b[q], a) >= gapOf(b[q], b[c], a) : q === O ? !after : !!after; const n = tops.indexOf(c) < tops.indexOf(q) ? c + '|' + q : q + '|' + c; r.set(n, { k: a, a: cFirst ? c : q, b: cFirst ? q : c, gap: free ? g[a] : GAP }); }
            const v = value(b, r, quick); if (v.e < cur.e - 25 && (!best || v.e < best.v.e)) best = { v, r }; } }
        if (best) { cur = best.v; rel = best.r; ch = true; } } if (!ch) break; }
    return { boxes: cur.b, rel }; }
  const restrict = (o, l) => Object.fromEntries(l.filter(x => o[x.id]).map(x => [x.id, o[x.id].slice()]));
  // Our own finishing pass: each Edge may swap its route for a simple one (straight, or with 1 to 3 bends) that crosses less.
  // Ports on a side are shared out in the order of the far ends, which is what the engines' routers get wrong when Edges are drawn one by one.
  function polish(g, t, boxes, a, fixed = new Set()) {
    const rs = { ...a.out.routes }, labels = { ...a.out.labels }, leaves = g.nodes.filter(n => !n.container), ups = new Map(g.edges.map(e => [e.id, new Set([...t.up(e.s), ...t.up(e.t)])])), boxOf = r => { let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9; for (const p of r) { x0 = Math.min(x0, p[0]); y0 = Math.min(y0, p[1]); x1 = Math.max(x1, p[0]); y1 = Math.max(y1, p[1]); } return [x0, y0, x1, y1]; };
    const bb = {}; for (const i in rs) bb[i] = boxOf(rs[i]);
    const cost = (e, r, lim) => { let c = R.length(r) + 26 * (r.length - 2); const m = boxOf(r), up = ups.get(e.id); for (const n of leaves) if (!up.has(n.id)) { const b = boxes[n.id]; if (b[0] - 9 > m[2] || b[0] + b[2] + 9 < m[0] || b[1] - 9 > m[3] || b[1] + b[3] + 9 < m[1]) continue; for (let i = 1; i < r.length; i++) if (R.segHit(r[i - 1], r[i], b, 2)) { c += 9000; break; } else if (R.segHit(r[i - 1], r[i], b, 8)) c += 30; }
      for (const [id, box] of [[e.s, boxes[e.s]], [e.t, boxes[e.t]]]) { const inner = [box[0] + 1, box[1] + 1, box[2] - 2, box[3] - 2], other = id === e.s ? e.t : e.s; if (t.up(other).includes(id)) continue; for (let i = 1; i < r.length; i++) if (R.segHit(r[i - 1], r[i], inner, 0)) c += 9000; }
      for (const o of g.edges) { if (o.id === e.id || !rs[o.id]) continue; const q = bb[o.id]; if (q[0] - 7 > m[2] || q[2] + 7 < m[0] || q[1] - 7 > m[3] || q[3] + 7 < m[1]) continue; const p = rs[o.id]; c += 400 * R.crosses(r, p); // and lines that run on top of each other
        for (let i = 1; i < r.length; i++) for (let j = 1; j < p.length; j++) for (const k of [0, 1]) { const u = r[i - 1], v = r[i], x = p[j - 1], y = p[j]; if (Math.abs(u[k] - v[k]) < .5 && Math.abs(x[k] - y[k]) < .5 && Math.abs(u[k] - x[k]) < 7) { const l = Math.min(Math.max(u[1 - k], v[1 - k]), Math.max(x[1 - k], y[1 - k])) - Math.max(Math.min(u[1 - k], v[1 - k]), Math.min(x[1 - k], y[1 - k])); if (l > 1) c += 60 + 2 * l; } }
        if (c > lim) return c; } return c; };
    const side = (r, k, hi, f) => { const p = []; p[k] = hi ? r[k] + r[k + 2] : r[k]; p[1 - k] = r[1 - k] + r[1 - k + 2] * f; return p; }, F = [.5, .3, .7, .15, .85];
    for (let pass = 0; pass < 4; pass++) { let ch = false; const todo = g.edges.filter(e => rs[e.id] && !fixed.has(e.id)).map(e => [cost(e, rs[e.id], Infinity), e]).sort((x, y) => y[0] - x[0]);
      for (const [, e] of todo) { const A = boxes[e.s], B = boxes[e.t]; let best = [cost(e, rs[e.id], Infinity) - 8, null]; const nest = t.up(e.t).includes(e.s) || t.up(e.s).includes(e.t); if (nest) continue; const test = r => { const q = r.filter((p, i) => !i || Math.abs(p[0] - r[i - 1][0]) + Math.abs(p[1] - r[i - 1][1]) > .5); const c = cost(e, q, best[0]); if (c < best[0]) best = [c, q]; };
        for (const k of [0, 1]) { const j = 1 - k, f = mid(B, k) >= mid(A, k); if (Math.max(gapOf(A, B, k), gapOf(B, A, k)) >= 16) { const lo = Math.max(A[j], B[j]) + 6, hi = Math.min(A[j] + A[j + 2], B[j] + B[j + 2]) - 6; // facing sides
              if (hi >= lo) for (const w of [mid(A, j), mid(B, j), (lo + hi) / 2, lo, hi, lo * .75 + hi * .25, lo * .25 + hi * .75]) if (w >= lo && w <= hi) { const p = side(A, k, f, .5), q = side(B, k, !f, .5); p[j] = q[j] = w; test([p, q]); }
              for (const u of F) for (const v of F) { const p = side(A, k, f, u), q = side(B, k, !f, v); for (const w of [.5, .2, .35, .65, .8, .08, .92]) { const x = p[k] + (q[k] - p[k]) * w; if (Math.min(Math.abs(x - p[k]), Math.abs(x - q[k])) < 9) continue; const a1 = p.slice(), b1 = q.slice(); a1[k] = b1[k] = x; test([p, a1, b1, q]); } } }
          for (const u of F) for (const v of F) for (const s1 of [0, 1]) for (const s2 of [0, 1]) { const p = side(A, k, s1, u), q = side(B, j, s2, v), c = []; c[k] = q[k]; c[j] = p[j]; if ((c[k] - p[k]) * (s1 ? 1 : -1) < 14 || (c[j] - q[j]) * (s2 ? 1 : -1) < 14) continue; test([p, c, q]); } // one corner
          for (const s of [0, 1]) for (const u of [.5, .25, .75]) for (const v of [.5, .25, .75]) for (const d of [16, 26, 40]) { const p = side(A, k, s, u), q = side(B, k, s, v), x = s ? Math.max(p[k], q[k]) + d : Math.min(p[k], q[k]) - d, a1 = p.slice(), b1 = q.slice(); a1[k] = b1[k] = x; test([p, a1, b1, q]); } } // same side, round the outside
        if (best[1]) { rs[e.id] = best[1]; bb[e.id] = boxOf(best[1]); ch = true; if (e.label) delete labels[e.id]; } }
      if (!ch) break; }
    for (const e of g.edges) if (e.label && rs[e.id] && !labels[e.id]) { const w = e.label.length * 6.6 + 8, h = 16, r = rs[e.id], spots = []; for (let i = 1; i < r.length; i++) for (const f of [.5, .3, .7]) { const p = r[i - 1], q = r[i]; spots.push([Math.abs(p[0] - q[0]) * 1.5 + Math.abs(p[1] - q[1]) - (f === .5 ? 0 : 20), [p[0] + (q[0] - p[0]) * f - w / 2, p[1] + (q[1] - p[1]) * f - h / 2, w, h]]); } spots.sort((x, y) => y[0] - x[0]); const ok = l => !leaves.some(n => R.overBox(l, boxes[n.id], 1)) && !Object.values(labels).some(x => R.overBox(l, x, 1)); labels[e.id] = (spots.find(s => ok(s[1])) || spots[0])[1]; }
    const n = g.edges.filter(e => rs[e.id]); let x = 0, th = 0, bends = 0; for (let i = 0; i < n.length; i++) { const r = rs[n[i].id]; bends += r.length - 2; for (let j = i + 1; j < n.length; j++) x += R.crosses(r, rs[n[j].id]); for (const q of leaves) if (!ups.get(n[i].id).has(q.id) && r.some((p, y) => y && R.segHit(r[y - 1], p, boxes[q.id], -1))) th++; }
    const L = Object.values(labels); let lh = 0; L.forEach((l, i) => { lh += leaves.filter(q => R.overBox(l, boxes[q.id], -1)).length + L.slice(i + 1).filter(q => R.overBox(l, q, -1)).length; });
    return { ...a, out: { ...a.out, routes: rs, labels }, m: { ...a.m, crossings: x, bends, through_nodes: th, label_hits: lh } }; }

  // Keep the routes of the neighbouring step where they still fit, unless drawing all of them again is clearly better.
  function wire(cx, g, boxes, near) { const t = R.tree(g), none = { g, out: { boxes, routes: {}, labels: {} } }, score = a => { const d = R.judge({ ...cx, flow: false }, t, g, boxes, a.out.routes); return d.cost + 60 * a.m.label_hits; }; const all = polish(g, t, boxes, R.draw(cx, t, g, none, boxes)); all.cost = score(all); if (!near) return all; const kept = polish(g, t, boxes, R.draw(cx, t, g, near, boxes)); kept.cost = score(kept); return kept.cost <= all.cost + 250 ? kept : all; }

  function build(cx, list, U, boxes, rel) { const t = R.tree(U); rel ||= relations(t, boxes); const n = list.length, out = Array(n); let ref = null, total = 0;
    for (let i = n - 1; i >= 0; i--) { const g = list[i], nx = out[i + 1], start = {}; for (const x of g.nodes) start[x.id] = (nx?.out.boxes[x.id] || boxes[x.id]).slice(); const z = tidy(g, start, rel, nx?.out.boxes), a = wire(cx, g, z.boxes, nx); out[i] = { ...a, hand: { ...(list[0].hold || {}) }, was: {}, notes: [], cx: { ...cx } }; }
    out.forEach((s, i) => { total += s.cost; if (i) for (const x of s.g.nodes) if (!x.container && out[i - 1].out.boxes[x.id]) { const p = out[i - 1].out.boxes[x.id], q = s.out.boxes[x.id], d = Math.abs(p[0] - q[0]) + Math.abs(p[1] - q[1]); if (d > 1) total += 15 + .1 * d; } }); out.cost = total; return out; }

  // `list` may hold steps the plan cannot cover (a drag, a size or a Container change). From there on, Make room takes over.
  function plan(list, engine, dir) { const cx = { engine, dir }, first = new Map(); let n = 0; for (const g of list) { if (g.drag || g.nodes.some(x => { const o = first.get(x.id); return o && ((o.parent ?? null) !== (x.parent ?? null) || o.w !== x.w || o.h !== x.h) && !(o.container !== x.container); })) break; for (const x of g.nodes) if (!first.has(x.id)) first.set(x.id, x); n++; }
    const pure = list.slice(0, n), U = union(pure), tries = []; const fresh = (seeds, g) => { const r = call({ engine, mode: 'fresh', dir, seeds, nodes: g.nodes, edges: g.edges, prev: null, pins: {} }); if (!r.error) tries.push(r.out.boxes); };
    const last = pure.at(-1), lastIds = new Set(last.nodes.map(x => x.id)), sorted = { nodes: [...last.nodes, ...U.nodes.filter(x => !lastIds.has(x.id))], edges: [...U.edges].sort((a, b) => U.nodes.findIndex(x => x.id === a.s) - U.nodes.findIndex(x => x.id === b.s)) };
    if (engine === 'tala') { fresh([1], U); fresh([2], U); fresh([3], U); } else { fresh([1], U); fresh([1], sorted); }
    const grown = R.timeline(pure, engine, dir, 'room').at(-1).out.boxes; if (U.nodes.every(x => grown[x.id])) tries.push(grown); // growing from the first step is one more plan to compare
    let best = null; tries.forEach((b, i) => { const o = build(cx, pure, U, b); o.from = i === tries.length - 1 && b === grown ? 'grown' : 'layout ' + i; if (!best || o.cost < best.cost) best = o; const m = relocate(pure, U, b), w = build(cx, pure, U, m.boxes, m.rel); w.from = o.from + ', blocks moved'; if (w.cost < best.cost) best = w; });
    const out = [...best]; for (let i = n; i < list.length; i++) { const p = out[i - 1], g = list[i]; out.push({ ...R.fit({ ...cx }, p, g, { at: g.drag && Object.fromEntries(Object.entries(g.drag).map(([id, d]) => [id, [0, 1].map(k => p.out.boxes[id][k] + d[k])])) }), cx: { ...cx } }); } out.from = best.from; return out; }
  return { plan, polish, tidy, wire, relations };
}
if (typeof module !== 'undefined') module.exports = { makePlan }; else root.makePlan = makePlan;
})(typeof window === 'undefined' ? globalThis : window);
