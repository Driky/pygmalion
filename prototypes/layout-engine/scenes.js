// PROTOTYPE. The Diagrams, as a tiny text notation: "a.b.c" is c inside b inside a.
// Each step adds (+) or removes (-) Nodes and Edges. Edge: "a -> b: label".
const NODE_H = 44, CH = 7.4;
const DIAGRAMS = [
  { id: 'ref', name: 'Reference Scene', dir: 'right', note: 'The small version from "What Pygmalion does better".',
    steps: [
      ['Start', 'client -> api; api -> db; api -> queue'],
      ['Add cache', '+ api -> cache; + cache -> db'],
      ['Add worker', '+ queue -> worker: jobs; + worker -> db'],
    ],
    insert: ['Insert gateway early', '- client -> api; + client -> gateway; + gateway -> api', 1] },
  { id: 'ref30', name: 'Reference Scene, 30 Nodes', dir: 'right', note: 'The same story at real size: Containers, labels, Edges across borders.',
    steps: [
      ['Start', `web; mobile; partner; cdn; edge[Edge]; edge.waf; edge.lb[load balancer]; core[Services]; core.api; core.auth; core.users; core.orders; core.billing; core.search; core.notify; data[Data]; data.db; data.replica; data.index; data.blobs; async[Async]; async.queue; async.dlq[dead letters]; ops[Observability]; ops.logs; ops.metrics; ops.alerts; stripe; email; sms;
        web -> cdn; mobile -> edge.waf; partner -> edge.waf: API key; cdn -> edge.waf; edge.waf -> edge.lb; edge.lb -> core.api; core.api -> core.auth: verify; core.api -> core.users; core.api -> core.orders; core.api -> core.search; core.orders -> core.billing: charge; core.billing -> stripe; core.users -> data.db; core.orders -> data.db; core.search -> data.index; core.users -> data.blobs: avatars; data.db -> data.replica: replicate; core.orders -> async.queue: events; async.queue -> async.dlq: failed; core.notify -> email; core.notify -> sms; async.queue -> core.notify; core -> ops.logs: logs; core -> ops.metrics; ops.metrics -> ops.alerts`],
      ['Add cache', '+ data.cache; + core.api -> data.cache; + data.cache -> data.db: miss'],
      ['Add worker', '+ async.worker; + async.queue -> async.worker: jobs; + async.worker -> data.db; + async.worker -> data.blobs'],
    ],
    insert: ['Insert gateway early', '- edge.lb -> core.api; + edge.gateway; + edge.lb -> edge.gateway; + edge.gateway -> core.api', 1] },
  { id: 'vpc', name: 'Cloud network', dir: 'right', note: 'Three levels of Containers. Several Edges end on a Container.',
    steps: [
      ['Start', `users; dns; vpc[VPC]; vpc.pub[Public subnet]; vpc.pub.alb[ALB]; vpc.pub.nat[NAT]; vpc.priv[Private subnet]; vpc.priv.asg[Auto scaling]; vpc.priv.asg.web1[web 1]; vpc.priv.asg.web2[web 2]; vpc.priv.redis; vpc.db[Data subnet]; vpc.db.primary; vpc.db.standby; s3[S3]; watch[CloudWatch];
        users -> dns: resolve; users -> vpc.pub.alb: HTTPS; vpc.pub.alb -> vpc.priv.asg: round robin; vpc.priv.asg -> vpc.priv.redis: sessions; vpc.priv.asg -> vpc.db.primary: SQL; vpc.db.primary -> vpc.db.standby: sync; vpc.priv -> vpc.pub.nat: egress; vpc.pub.nat -> s3; vpc -> watch: metrics`],
      ['Add web 3', '+ vpc.priv.asg.web3[web 3]'],
      ['Add bastion', '+ admin; + vpc.pub.bastion; + admin -> vpc.pub.bastion: SSH; + vpc.pub.bastion -> vpc.priv.asg'],
    ],
    insert: ['Insert firewall early', '- users -> vpc.pub.alb; + firewall; + users -> firewall: HTTPS; + firewall -> vpc.pub.alb', 1] },
  { id: 'ci', name: 'Delivery pipeline', dir: 'right', note: 'Long labels, a fan-out that joins again, and a loop back.',
    steps: [
      ['Start', 'dev; repo; build; unit[unit tests]; e2e[e2e tests]; registry; staging; prod; dev -> repo: git push; repo -> build: webhook; build -> unit; build -> e2e; unit -> registry: on success; e2e -> registry: on success; registry -> staging: deploy; staging -> prod: manual approval; prod -> dev: incident report'],
      ['Add scan', '+ scan[security scan]; + build -> scan; + scan -> registry: no criticals'],
      ['Add canary', '- staging -> prod; + canary; + staging -> canary: 5% of traffic; + canary -> prod: manual approval; + canary -> staging: roll back'],
    ],
    insert: ['Insert lint early', '- repo -> build; + lint; + repo -> lint: webhook; + lint -> build', 1] },
  { id: 'events', name: 'Event-driven shop', dir: 'right', note: 'One busy hub, many neighbours, two Edges between the same Nodes.',
    steps: [
      ['Start', 'shop[Shop]; shop.cart; shop.checkout; bus[event bus]; stock; shipping; invoices; mailer; analytics; shop.cart -> shop.checkout; shop.checkout -> bus: OrderPlaced; bus -> stock: OrderPlaced; stock -> bus: StockReserved; bus -> shipping: StockReserved; bus -> invoices; bus -> mailer; bus -> analytics: all events'],
      ['Add fraud', '+ fraud[fraud check]; + bus -> fraud: OrderPlaced; + fraud -> bus: OrderApproved'],
      ['Add warehouse', '+ wh[Warehouse]; + wh.picker; + wh.robot; + shipping -> wh: pick list; + wh.picker -> wh.robot'],
    ],
    insert: ['Insert payments early', '+ payments; + shop.checkout -> payments: authorise; + payments -> bus: PaymentTaken', 1] },
  { id: 'free', name: 'No direction: login flow', dir: '', note: 'No flow direction is set, so TALA is free to place Nodes all round. Shoal always needs one.',
    steps: [
      ['Start', 'browser; app; idp[identity provider]; mfa; session[session store]; audit; browser -> app: login; app -> idp: redirect; idp -> mfa: challenge; mfa -> browser: code; idp -> app: token; app -> session; app -> audit'],
      ['Add risk engine', '+ risk[risk engine]; + idp -> risk: score; + risk -> mfa: step up'],
      ['Add directory', '+ ldap[directory]; + idp -> ldap: lookup; + ldap -> audit'],
    ],
    insert: ['Insert proxy early', '- browser -> app; + proxy; + browser -> proxy: login; + proxy -> app', 1] },
];
function apply(state, text) {
  const nodes = new Map(state.nodes.map(n => [n.id, n])), edges = new Map(state.edges.map(e => [e.id, e]));
  const label = {};
  const node = (path) => {
    const parts = path.trim().match(/[^.\[\]]+(\[[^\]]*\])?/g); let parent;
    for (const raw of parts) {
      const [, id, , lab] = raw.trim().match(/^([^\[]+)(\[([^\]]*)\])?$/); const name = lab || id;
      if (!nodes.has(id)) nodes.set(id, { id, label: name, w: Math.round(Math.max(84, name.length * CH + 32)), h: NODE_H, parent, container: false });
      if (parent && !nodes.get(parent).container) nodes.set(parent, { ...nodes.get(parent), container: true, w: 0, h: 0 });
      parent = id;
    }
    return parent;
  };
  for (let part of text.split(';').map(s => s.trim()).filter(Boolean)) {
    const del = part[0] === '-' && part[1] === ' '; part = part.replace(/^[+-] /, '');
    if (part.includes('->')) {
      const [ends, ...lab] = part.split(':'); const [s, t] = ends.split('->').map(x => x.trim());
      const a = del ? s.split('.').pop() : node(s), b = del ? t.split('.').pop() : node(t), id = a + '>' + b;
      if (del) edges.delete(id); else edges.set(id, { id, s: a, t: b, label: lab.join(':').trim() });
    } else if (del) {
      const id = part.split('.').pop(); const gone = new Set([id]); let n; do { n = gone.size; nodes.forEach(x => gone.has(x.parent) && gone.add(x.id)); } while (gone.size > n);
      gone.forEach(g => nodes.delete(g)); edges.forEach((e, k) => (gone.has(e.s) || gone.has(e.t)) && edges.delete(k));
    } else node(part);
  }
  return { nodes: [...nodes.values()], edges: [...edges.values()] };
}
function story(d, inserted) {
  let list = d.steps.slice(); if (inserted) list.splice(d.insert[2], 0, d.insert);
  let st = { nodes: [], edges: [] }; return list.map(([name, text]) => ({ name, ...(st = apply(st, text)) }));
}
if (typeof module !== 'undefined') module.exports = { DIAGRAMS, apply, story };
