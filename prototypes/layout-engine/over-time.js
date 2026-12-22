// PROTOTYPE, throwaway. How a Diagram's arrangements follow each other along the Timeline.
// Three ways to treat a change: hold everything, make room (shift, never reorder), lay out again.
// Needs a `call(request)` function that reaches the layout engines.
const GAP = 36, PADC = 28, TITLEC = 20;
const clone = o => JSON.parse(JSON.stringify(o));
const med = v => [...v].sort((a, b) => a - b)[v.length >> 1] || 0;
function makeOverTime(call, story) {
  const req = (cx, mode, g, prev) => { const r = call({ engine: cx.engine, mode, dir: cx.dir, seeds: [1, 2, 3], nodes: g.nodes, edges: g.edges, prev: prev && { nodes: prev.g.nodes, edges: prev.g.edges, out: { ...prev.out, raw: null } }, pins: {} }); if (r.error) throw Error(r.error); return { g, out: { ...r.out, raw: null }, m: r.metrics }; };
  // Two arrangements are lined up so that the typical Node does not move.
  function align(prev, s) {
    const ids = s.g.nodes.filter(n => !n.container && prev.out.boxes[n.id]).map(n => n.id), c = (o, i, k) => o.boxes[i][k] + o.boxes[i][k + 2] / 2;
    const d = [0, 1].map(k => med(ids.map(i => c(prev.out, i, k) - c(s.out, i, k))));
    const o = s.out; for (const r of [...Object.values(o.boxes), ...Object.values(o.labels)]) { r[0] += d[0]; r[1] += d[1]; } for (const r of Object.values(o.routes)) for (const p of r) { p[0] += d[0]; p[1] += d[1]; }
    return s;
  }
  const again = (cx, prev, g) => { const s = req(cx, 'fresh', g, prev); return prev ? align(prev, s) : s; };
  // Boxes are given; keep the routes that still fit and let the engine draw the others.
  function reroute(cx, prev, g, boxes) {
    const routes = {}, labels = {}, by = new Map(g.nodes.map(n => [n.id, n])), up = id => { const o = []; while (id) { o.push(id); id = by.get(id)?.parent; } return o; };
    const dl = id => { const a = prev.out.boxes[id], b = boxes[id]; return a && b && Math.abs(a[2] - b[2]) + Math.abs(a[3] - b[3]) < .5 ? [b[0] - a[0], b[1] - a[1]] : a && b ? null : undefined; };
    for (const e of g.edges) { const r = prev.out.routes[e.id]; if (!r) continue; const a = dl(e.s), b = dl(e.t); if (!a || !b || Math.abs(a[0] - b[0]) + Math.abs(a[1] - b[1]) > .5) continue;
      const q = r.map(p => [p[0] + a[0], p[1] + a[1]]), skip = new Set([...up(e.s), ...up(e.t)]);
      const hit = g.nodes.some(n => !n.container && !skip.has(n.id) && (dl(n.id) === undefined || Math.abs(dl(n.id)?.[0] - a[0]) + Math.abs(dl(n.id)?.[1] - a[1]) > .5) && q.some((p, i) => i && seg(q[i - 1], p, boxes[n.id], 6)));
      if (hit) continue; routes[e.id] = q; const l = prev.out.labels[e.id]; if (l) labels[e.id] = [l[0] + a[0], l[1] + a[1], l[2], l[3]]; }
    return req(cx, 'place', g, { g, out: { boxes, routes, labels, ranks: {}, note: '' } });
  }
  const seg = (p, q, r, m) => Math.min(p[0], q[0]) < r[0] + r[2] + m && Math.max(p[0], q[0]) > r[0] - m && Math.min(p[1], q[1]) < r[1] + r[3] + m && Math.max(p[1], q[1]) > r[1] - m;
  const hold = (cx, prev, g, at) => { if (at) { const b = clone(prev.out.boxes); for (const i of Object.keys(b)) if (!g.nodes.some(n => n.id === i)) delete b[i]; Object.assign(b, at); return reroute(cx, prev, g, b); } return req(cx, 'place', g, prev); };

  // Make room: a new Node goes after what points to it and before what it points to. If there is no space, open a gap:
  // everything beyond the cut moves by the same amount, Containers grow, and what stands beyond them moves too.
  function room(cx, prev, g) {
    const boxes = clone(prev.out.boxes), by = new Map(g.nodes.map(n => [n.id, n])); for (const i of Object.keys(boxes)) if (!by.has(i)) delete boxes[i];
    const inside = (id, root) => { while (id) { if (id === root) return true; id = by.get(id).parent; } return false; };
    const kids = p => g.nodes.filter(n => n.parent === p && boxes[n.id]), carry = (id, k, d) => { for (const n of g.nodes) if (boxes[n.id] && inside(n.id, id)) boxes[n.id][k] += d; };
    const M = cx.dir === 'down' ? 1 : 0, C = 1 - M;
    const mid = (r, k) => r[k] + r[k + 2] / 2;
    function open(parent, k, cut, d, except) { for (const n of kids(parent)) if (n.id !== except && mid(boxes[n.id], k) > cut) carry(n.id, k, d); if (parent) grow(parent); }
    function grow(id) { const r = boxes[id], ks = kids(id).map(n => boxes[n.id]); if (!ks.length) return; const top = PADC + (by.get(id).label ? TITLEC : 0);
      for (const k of [0, 1]) { const end = Math.max(...ks.map(q => q[k] + q[k + 2])) + PADC, more = end - r[k] - r[k + 2]; if (more > .5) { const old = r[k] + r[k + 2]; const p = by.get(id).parent; r[k + 2] += more; for (const n of kids(p)) if (n.id !== id && boxes[n.id][k] >= old - 1) carry(n.id, k, more); }
        const start = Math.min(...ks.map(q => q[k])) - (k ? top : PADC), less = r[k] - start; if (less > .5) { const p = by.get(id).parent, old = r[k]; r[k] -= less; r[k + 2] += less; for (const n of kids(p)) if (n.id !== id && boxes[n.id][k] + boxes[n.id][k + 2] <= old + 1) carry(n.id, k, -less); } }
      if (by.get(id).parent) grow(by.get(id).parent); }
    const fresh = g.nodes.filter(n => !boxes[n.id]); if (fresh.some(n => n.container || n.parent && !boxes[n.parent])) return hold(cx, prev, g);
    for (const n of fresh) {
      const s = [n.w, n.h], rel = o => { let b = o; return boxes[b]; };
      const pre = g.edges.filter(e => e.t === n.id && boxes[e.s]).map(e => rel(e.s)), post = g.edges.filter(e => e.s === n.id && boxes[e.t]).map(e => rel(e.t)), sib = () => kids(n.parent).map(x => boxes[x.id]), home = n.parent && boxes[n.parent];
      const links = [...pre, ...post]; const lo0 = home ? home[M] + PADC + (M ? TITLEC : 0) : -Infinity;
      let a = Math.max(lo0, pre.length ? Math.max(...pre.map(r => r[M] + r[M + 2])) + GAP : -Infinity), b = post.length ? Math.min(...post.map(r => r[M])) - GAP - s[M] : Infinity;
      if (a === -Infinity) a = isFinite(b) ? b : Math.min(...sib().map(r => r[M]));
      const inHome = home ? home[M] + home[M + 2] - PADC - s[M] : Infinity; if (a > inHome) a = Math.max(lo0, inHome); // the source sits beyond this Container
      const only = post.length && pre.length && g.edges.some(e => e.t === n.id) && !(b >= a) && post.every(r => r[M] + r[M + 2] / 2 > Math.max(...pre.map(q => q[M] + q[M + 2] / 2)));
      let x = a; const y0 = (links.length ? links.reduce((t, r) => t + mid(r, C), 0) / links.length : mid(sib()[0] || home, C)) - s[C] / 2;
      if (only) { const cut = Math.max(...pre.map(r => r[M] + r[M + 2])) , at = x; open(n.parent, M, Math.max(cut, at - GAP), a - b, null); // siblings beyond the cut
        const still = post.filter(r => r[M] < at + s[M] + GAP - 1); if (still.length && n.parent) { /* the target is in another Container, already pushed by grow() */ } }
      else if (isFinite(b) && b > a) x = Math.min(b, a + (pre.length ? 0 : b - a));
      const mk = (u, v) => { const r = [0, 0, n.w, n.h]; r[M] = u; r[C] = v; return r; }, touch = (r, q, m) => r[0] < q[0] + q[2] + m && q[0] < r[0] + r[2] + m && r[1] < q[1] + q[3] + m && q[1] < r[1] + r[3] + m;
      const clash = v => sib().some(q => touch(mk(x, v), q, GAP - 1));
      const loC = home ? home[C] + PADC + (C ? TITLEC : 0) : -Infinity, hiC = home ? home[C] + home[C + 2] - PADC - s[C] : Infinity, want = Math.min(Math.max(y0, loC), Math.max(loC, hiC));
      let best = null; for (let d = 0; d <= 160 && best === null; d += 4) for (const v of [want + d, want - d]) if (v >= loC && v <= hiC && !clash(v)) { best = v; break; }
      if (best === null) { // no free place in this column: open one across, below the Node in the way
        const col = sib().filter(q => q[M] < x + s[M] + GAP - 1 && x < q[M] + q[M + 2] + GAP - 1).sort((p, q) => p[C] - q[C]); const above = col.filter(q => mid(q, C) <= want + s[C] / 2).at(-1) || col[0];
        best = above[C] + above[C + 2] + GAP; const next = Math.min(...col.filter(q => q[C] > above[C]).map(q => q[C]), Infinity), need = best + s[C] + GAP - next; if (need > 0) open(n.parent, C, next, need); }
      boxes[n.id] = mk(x, best); if (n.parent) grow(n.parent);
    }
    return reroute(cx, prev, g, boxes);
  }

  // Every arrangement of the Timeline. `re` holds the names of the steps where the author asked for a new layout.
  function solve(d, engine, how, ins, re = new Set(), dir) {
    // `re` may also be a Map from step name to the engine used from that new layout onwards.
    const cx = { engine, dir: dir ?? d.dir }, use = g => { if (re instanceof Map && re.has(g.name)) cx.engine = re.get(g.name); }, change = { hold, room }[how], base = story(d, false), out = [];
    base.forEach((g, i) => { use(g); out.push(i === 0 ? again(cx, null, g) : how === 'again' || re.has(g.name) ? again(cx, out[i - 1], g) : change(cx, out[i - 1], g)); });
    cx.engine = engine; base.slice(0, d.insert[2]).forEach(use);
    if (!ins) return out;
    const list = story(d, true), j = d.insert[2];
    if (how === 'again') { const o = []; list.forEach((g, i) => o.push(again(cx, o[i - 1] || null, g))); return o; }
    // An early insert: put the new Node into each later arrangement as it was saved, disturbing each as little as possible.
    const res = out.slice(0, j); let i = j; while (i < base.length) { let z = i; while (z + 1 < base.length && !re.has(base[z + 1].name)) z++; // stretch without a new layout
        const first = i === j ? j - 1 : i, tgt = q => list[q + 1], fresh = list[j].nodes.filter(n => !base[j - 1].nodes.some(x => x.id === n.id)).map(n => n.id);
        const startsNew = re.has(base[i].name); const from = startsNew ? i : first;
        if (i === j && startsNew) res.push(change(cx, out[j - 1], list[j])); use(base[i]);
        if (how === 'hold') { const last = hold(cx, out[z], tgt(z)), at = Object.fromEntries(fresh.map(f => [f, last.out.boxes[f]]));
          for (let q = from; q <= z; q++) res.push(q === z ? last : hold(cx, out[q], tgt(q), at)); }
        else for (let q = from; q <= z; q++) res.push(room(cx, out[q], tgt(q)));
        i = z + 1; }
    return res;
  }
  return { solve };
}
function moved(a, b) { const ids = b.g.nodes.filter(n => !n.container && a.out.boxes[n.id]).map(n => n.id), c = (o, i, k) => o.boxes[i][k] + o.boxes[i][k + 2] / 2; const d = ids.map(i => Math.hypot(c(b.out, i, 0) - c(a.out, i, 0), c(b.out, i, 1) - c(a.out, i, 1)));
  let flips = 0, pairs = 0; for (let i = 0; i < ids.length; i++) for (let j = i + 1; j < ids.length; j++) { pairs++; const f = k => { const u = c(a.out, ids[i], k) - c(a.out, ids[j], k), v = c(b.out, ids[i], k) - c(b.out, ids[j], k); return Math.abs(u) > 20 && Math.abs(v) > 20 && u * v < 0; }; if (f(0) || f(1)) flips++; }
  return { n: d.filter(x => x > 8).length, of: d.length, mean: Math.round(d.reduce((x, y) => x + y, 0) / (d.length || 1)), flips: pairs ? Math.round(100 * flips / pairs) : 0 }; }
if (typeof module !== 'undefined') module.exports = { makeOverTime, moved };
