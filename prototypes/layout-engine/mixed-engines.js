// One engine before the new layout at the last step, another after it, with and without the early insert.
const fs = require('fs'), z = require('zlib'), { DIAGRAMS, story } = require('./scenes.js'), { makeOverTime, moved } = require('./over-time.js');
const b = z.gunzipSync(Buffer.from(fs.readFileSync(__dirname + '/tala-or-shoal.html', 'utf8').match(/id="wasm"[^>]*>([^<]*)</)[1], 'base64'));
const m = new WebAssembly.Module(b), W = new WebAssembly.Instance(m, Object.fromEntries(WebAssembly.Module.imports(m).map(i => [i.module, {}]))).exports;
const call = r => { const i = new TextEncoder().encode(JSON.stringify(r)), p = W.buf(i.length); new Uint8Array(W.memory.buffer, p, i.length).set(i); const o = W.call(p, i.length), n = new DataView(W.memory.buffer).getUint32(o, true), t = new TextDecoder().decode(new Uint8Array(W.memory.buffer, o + 4, n)); W.release(o, n + 4); return JSON.parse(t); };
const T = makeOverTime(call, story), only = process.argv[2], pic = s => `${s.m.crossings}x ${s.m.bends}b ${Math.round(s.m.width)}x${Math.round(s.m.height)}` + (s.m.overlaps + s.m.escapes ? ` BAD ${s.m.overlaps}/${s.m.escapes}` : '');
const rows = [];
for (const d of DIAGRAMS.slice(0, 2)) for (const [a, b] of [['shoal', 'tala'], ['tala', 'shoal']]) for (const how of ['hold', 'room']) { const re = new Map([[d.steps.at(-1)[0], b]]), x = T.solve(d, a, how, false, re), y = T.solve(d, a, how, true, re), f = q => `${q.n}/${q.of} ${q.mean}px`; rows.push({ d: d.id, engines: a + ' > ' + b, how, last: pic(x[2]), 'last after insert': pic(y[3]), 'last moved by insert': f(moved(x[2], y[3])), errors: x.concat(y).filter(s => s.m.detached || s.m.unrouted).length }); }
console.table(rows);
