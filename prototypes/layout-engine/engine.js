// PROTOTYPE. Runs both engines in Node, from the WebAssembly inside tala-or-shoal.html.
const fs = require('fs'), z = require('zlib');
const b = z.gunzipSync(Buffer.from(fs.readFileSync(__dirname + '/tala-or-shoal.html', 'utf8').match(/id="wasm"[^>]*>([^<]*)</)[1], 'base64'));
const m = new WebAssembly.Module(b), W = new WebAssembly.Instance(m, Object.fromEntries(WebAssembly.Module.imports(m).map(i => [i.module, {}]))).exports;
const stat = { n: 0, ms: 0 };
const call = r => { const t0 = performance.now(), i = new TextEncoder().encode(JSON.stringify(r)), p = W.buf(i.length); new Uint8Array(W.memory.buffer, p, i.length).set(i); const o = W.call(p, i.length), n = new DataView(W.memory.buffer).getUint32(o, true), t = new TextDecoder().decode(new Uint8Array(W.memory.buffer, o + 4, n)); W.release(o, n + 4); stat.n++; stat.ms += performance.now() - t0; return JSON.parse(t); };
module.exports = { call, stat };
