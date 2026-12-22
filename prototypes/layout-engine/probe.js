const { execFileSync } = require('child_process'); const { DIAGRAMS, story } = require('./scenes.js');
const bin = __dirname + '/target/release/layout-prototype';
const run = r => JSON.parse(execFileSync(bin, { input: JSON.stringify(r), maxBuffer: 1 << 28, stdio: ['pipe', 'pipe', 'ignore'] }));
module.exports = { run };
if (require.main === module) for (const d of DIAGRAMS) for (const [engine, mode] of [['tala', 'fresh'], ['tala', 'close'], ['tala', 'hold'], ['tala', 'place'], ['shoal', 'fresh'], ['shoal', 'close'], ['shoal', 'place']]) {
  let prev = null;
  for (const st of story(d)) {
    const t = performance.now(); const r = run({ engine, mode: prev ? mode : 'fresh', dir: d.dir, seeds: [1, 2, 3], nodes: st.nodes, edges: st.edges, prev });
    const ms = performance.now() - t;
    if (r.error) { console.log(d.id, engine, mode, st.name, 'ERROR', r.error.slice(0, 200)); break; }
    const m = r.metrics;
    console.log([d.id.padEnd(6), engine, mode.padEnd(5), st.name.padEnd(16), `x${m.crossings} thru${m.through_nodes} ovl${m.overlaps} esc${m.escapes} lab${m.label_hits} bends${m.bends} det${m.detached} unr${m.unrouted} ${m.width | 0}x${m.height | 0}`, prev ? `moved ${m.moved}/${m.survivors} mean ${m.mean_move | 0} flips ${m.flips}/${m.pairs} kept ${m.routes_kept}/${m.routes_both}` : '', `${ms | 0}ms`, r.out.note].join('  '));
    prev = { nodes: st.nodes, edges: st.edges, out: r.out };
  }
}
