// PROTOTYPE. node bundle-make-room.js: writes make-room.html, reusing the engines inside tala-or-shoal.html.
const fs = require('fs'), rd = f => fs.readFileSync(__dirname + '/' + f, 'utf8'), wasm = rd('tala-or-shoal.html').match(/id="wasm"[^>]*>([^<]*)</)[1];
const rows = JSON.parse(rd('ten-additions.json')), head = ['', 'Crossings', 'Edge length, px', 'Nodes moved per addition', 'Longest move, px', 'Pairs that changed order', 'Broken'];
const table = ['shoal', 'tala'].map(e => `<table><thead><tr>${head.map((h, i) => `<th scope="col">${i ? h : e === 'shoal' ? 'Shoal' : 'TALA'}</th>`).join('')}</tr></thead><tbody>${rows.filter(r => r.engine === e).map(r => `<tr${r.how === 'Make room' ? ' class="me"' : ''}><td>${r.how}</td><td>${r.x}</td><td>${r.len.toLocaleString('en')}</td><td>${r.mv}</td><td>${r.max.toLocaleString('en')}</td><td>${r.order}%</td><td>${r.broken}</td></tr>`).join('')}</tbody></table>`).join('');
const js = ['scenes.js', 'morph.js', 'make-room.js', 'situations.js'].map(rd).join('\n');
fs.writeFileSync(__dirname + '/make-room.html', rd('make-room-page.html').replace('/*TABLE*/', () => table).replace('/*SCENES*/', () => js).replace('/*WASM*/', () => wasm));
