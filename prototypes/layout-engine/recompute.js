// PROTOTYPE. Turns a list of steps into one request for the Rust planner, and runs it natively. Shared with the page.
(function (root) {
// `before`: the same steps as the author has them, fitted in by Make room. Positions put by hand come from there.
function planRequest(list, engine, dir, before, opt = {}, more = {}) {
  const xy = (i, id) => before[i].out.boxes[id].slice(0, 2), last = before.at(-1).out.boxes;
  return { plan: { engine, dir, steps: list.map((g, i) => ({ nodes: g.nodes, edges: g.edges, still: !!g.still, at: Object.fromEntries(Object.keys(g.drag || {}).map(id => [id, xy(i, id)])) })), hold: Object.fromEntries(Object.keys(list[0].hold || {}).map(id => [id, xy(0, id)])), grown: last, opt, ...more } };
}
const toSteps = (list, r, cx) => { const hand = {}; return r.steps.map((o, i) => { Object.assign(hand, i ? {} : list[0].hold); for (const id in list[i].drag || {}) hand[id] = 'placed'; return { g: list[i], out: o, m: r.metrics[i], hand: { ...hand }, was: {}, notes: [], cx: { ...cx } }; }); };
if (typeof module !== 'undefined') { const { spawnSync } = require('child_process'); const runMany = reqs => spawnSync(__dirname + '/target/release/layout-prototype', { input: reqs.map(r => JSON.stringify(r)).join('\n') + '\n', maxBuffer: 1 << 30 }).stdout.toString().trim().split('\n').map(l => JSON.parse(l)); module.exports = { planRequest, toSteps, runMany }; }
else Object.assign(root, { planRequest, toSteps });
})(typeof window === 'undefined' ? globalThis : window);
