//! What Pygmalion would have to write itself if it built on Shoal: hold Nodes that exist,
//! find room for new ones, and reroute only what changed (with Shoal's own router).
use crate::*;
use merman_layout_shoal::{self as s, Axis, NoopWorkControl, RoutePoint, RoutingStyle, Side, ortho};

const GAP: f64 = 36.0;

pub fn along(p: &[P], pct: f64) -> P {
    let len = |a: P, b: P| (a[0] - b[0]).hypot(a[1] - b[1]);
    let mut left = pct * p.windows(2).map(|w| len(w[0], w[1])).sum::<f64>();
    for w in p.windows(2) { let l = len(w[0], w[1]); if l >= left && l > 0.0 { let t = left / l; return [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t]; } left -= l; }
    p[p.len() - 1]
}
fn inside(req: &Req, id: &str, root: &str) -> bool { id == root || req.ancestors(id).iter().any(|a| a == root) }

/// Pinned Nodes go where the hand put them. A Container carries its contents.
pub fn apply_moves(req: &Req, old: &BTreeMap<String, R>) -> BTreeMap<String, R> {
    let mut b: BTreeMap<String, R> = old.iter().filter(|(k, _)| req.node(k).is_some()).map(|(k, v)| (k.clone(), *v)).collect();
    for (id, p) in &req.pins { if let Some(r) = b.get(id).copied() {
        let d = [p[0] - r[0], p[1] - r[1]];
        for n in &req.nodes { if inside(req, &n.id, id) { if let Some(q) = b.get_mut(&n.id) { q[0] += d[0]; q[1] += d[1]; } } }
    } }
    fit(req, &mut b);
    b
}
/// Containers grow, never shrink, to keep their contents inside.
fn fit(req: &Req, b: &mut BTreeMap<String, R>) {
    let mut order: Vec<&N> = req.nodes.iter().filter(|n| n.container).collect();
    order.sort_by_key(|n| std::cmp::Reverse(req.ancestors(&n.id).len()));
    for c in order { for n in &req.nodes { if n.parent.as_ref() == Some(&c.id) { if let (Some(k), Some(r)) = (b.get(&n.id).copied(), b.get(&c.id).copied()) {
        let top = PAD + if c.label.is_empty() { 0.0 } else { TITLE };
        let (x0, y0) = (r[0].min(k[0] - PAD), r[1].min(k[1] - top));
        let (x1, y1) = ((r[0] + r[2]).max(k[0] + k[2] + PAD), (r[1] + r[3]).max(k[1] + k[3] + PAD));
        b.insert(c.id.clone(), [x0, y0, x1 - x0, y1 - y0]);
    } } } }
}
fn touch(a: &R, b: &R, g: f64) -> bool { a[0] < b[0] + b[2] + g && b[0] < a[0] + a[2] + g && a[1] < b[1] + b[3] + g && b[1] < a[1] + a[3] + g }

pub fn stale_edges(req: &Req, prev: &Prev, boxes: &BTreeMap<String, R>) -> Vec<String> {
    let changed: Vec<&N> = req.nodes.iter().filter(|n| prev.out.boxes.get(&n.id).is_none_or(|r| { let q = boxes[&n.id]; (0..4).any(|i| (r[i] - q[i]).abs() > 0.5) })).collect();
    req.edges.iter().filter(|e| {
        let Some(r) = prev.out.routes.get(&e.id) else { return true };
        let ends = |id: &str| changed.iter().any(|c| c.id == id);
        ends(&e.s) || ends(&e.t) || changed.iter().any(|c| !c.container && !inside(req, &e.s, &c.id) && !inside(req, &e.t, &c.id) && r.windows(2).any(|w| metrics::seg_box(w[0], w[1], &boxes[&c.id], -6.0)))
    }).map(|e| e.id.clone()).collect()
}

