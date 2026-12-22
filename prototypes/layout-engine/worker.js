// The ticket's question: how often does TALA rearrange the reference Scene at each step? 20 single seeds and the default three.
const { run } = require('./probe.js'); const { DIAGRAMS, story } = require('./scenes.js'); const st = story(DIAGRAMS[0]);
for (const dir of ['right', '']) for (const mode of ['fresh', 'close']) { const n = [0, 0], m = [0, 0], f = [0, 0], S = [...Array(20)].map((_, i) => [i + 1]);
  for (const seeds of S) { let p = null; st.forEach((g, i) => { const r = run({ engine: 'tala', mode: p ? mode : 'fresh', dir, seeds, nodes: g.nodes, edges: g.edges, prev: p }); if (i) { n[i - 1] += r.metrics.moved > 0; m[i - 1] += r.metrics.mean_move / 20; f[i - 1] += r.metrics.flips > 0; } p = { nodes: g.nodes, edges: g.edges, out: r.out }; }); }
  console.log(dir || 'none', mode, 'cache: something moved', n[0] + '/20', Math.round(m[0]) + 'px', 'order changed', f[0], '| worker:', n[1] + '/20', Math.round(m[1]) + 'px', 'order changed', f[1]); }
