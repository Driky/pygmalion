// The same Diagrams through upstream D2 0.12.0 with TALA, as a check on the Rust port.
const { execFileSync } = require('child_process'), fs = require('fs'); const { DIAGRAMS, story } = require('./scenes.js');
const d2 = process.argv[2], out = process.argv[3];
for (const d of DIAGRAMS) story(d).forEach((st, i) => {
  const path = id => { const n = st.nodes.find(x => x.id === id); return (n.parent ? path(n.parent) + '.' : '') + '"' + id + '"'; };
  let s = d.dir ? `direction: ${d.dir}\n` : '';
  for (const n of st.nodes) s += `${path(n.id)}: "${n.label}"` + (n.container ? '\n' : ` {width: ${n.w}; height: ${n.h}}\n`);
  for (const e of st.edges) s += `${path(e.s)} -> ${path(e.t)}` + (e.label ? `: "${e.label}"` : '') + '\n';
  fs.writeFileSync(`${out}/${d.id}-${i}.d2`, s); execFileSync(d2, ['--layout=tala', '--theme=0', `${out}/${d.id}-${i}.d2`, `${out}/${d.id}-${i}.svg`], { stdio: 'ignore' });
});