pub fn hold(req: &Req) -> Result<Out, String> {
    let Some(prev) = &req.prev else { return Err("needs a previous arrangement".into()) };
    let mut boxes = apply_moves(req, &prev.out.boxes);
    // New Nodes, taken as whole blocks when a new Container brings contents with it.
    let fresh: Vec<&N> = req.nodes.iter().filter(|n| !boxes.contains_key(&n.id)).collect();
    let mut tops: Vec<&N> = fresh.iter().copied().filter(|n| n.parent.as_ref().is_none_or(|p| boxes.contains_key(p))).collect();
    while !tops.is_empty() {
        // Best connected to what is already placed goes first.
        let score = |n: &N, b: &BTreeMap<String, R>| req.edges.iter().filter(|e| (inside(req, &e.s, &n.id) && b.contains_key(&e.t)) || (inside(req, &e.t, &n.id) && b.contains_key(&e.s))).count();
        let i = (0..tops.len()).max_by_key(|i| (score(tops[*i], &boxes), usize::MAX - i)).unwrap();
        let n = tops.remove(i);
        place(req, n, &mut boxes, &prev.out.routes)?;
        fit(req, &mut boxes);
    }
    let stale = stale_edges(req, prev, &boxes);
    let mut out = Out { note: format!("{} Edges rerouted", stale.len()), boxes, ..Default::default() };
    for e in &req.edges { if !stale.contains(&e.id) { out.routes.insert(e.id.clone(), prev.out.routes[&e.id].clone()); if let Some(l) = prev.out.labels.get(&e.id) { out.labels.insert(e.id.clone(), *l); } } }
    if req.engine == "tala" { tala::route_on(req, &stale, &mut out)?; } else { route(req, &stale, &mut out)?; }
    Ok(out)
}

fn place(req: &Req, n: &N, boxes: &mut BTreeMap<String, R>, routes: &BTreeMap<String, Vec<P>>) -> Result<(), String> {
    let members: Vec<N> = req.nodes.iter().filter(|m| inside(req, &m.id, &n.id)).cloned().map(|mut m| { if m.id == n.id { m.parent = None; } m }).collect();
    let has = |id: &str| members.iter().any(|m| m.id == id);
    let sub = Req { nodes: members.clone(), edges: req.edges.iter().filter(|e| has(&e.s) && has(&e.t)).cloned().collect(), prev: None, pins: Default::default(), ..req.clone() };
    let block = if members.len() == 1 && !n.container { BTreeMap::from([(n.id.clone(), [0.0, 0.0, n.w, n.h])]) } else { crate::run(&Req { mode: "fresh".into(), ..sub })?.boxes };
    let me = block[&n.id];
    let links: Vec<(R, bool)> = req.edges.iter().filter_map(|e| match (has(&e.s), has(&e.t)) { (true, false) => Some((*boxes.get(&e.t)?, true)), (false, true) => Some((*boxes.get(&e.s)?, false)), _ => None }).collect();
    let home = n.parent.as_ref().and_then(|p| boxes.get(p)).copied();
    let sib: Vec<R> = req.nodes.iter().filter(|m| m.parent == n.parent && m.id != n.id).filter_map(|m| boxes.get(&m.id).copied()).collect();
    let up = n.parent.as_ref().and_then(|p| req.node(p));
    let beside: Vec<R> = up.map_or(vec![], |u| req.nodes.iter().filter(|m| m.parent == u.parent && m.id != u.id).filter_map(|m| boxes.get(&m.id).copied()).collect());
    let all = |k: usize| -> (f64, f64) { let v: Vec<&R> = if sib.is_empty() { home.iter().collect() } else { sib.iter().collect() }; (v.iter().map(|r| r[k]).fold(f64::MAX, f64::min), v.iter().map(|r| r[k] + r[k + 2]).fold(f64::MIN, f64::max)) };
    let ((x0, x1), (y0, y1)) = (all(0), all(1));
    let c = |r: &R| [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0];
    let down = req.dir == "down";
    let mut best = (f64::MAX, [0.0; 2]);
    // Rows and columns already in use, plus a coarse grid.
    let lines = |k: usize, a: f64, b: f64, size: f64| { let mut v: Vec<f64> = sib.iter().map(|r| r[k] + r[k + 2] / 2.0 - size / 2.0).collect(); let mut t = a - size - GAP * 2.0; while t <= b + GAP * 2.0 { v.push(t); t += 12.0; } v };
    let (xs, ys) = (lines(0, x0, x1, me[2]), lines(1, y0, y1, me[3]));
    for &x in &xs { for &y in &ys {
        let r = [x, y, me[2], me[3]];
        if sib.iter().any(|q| touch(&r, q, GAP - 1.0)) { continue; }
        let mut cost = 0.0;
        if let Some(h) = home { let t = PAD + TITLE; if x < h[0] + PAD || y < h[1] + t { continue; } cost += 2.0 * ((x + r[2] + PAD - h[0] - h[2]).max(0.0) + (y + r[3] + PAD - h[1] - h[3]).max(0.0));
            // The Container would grow: avoid pushing it into what stands next to it.
            let grown = [h[0], h[1], h[2].max(x + r[2] + PAD - h[0]), h[3].max(y + r[3] + PAD - h[1])];
            if (grown[2] > h[2] || grown[3] > h[3]) && beside.iter().any(|q| touch(&grown, q, 12.0) && !touch(&h, q, 12.0)) { cost += 4000.0; } }
        for (q, outgoing) in &links {
            let (a, b) = (c(&r), c(q));
            cost += (a[0] - b[0]).abs() + (a[1] - b[1]).abs();
            let k = if down { 1 } else { 0 };
            let ahead = if *outgoing { q[k] - r[k] - r[k + 2] } else { r[k] - q[k] - q[k + 2] };
            if ahead < GAP { cost += 160.0; }
            let j = 1 - k; if (a[j] - b[j]).abs() < 1.0 { cost -= 40.0; }
        }
        if links.is_empty() { cost += (x - x0).abs() + (y - y1 - GAP).abs(); }
        cost += 90.0 * routes.values().filter(|p| p.windows(2).any(|w| metrics::seg_box(w[0], w[1], &r, -8.0))).count() as f64;
        cost += 0.8 * ((x0 - x).max(0.0) + (x + r[2] - x1).max(0.0) + (y0 - y).max(0.0) + (y + r[3] - y1).max(0.0));
        if cost < best.0 { best = (cost, [x, y]); }
    } }
    if best.0 == f64::MAX { return Err(format!("no room for {}", n.id)); }
    for (id, r) in block { boxes.insert(id, [r[0] - me[0] + best.1[0], r[1] - me[1] + best.1[1], r[2], r[3]]); }
    Ok(())
}

