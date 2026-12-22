// How often does the rest stay in place? Every Node is removed once and added back once, per Diagram and seed.
const { run } = require('./probe.js'); const { DIAGRAMS, story } = require('./scenes.js');
const tot = {};
for (const d of DIAGRAMS) { const st = story(d).at(-1), full = { nodes: st.nodes, edges: st.edges };
  for (const n of full.nodes.filter(n => !n.container)) { const sib = full.nodes.filter(m => m.parent === n.parent); if (n.parent && sib.length < 2) continue;
    const less = { nodes: full.nodes.filter(m => m.id !== n.id), edges: full.edges.filter(e => e.s !== n.id && e.t !== n.id) };
    for (const [engine, modes] of [['tala', ['fresh', 'close', 'hold', 'place']], ['shoal', ['fresh', 'close', 'place']]]) for (const seed of engine === 'tala' ? [1, 2, 3] : [0]) for (const [kind, a, b] of [['add', less, full], ['remove', full, less]]) {
      const base = run({ engine, mode: 'fresh', dir: d.dir, seeds: [seed], ...a }); if (base.error) { (tot['ERR ' + engine] ??= []).push(base.error); continue; }
      for (const mode of modes) { const key = [d.id === 'ref' ? 'small' : d.id === 'ref30' ? 'ref30' : 'others', kind, engine, mode].join(' '); const T = tot[key] ??= { n: 0, still: 0, most: 0, share: 0, mean: 0, flips: 0, over: 0, cross: 0, base: 0, err: 0, thru: 0, lab: 0 };
        const r = run({ engine, mode, dir: d.dir, seeds: [seed], ...b, prev: { ...a, out: base.out } }); T.n++; if (r.error) { T.err++; T.e = r.error; continue; } const m = r.metrics;
        T.still += m.moved === 0; T.most += m.moved > m.survivors / 2; T.share += m.moved / m.survivors; T.mean += m.mean_move; T.flips += m.flips / Math.max(1, m.pairs); T.over += (m.overlaps + m.escapes) > 0; T.cross += m.crossings; T.thru += m.through_nodes > 0; T.lab += m.label_hits > 0; } } } }
const rows = Object.entries(tot).map(([k, t]) => t.n ? { case: k, runs: t.n, 'none moved %': Math.round(100 * t.still / t.n), 'over half moved %': Math.round(100 * t.most / t.n), 'mean px': Math.round(t.mean / t.n), 'order flips %': Math.round(100 * t.flips / t.n), 'runs with overlap %': Math.round(100 * t.over / t.n), crossings: (t.cross / t.n).toFixed(1), 'through %': Math.round(100 * t.thru / t.n), 'label hit %': Math.round(100 * t.lab / t.n), errors: t.err + (t.e ? ' ' + t.e.slice(0, 40) : '') } : { case: k, runs: t.length, errors: t[0] });
console.table(rows); require('fs').writeFileSync(__dirname + '/freq.json', JSON.stringify(rows, null, 1));
