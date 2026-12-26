// PROTOTYPE. node export.js <layout-engine folder of prototype/plan-arrangement, built> > scene.json
// Runs the real planner on the 30-Node reference Scene, once with each engine, and keeps boxes, routes and labels.
const { spawnSync, execFileSync } = require('child_process'), dir = process.argv[2], { DIAGRAMS, story } = require(dir + '/scenes.js');
const plan = e => JSON.parse(spawnSync(dir + '/target/release/layout-prototype', { input: execFileSync('node', [dir + '/one.js', 'ref30', e]) }).stdout.toString()).steps;
const s = story(DIAGRAMS.find(d => d.id === 'ref30'), false), shoal = plan('shoal'), tala = plan('tala'), r = x => Math.round(x * 100) / 100;
const pic = (name, g, o) => ({ name, boxes: Object.fromEntries(Object.entries(o.boxes).map(([k, v]) => [k, v.map(r)])), routes: Object.fromEntries(Object.entries(o.routes).map(([k, v]) => [k, v.map(p => p.map(r))])), labels: Object.fromEntries(Object.entries(o.labels).filter(([, v]) => v).map(([k, v]) => [k, v.map(r)])), edges: g.edges.map(e => e.id) });
const last = s.at(-1);
console.log(JSON.stringify({ nodes: last.nodes.map(n => ({ id: n.id, label: n.label, parent: n.parent || null, container: n.container })), edges: last.edges, steps: [...s.map((g, i) => pic(g.name, g, shoal[i])), pic('Rearrange: Compact', last, tala[2])] }));