fn route(req: &Req, ids: &[String], out: &mut Out) -> Result<(), String> {
    const LEAD: f64 = 16.0;
    let rp = |p: P, ax: Axis| RoutePoint::new(p[0], p[1], ax);
    let down = req.dir == "down";
    let mut used: Vec<P> = out.routes.values().flat_map(|r| [r[0], r[r.len() - 1]]).collect();
    for id in ids {
        let e = req.edges.iter().find(|e| &e.id == id).unwrap();
        let (a, b) = (out.boxes[&e.s], out.boxes[&e.t]);
        let gx = (b[0] - a[0] - a[2]).max(a[0] - b[0] - b[2]);
        let gy = (b[1] - a[1] - a[3]).max(a[1] - b[1] - b[3]);
        let horiz = if down { gy < 2.0 * LEAD && gx > gy } else { gx >= 2.0 * LEAD || gx > gy };
        let (sa, sb) = if horiz { if b[0] >= a[0] { (Side::Right, Side::Left) } else { (Side::Left, Side::Right) } } else if b[1] >= a[1] { (Side::Bottom, Side::Top) } else { (Side::Top, Side::Bottom) };
        let mut port = |r: R, side: Side, want: f64| -> P {
            let v = matches!(side, Side::Left | Side::Right);
            let (o, l) = if v { (r[1], r[3]) } else { (r[0], r[2]) };
            let at = |t: f64| match side { Side::Left => [r[0], t], Side::Right => [r[0] + r[2], t], Side::Top => [t, r[1]], Side::Bottom => [t, r[1] + r[3]] };
            let mut c: Vec<f64> = [0.5, 0.35, 0.65, 0.2, 0.8].iter().map(|f| o + l * f).collect();
            if want > o + 10.0 && want < o + l - 10.0 { c.insert(0, want); }
            let p = c.iter().map(|t| at(*t)).find(|p| used.iter().all(|u| (u[0] - p[0]).abs() + (u[1] - p[1]).abs() > 9.0)).unwrap_or(at(c[0]));
            used.push(p);
            p
        };
        let mid = |r: R| if horiz { r[1] + r[3] / 2.0 } else { r[0] + r[2] / 2.0 };
        let small = if horiz { if a[3] <= b[3] { mid(a) } else { mid(b) } } else if a[2] <= b[2] { mid(a) } else { mid(b) };
        let pa = port(a, sa, small);
        let pb = port(b, sb, if horiz { pa[1] } else { pa[0] });
        let push = |p: P, s: Side| match s { Side::Left => [p[0] - LEAD, p[1]], Side::Right => [p[0] + LEAD, p[1]], Side::Top => [p[0], p[1] - LEAD], Side::Bottom => [p[0], p[1] + LEAD] };
        let (qa, qb) = (push(pa, sa), push(pb, sb));
        let ax = if horiz { Axis::Horizontal } else { Axis::Vertical };
        let obst: Vec<s::Rect> = req.nodes.iter().filter(|n| !(n.container && (inside(req, &e.s, &n.id) || inside(req, &e.t, &n.id)) && n.id != e.s && n.id != e.t)).filter(|n| !(n.container && (n.id == e.s || n.id == e.t) && (inside(req, &e.s, &n.id) && inside(req, &e.t, &n.id)))).map(|n| { let r = out.boxes[&n.id]; s::Rect { x: r[0], y: r[1], width: r[2], height: r[3] } }).collect();
        let trails: Vec<Vec<RoutePoint>> = out.routes.values().map(|r| r.windows(2).enumerate().flat_map(|(i, w)| { let ax = if (w[0][0] - w[1][0]).abs() < 0.01 { Axis::Vertical } else { Axis::Horizontal }; if i == 0 { vec![rp(w[0], ax), rp(w[1], ax)] } else { vec![rp(w[1], ax)] } }).collect()).collect();
        let tr: Vec<&[RoutePoint]> = trails.iter().map(|t| t.as_slice()).collect();
        let span = [ortho::OrthogonalSpan { start: (rp(qa, ax), sa), end: (rp(qb, ax), sb) }];
        let mut path = None;
        for sep in [16.0, 4.0] {
            let mut rq = ortho::SpanRouteRequest::new(&obst, &span, sep); rq.trails = &tr; rq.parallel_spacing = 10.0; rq.routing = RoutingStyle::Orthogonal;
            path = ortho::route_spans(&rq, &mut NoopWorkControl).map_err(|e| format!("{e:?}"))?.remove(0);
            if path.is_some() { break; }
        }
        let mut pts = vec![pa];
        match path { Some(p) => pts.extend(p.iter().map(|k| [k.x, k.y])), None => { out.note += &format!(", no route for {id}"); pts.extend([qa, qb]) } }
        pts.push(pb);
        pts.dedup_by(|a, b| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 0.01);
        let mut i = 1;
        while i + 1 < pts.len() { let (a, b, c) = (pts[i - 1], pts[i], pts[i + 1]); if ((a[0] - b[0]).abs() < 0.01 && (b[0] - c[0]).abs() < 0.01) || ((a[1] - b[1]).abs() < 0.01 && (b[1] - c[1]).abs() < 0.01) { pts.remove(i); } else { i += 1; } }
        if !e.label.is_empty() {
            let (w, h) = label_size(&e.label);
            // Longest stretch first, then anywhere along the route that covers nothing.
            let mut spots: Vec<P> = vec![];
            let mut segs: Vec<(P, P)> = pts.windows(2).map(|w| (w[0], w[1])).collect();
            segs.sort_by(|a, b| { let f = |w: &(P, P)| (w.0[0] - w.1[0]).abs() * 1.5 + (w.0[1] - w.1[1]).abs(); f(b).total_cmp(&f(a)) });
            for f in [0.5, 0.3, 0.7] { for (a, b) in &segs { spots.push([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]); } }
            let clear = |c: &P| { let l = [c[0] - w / 2.0, c[1] - h / 2.0, w, h]; !req.nodes.iter().any(|n| !n.container && touch(&l, &out.boxes[&n.id], 2.0)) && !out.labels.values().any(|q| touch(&l, q, 2.0)) };
            let c = spots.iter().find(|c| clear(c)).copied().unwrap_or(spots[0]);
            out.labels.insert(id.clone(), [c[0] - w / 2.0, c[1] - h / 2.0, w, h]);
        }
        out.routes.insert(id.clone(), pts);
    }
    Ok(())
}

