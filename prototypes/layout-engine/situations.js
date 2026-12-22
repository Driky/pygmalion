// PROTOTYPE. What the page can show: the six Diagrams with their early insert, plus the cases that were never tested.
const SITUATIONS = (() => {
  const by = i => DIAGRAMS.find(d => d.id === i), all = DIAGRAMS.map(d => ({ id: d.id, name: d.name, note: d.note, dir: d.dir, list: ins => story(d, ins), j: d.insert[2] }));
  const steps = (i, more) => { let s = story(by(i), false).at(-1); s = { nodes: s.nodes, edges: s.edges }; const out = [{ name: 'Start', ...s, ...(more.hold ? { hold: more.hold } : {}) }]; for (const [name, f, extra] of more.steps) { s = f(s); out.push({ name, ...s, ...extra }); } return out; };
  const txt = t => s => apply(s, t), set = (id, v) => s => ({ ...s, nodes: s.nodes.map(n => n.id === id ? { ...n, ...v } : n) }), same = s => ({ ...s });
  const one = (id, name, note, i, more) => ({ id, name, note, dir: 'right', list: () => steps(i, more) });
  // the first of the random orders in many-changes-2.js
  let seed = 7; const rnd = () => (seed = seed * 16807 % 2147483647) / 2147483647, full = story(by('ref30'), false).at(-1), gone = full.nodes.filter(n => !n.container).sort(() => rnd() - .5).slice(0, 10).map(n => n.id);
  const ten = () => Array.from({ length: 11 }, (_, k) => { const g = new Set(gone.slice(k)); return { name: k ? '+ ' + gone[k - 1] : 'Start', nodes: full.nodes.filter(n => !g.has(n.id)), edges: full.edges.filter(e => !g.has(e.s) && !g.has(e.t)) }; });
  return [...all.slice(0, 2),
    one('hand', 'Placed and Pinned', 'users is Pinned and billing is Placed from the start (blue). Neither may move, except that Rearrange may move billing.', 'ref30', { hold: { users: 'pinned', billing: 'placed' }, steps: [['api grows', set('api', { w: 220, h: 130 })], ['orders grows', set('orders', { w: 180, h: 90 })], ['Drag search by hand', same, { drag: { search: [-60, 110] } }], ['Add ranking', txt('+ core.ranking; + core.api -> core.ranking; + core.ranking -> core.search')]] }),
    one('remove', 'Removals', 'A removed Node leaves its gap open. A Node that returns takes its old place if it is free.', 'ref30', { steps: [['Remove orders', txt('- core.orders')], ['Remove metrics', txt('- ops.metrics')], ['Add tracing', txt('+ ops.traces; + core -> ops.traces')], ['orders returns', txt('+ core.orders; + core.api -> core.orders; + core.orders -> data.db; + core.orders -> core.billing: charge; + core.orders -> async.queue: events')]] }),
    one('container', 'Changing Container', 'The new Container grows. The old one keeps its size.', 'ref30', { steps: [['search moves to Data', set('search', { parent: 'data' })], ['notify moves to Async', set('notify', { parent: 'async' })], ['cdn moves into Edge', set('cdn', { parent: 'edge' })], ['worker leaves Async', set('worker', { parent: undefined })]] }),
    one('size', 'Changing size', 'Neighbours move once, to where they belong at the final size.', 'ref30', { steps: [['api grows', set('api', { w: 220, h: 120 })], ['db grows tall', set('db', { w: 110, h: 170 })], ['queue widens', set('queue', { w: 200, h: 44 })], ['api shrinks back', set('api', { w: 84, h: 44 })]] }),
    { id: 'ten', name: '10 additions', note: 'One of the 20 random orders behind the table below.', dir: 'right', list: ten }, ...all.slice(2)];
})();
if (typeof module !== 'undefined') module.exports = { SITUATIONS };
