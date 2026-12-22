use crate::*;

#[derive(Clone, Debug, Default, Serialize)]
pub struct M {
    pub crossings: usize, pub through_nodes: usize, pub overlaps: usize, pub escapes: usize,
    pub label_hits: usize, pub bends: usize, pub width: f64, pub height: f64, pub unrouted: usize, pub detached: usize,
    pub survivors: usize, pub moved: usize, pub mean_move: f64, pub max_move: f64, pub flips: usize, pub pairs: usize, pub routes_kept: usize, pub routes_both: usize,
}
fn hit(a: &R, b: &R, m: f64) -> bool { a[0] + m < b[0] + b[2] && b[0] + m < a[0] + a[2] && a[1] + m < b[1] + b[3] && b[1] + m < a[1] + a[3] }
pub fn seg_box(p: P, q: P, r: &R, m: f64) -> bool {
    let s: R = [p[0].min(q[0]), p[1].min(q[1]), (p[0] - q[0]).abs(), (p[1] - q[1]).abs()];
    if p[0] == q[0] || p[1] == q[1] { return s[0] < r[0] + r[2] - m && s[0] + s[2] > r[0] + m && s[1] < r[1] + r[3] - m && s[1] + s[3] > r[1] + m; }
    (0..=40).any(|i| { let t = i as f64 / 40.0; let x = p[0] + (q[0] - p[0]) * t; let y = p[1] + (q[1] - p[1]) * t; x > r[0] + m && x < r[0] + r[2] - m && y > r[1] + m && y < r[1] + r[3] - m })
}
fn cross(a: P, b: P, c: P, d: P) -> bool {
    let o = |a: P, b: P, c: P| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let e = 1e-6;
    let (x, y, z, w) = (o(a, b, c), o(a, b, d), o(c, d, a), o(c, d, b));
    ((x > e && y < -e) || (x < -e && y > e)) && ((z > e && w < -e) || (z < -e && w > e))
}
fn med(mut v: Vec<f64>) -> f64 { v.sort_by(f64::total_cmp); if v.is_empty() { 0.0 } else { v[v.len() / 2] } }

pub fn measure(req: &Req, o: &Out) -> M {
    let mut m = M::default();
    let leaf: Vec<&N> = req.nodes.iter().filter(|n| !n.container).collect();
    let es: Vec<_> = req.edges.iter().filter_map(|e| o.routes.get(&e.id).map(|r| (e, r))).collect();
    m.unrouted = req.edges.len() - es.len();
    for (i, (_, a)) in es.iter().enumerate() {
        m.bends += a.len().saturating_sub(2);
        for (_, b) in &es[i + 1..] { for p in a.windows(2) { for q in b.windows(2) { if cross(p[0], p[1], q[0], q[1]) { m.crossings += 1; } } } }
    }
    for (e, r) in &es {
        let up = [req.ancestors(&e.s), req.ancestors(&e.t)].concat();
        for n in &leaf { if n.id == e.s || n.id == e.t || up.contains(&n.id) { continue; } if r.windows(2).any(|w| seg_box(w[0], w[1], &o.boxes[&n.id], 1.0)) { m.through_nodes += 1; } }
        for (id, p) in [(&e.s, r[0]), (&e.t, r[r.len() - 1])] { let b = o.boxes[id]; let dx = (b[0] - p[0]).max(p[0] - b[0] - b[2]).max(0.0); let dy = (b[1] - p[1]).max(p[1] - b[1] - b[3]).max(0.0); if dx + dy > 2.0 { m.detached += 1; } }
    }
    for (i, a) in req.nodes.iter().enumerate() {
        for b in &req.nodes[i + 1..] { if a.parent == b.parent && hit(&o.boxes[&a.id], &o.boxes[&b.id], 0.5) { m.overlaps += 1; } }
        if let Some(p) = &a.parent { let (c, p) = (o.boxes[&a.id], o.boxes[p]); if c[0] < p[0] - 0.5 || c[1] < p[1] - 0.5 || c[0] + c[2] > p[0] + p[2] + 0.5 || c[1] + c[3] > p[1] + p[3] + 0.5 { m.escapes += 1; } }
    }
    let ls: Vec<_> = o.labels.iter().collect();
    for (i, (_, a)) in ls.iter().enumerate() {
        m.label_hits += leaf.iter().filter(|n| hit(a, &o.boxes[&n.id], 1.0)).count();
        m.label_hits += ls[i + 1..].iter().filter(|(_, b)| hit(a, b, 1.0)).count();
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for b in o.boxes.values() { x0 = x0.min(b[0]); y0 = y0.min(b[1]); x1 = x1.max(b[0] + b[2]); y1 = y1.max(b[1] + b[3]); }
    m.width = x1 - x0; m.height = y1 - y0;
    if let Some(prev) = &req.prev {
        let c = |r: &R| [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0];
        let both: Vec<(P, P)> = leaf.iter().filter_map(|n| Some((c(prev.out.boxes.get(&n.id)?), c(&o.boxes[&n.id])))).collect();
        let sh = [med(both.iter().map(|(a, b)| b[0] - a[0]).collect()), med(both.iter().map(|(a, b)| b[1] - a[1]).collect())];
        m.survivors = both.len();
        let d: Vec<f64> = both.iter().map(|(a, b)| (b[0] - a[0] - sh[0]).hypot(b[1] - a[1] - sh[1])).collect();
        m.moved = d.iter().filter(|d| **d > 8.0).count();
        m.mean_move = d.iter().sum::<f64>() / d.len().max(1) as f64;
        m.max_move = d.iter().fold(0.0, |a, b| a.max(*b));
        for i in 0..both.len() { for j in i + 1..both.len() { m.pairs += 1;
            let f = |k: usize| { let (u, v) = (both[i].0[k] - both[j].0[k], both[i].1[k] - both[j].1[k]); u.abs() > 20.0 && v.abs() > 20.0 && u * v < 0.0 };
            if f(0) || f(1) { m.flips += 1; } } }
        for (id, r) in &o.routes { if let Some(q) = prev.out.routes.get(id) { m.routes_both += 1; if r.len() == q.len() && r.iter().zip(q).all(|(a, b)| (a[0] - b[0] - sh[0]).abs() < 2.0 && (a[1] - b[1] - sh[1]).abs() < 2.0) { m.routes_kept += 1; } } }
    }
    m
}