/// Shoal has no pins: lay out freely, line the result up with the pins, then push free Nodes off them.
pub fn around_pins(req: &Req, mode: &str) -> Result<Out, String> {
    let mut out = shoal::layout(&Req { pins: Default::default(), ..req.clone() }, mode)?;
    let base = Prev { nodes: req.nodes.clone(), edges: req.edges.clone(), out: out.clone() };
    let first: Vec<(P, P)> = req.pins.iter().filter_map(|(id, p)| out.boxes.get(id).map(|r| ([r[0], r[1]], *p))).collect();
    if first.is_empty() { return Ok(out); }
    let k = first.len() as f64;
    let d = [first.iter().map(|(a, b)| b[0] - a[0]).sum::<f64>() / k, first.iter().map(|(a, b)| b[1] - a[1]).sum::<f64>() / k];
    // One pin would only shift the whole drawing, so keep the drawing where the last one was.
    let d = if let Some(p) = &req.prev { let v: Vec<P> = out.boxes.iter().filter(|(i, _)| !req.pins.contains_key(*i)).filter_map(|(i, r)| p.out.boxes.get(i).map(|q| [q[0] - r[0], q[1] - r[1]])).collect(); if v.is_empty() { d } else { let m = |k: usize| { let mut w: Vec<f64> = v.iter().map(|p| p[k]).collect(); w.sort_by(f64::total_cmp); w[w.len() / 2] }; [m(0), m(1)] } } else { d };
    let mv = |p: &mut P| { p[0] += d[0]; p[1] += d[1]; };
    let mut b = base;
    for r in b.out.boxes.values_mut().chain(b.out.labels.values_mut()) { r[0] += d[0]; r[1] += d[1]; }
    for r in b.out.routes.values_mut() { r.iter_mut().for_each(mv); }
    let mut boxes = apply_moves(req, &b.out.boxes);
    for _ in 0..60 {
        let mut moved = false;
        for i in 0..req.nodes.len() { for j in 0..req.nodes.len() {
            let (p, q) = (&req.nodes[i], &req.nodes[j]);
            if i == j || p.parent != q.parent || req.pins.contains_key(&q.id) || (!req.pins.contains_key(&p.id) && i > j) { continue; }
            let (r, s) = (boxes[&p.id], boxes[&q.id]);
            if !touch(&r, &s, GAP * 0.6) { continue; }
            let g = GAP * 0.7;
            let opts = [[r[0] + r[2] + g - s[0], 0.0], [r[0] - g - s[0] - s[2], 0.0], [0.0, r[1] + r[3] + g - s[1]], [0.0, r[1] - g - s[1] - s[3]]];
            let m = opts.into_iter().min_by(|a, b| (a[0].abs() + a[1].abs()).total_cmp(&(b[0].abs() + b[1].abs()))).unwrap();
            for n in &req.nodes { if inside(req, &n.id, &q.id) { let t = boxes.get_mut(&n.id).unwrap(); t[0] += m[0]; t[1] += m[1]; } }
            moved = true;
        } }
        fit(req, &mut boxes);
        if !moved { break; }
    }
    let stale = stale_edges(req, &b, &boxes);
    out = b.out.clone();
    out.boxes = boxes;
    for id in &stale { out.routes.remove(id); out.labels.remove(id); }
    out.note = format!("{} Edges rerouted after making room", stale.len());
    route(req, &stale, &mut out)?;
    Ok(out)
}
