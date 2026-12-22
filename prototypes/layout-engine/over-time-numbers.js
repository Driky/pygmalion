// Every way of treating a change, on every Diagram, with and without the early insert. Uses the engines inside tala-or-shoal.html.
const fs = require('fs'), z = require('zlib'), { DIAGRAMS, story } = require('./scenes.js'), { makeOverTime, moved } = require('./over-time.js');
const b = z.gunzipSync(Buffer.from(fs.readFileSync(__dirname + '/tala-or-shoal.html', 'utf8').match(/id="wasm"[^>]*>([^<]*)</)[1], 'base64'));
const m = new WebAssembly.Module(b), W = new WebAssembly.Instance(m, Object.fromEntries(WebAssembly.Module.imports(m).map(i => [i.module, {}]))).exports;
const call = r => { const i = new TextEncoder().encode(JSON.stringify(r)), p = W.buf(i.length); new Uint8Array(W.memory.buffer, p, i.length).set(i); const o = W.call(p, i.length), n = new DataView(W.memory.buffer).getUint32(o, true), t = new TextDecoder().decode(new Uint8Array(W.memory.buffer, o + 4, n)); W.release(o, n + 4); return JSON.parse(t); };
const T = makeOverTime(call, story), only = process.argv[2], pic = s => `${s.m.crossings}x ${s.m.bends}b ${Math.round(s.m.width)}x${Math.round(s.m.height)}` + (s.m.overlaps + s.m.escapes ? ` BAD ${s.m.overlaps}/${s.m.escapes}` : '');
const rows = []; for (const d of DIAGRAMS) if (!only || d.id === only) for (const engine of ['shoal', 'tala']) for (const [name, how, re] of [['again', 'again', 0], ['hold', 'hold', 0], ['room', 'room', 0], ['hold + again at last', 'hold', 1], ['room + again at last', 'room', 1]]) {
  try { const R = new Set(re ? [d.steps.at(-1)[0]] : []), a = T.solve(d, engine, how, false, R), c = T.solve(d, engine, how, true, R), f = x => `${x.n}/${x.of} ${x.mean}px ${x.flips}%`;
    rows.push({ d: d.id, engine, name, 'step 1>2': f(moved(a[0], a[1])), 'step 2>3': f(moved(a[1], a[2])), 'last': pic(a[2]), 'insert step': f(moved(c[0], c[1])), 'last after insert': pic(c[3]), 'last moved by insert': f(moved(a[2], c[3])) });
  } catch (e) { rows.push({ d: d.id, engine, name, last: String(e.message).slice(0, 60) }); } }
console.table(rows);
