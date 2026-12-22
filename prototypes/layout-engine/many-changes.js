// How the picture gets worse: take 10 Nodes out of the last step, lay out, then add them back one Transition at a time.
const fs = require('fs'), z = require('zlib'), { DIAGRAMS, story } = require('./scenes.js'), { makeOverTime } = require('./over-time.js');
const b = z.gunzipSync(Buffer.from(fs.readFileSync(__dirname + '/tala-or-shoal.html', 'utf8').match(/id="wasm"[^>]*>([^<]*)</)[1], 'base64'));
const m = new WebAssembly.Module(b), W = new WebAssembly.Instance(m, Object.fromEntries(WebAssembly.Module.imports(m).map(i => [i.module, {}]))).exports;
const call = r => { const i = new TextEncoder().encode(JSON.stringify(r)), p = W.buf(i.length); new Uint8Array(W.memory.buffer, p, i.length).set(i); const o = W.call(p, i.length), n = new DataView(W.memory.buffer).getUint32(o, true), t = new TextDecoder().decode(new Uint8Array(W.memory.buffer, o + 4, n)); W.release(o, n + 4); return JSON.parse(t); };
const T = makeOverTime(call, (d) => d.list), full = story(DIAGRAMS[1], false).at(-1), leaf = full.nodes.filter(n => !n.container), res = {};
let seed = 7; const rnd = () => (seed = seed * 16807 % 2147483647) / 2147483647, RUNS = 8;
for (let run = 0; run < RUNS; run++) { const out = [...leaf].sort(() => rnd() - .5).slice(0, 10).map(n => n.id), list = [];
  for (let k = 0; k <= 10; k++) { const gone = new Set(out.slice(k)); list.push({ name: 's' + k, nodes: full.nodes.filter(n => !gone.has(n.id)), edges: full.edges.filter(e => !gone.has(e.s) && !gone.has(e.t)) }); }
  for (const engine of ['shoal', 'tala']) for (const how of ['again', 'hold', 'room']) { let a; try { a = T.solve({ dir: 'right', list, insert: [0, 0, 1] }, engine, how, false); } catch (e) { console.log(engine, how, e.message); continue; }
    for (const k of [0, 1, 2, 3, 5, 7, 10]) { const q = res[engine + ' ' + how + ' ' + k] ??= { x: 0, b: 0, len: 0, bad: 0, n: 0 }, s = a[k]; q.x += s.m.crossings; q.b += s.m.bends; q.bad += s.m.overlaps + s.m.escapes > 0; q.n++; for (const r of Object.values(s.out.routes)) for (let i = 1; i < r.length; i++) q.len += Math.hypot(r[i][0] - r[i - 1][0], r[i][1] - r[i - 1][1]); } } }
console.table(Object.entries(res).map(([k, q]) => ({ case: k, crossings: +(q.x / q.n).toFixed(1), bends: Math.round(q.b / q.n), 'edge length': Math.round(q.len / q.n), 'broken runs': q.bad + '/' + q.n })));
