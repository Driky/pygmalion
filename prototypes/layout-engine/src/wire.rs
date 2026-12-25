//! PROTOTYPE, throwaway. Draws every Edge of one step on boxes that are already placed. No engine involved.
//! Each Edge takes the cheapest of many simple routes (straight, 1 to 3 bends), and searches a grid if those are all bad.
use crate::plan::{Model, Opt, gap, mid};
use crate::*;
use std::collections::BinaryHeap;

pub const CROSS: f64 = 400.0;
const BEND: f64 = 26.0;
const F: [f64; 5] = [0.5, 0.3, 0.7, 0.15, 0.85];
type C4 = ([P; 4], usize);

pub fn seg_hit(p: P, q: P, r: &R, m: f64) -> bool {
    if p[0].max(q[0]) <= r[0] - m || p[0].min(q[0]) >= r[0] + r[2] + m || p[1].max(q[1]) <= r[1] - m || p[1].min(q[1]) >= r[1] + r[3] + m { return false; }
    if p[0] == q[0] || p[1] == q[1] { return true; }
    let (mut a, mut b) = (0.0f64, 1.0f64); for k in 0..2 { let d = q[k] - p[k]; if d == 0.0 { continue; } let (u, v) = ((r[k] - m - p[k]) / d, (r[k] + r[k + 2] + m - p[k]) / d); a = a.max(u.min(v)); b = b.min(u.max(v)); } a < b
}
pub fn crosses(a: &[P], b: &[P]) -> usize {
    let o = |p: P, q: P, r: P| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]); let mut n = 0;
    for w in a.windows(2) { for z in b.windows(2) { let (p, q, r, s) = (w[0], w[1], z[0], z[1]); if p[0].max(q[0]) < r[0].min(s[0]) || r[0].max(s[0]) < p[0].min(q[0]) || p[1].max(q[1]) < r[1].min(s[1]) || r[1].max(s[1]) < p[1].min(q[1]) { continue; } if o(p, q, r) * o(p, q, s) < -1e-6 && o(r, s, p) * o(r, s, q) < -1e-6 { n += 1; } } } n
}
pub fn length(r: &[P]) -> f64 { r.windows(2).map(|w| (w[0][0] - w[1][0]).abs() + (w[0][1] - w[1][1]).abs()).sum() }
/// A quick guess of an Edge.
pub fn sketch(a: &R, b: &R) -> C4 {
    let (h, v) = (gap(a, b, 0).max(gap(b, a, 0)), gap(a, b, 1).max(gap(b, a, 1))); let k = if h >= 32.0 || h > v { 0 } else { 1 }; let j = 1 - k; let f = mid(b, k) >= mid(a, k);
    let (mut p, mut q) = ([0.0; 2], [0.0; 2]); p[k] = if f { a[k] + a[k + 2] } else { a[k] }; q[k] = if f { b[k] } else { b[k] + b[k + 2] }; p[j] = mid(a, j); q[j] = mid(b, j);
    let (lo, hi) = (a[j].max(b[j]) + 8.0, (a[j] + a[j + 2]).min(b[j] + b[j + 2]) - 8.0); if lo <= hi { let w = if a[j + 2] < b[j + 2] { p[j] } else { q[j] }.max(lo).min(hi); p[j] = w; q[j] = w; return ([p, q, q, q], 2); }
    let m = (p[k] + q[k]) / 2.0; let (mut u, mut w) = (p, q); u[k] = m; w[k] = m; ([p, u, w, q], 4)
}
fn bounds(r: &[P]) -> [f64; 4] { let mut o = [1e9, 1e9, -1e9, -1e9]; for p in r { o[0] = f64::min(o[0], p[0]); o[1] = f64::min(o[1], p[1]); o[2] = f64::max(o[2], p[0]); o[3] = f64::max(o[3], p[1]); } o }
fn clean(r: &[P]) -> Vec<P> { let mut o: Vec<P> = vec![]; for &p in r { if let Some(a) = o.last() { if (a[0] - p[0]).abs() + (a[1] - p[1]).abs() < 0.5 { continue; } } if o.len() > 1 { let (b, a) = (o[o.len() - 2], o[o.len() - 1]); if (0..2).any(|k| (a[k] - b[k]).abs() < 0.3 && (p[k] - a[k]).abs() < 0.3) { o.pop(); } } o.push(p); } if o.len() < 2 { r.to_vec() } else { o } }

struct Ed { id: usize, s: usize, t: usize, a: R, b: R, nodes: Vec<R>, conts: Vec<R>, nest: bool, lab: f64 }
#[derive(Clone)]
pub struct Wire { pub step: usize, pub boxes: Vec<Option<R>>, pub routes: Vec<(usize, Vec<P>)>, pub labels: Vec<(usize, R)>, pub cost: f64 }
struct Pass<'a> { es: Vec<Ed>, o: &'a Opt, rs: Vec<Vec<P>>, bb: Vec<[f64; 4]> }

impl Pass<'_> {
    fn off(&self, e: &Ed, r: &[P]) -> f64 { [(r[0], &e.a), (r[r.len() - 1], &e.b)].iter().map(|(p, b)| { let k = if (p[0] - b[0]).abs().min((p[0] - b[0] - b[2]).abs()) < 1.0 { 1 } else { 0 }; 0.8 * (p[k] - mid(b, k)).abs().min(30.0) }).sum() }
    fn alone(&self, e: &Ed, r: &[P], m: &[f64; 4]) -> f64 {
        let mut c = length(r) + BEND * (r.len() as f64 - 2.0) + self.off(e, r); let near = if self.o.look { 11.0 } else { 8.0 };
        for b in &e.nodes { if b[0] - near > m[2] || b[0] + b[2] + near < m[0] || b[1] - near > m[3] || b[1] + b[3] + near < m[1] { continue; } for w in r.windows(2) { if seg_hit(w[0], w[1], b, 2.0) { c += 9000.0; break; } else if seg_hit(w[0], w[1], b, near) { c += 30.0; } } }
        for b in &e.conts { if r.windows(2).any(|w| seg_hit(w[0], w[1], b, 0.0)) { c += 250.0; } else if self.o.look && r.windows(2).any(|w| seg_hit(w[0], w[1], b, 9.0)) { c += 25.0; } }
        if !e.nest { for b in [&e.a, &e.b] { let i = [b[0] + 1.0, b[1] + 1.0, b[2] - 2.0, b[3] - 2.0]; for w in r.windows(2) { if seg_hit(w[0], w[1], &i, 0.0) { c += 9000.0; } } } }
        // a label needs a stretch long enough to sit on
        if self.o.look && e.lab > 0.0 { let w = r.windows(2).map(|w| if w[0][1] == w[1][1] { (w[0][0] - w[1][0]).abs() / (e.lab + 8.0) } else { (w[0][1] - w[1][1]).abs() / 30.0 }).fold(0.0, f64::max); if w < 1.0 { c += 60.0 * (1.0 - w); } }
        c }
    fn between(&self, r: &[P], p: &[P]) -> f64 { let sep = self.o.sep; let mut c = CROSS * crosses(r, p) as f64;
        for w in r.windows(2) { for z in p.windows(2) { for k in 0..2 { if (w[0][k] - w[1][k]).abs() < 0.5 && (z[0][k] - z[1][k]).abs() < 0.5 { let d = (w[0][k] - z[0][k]).abs(); if d >= sep { continue; } let j = 1 - k; let l = w[0][j].max(w[1][j]).min(z[0][j].max(z[1][j])) - w[0][j].min(w[1][j]).max(z[0][j].min(z[1][j])); if l > 1.0 { c += if self.o.look { (1.0 - d / sep) * (60.0 + 1.6 * l) + if d < 7.0 { 60.0 + 0.8 * l } else { 0.0 } } else if d < 7.0 { 60.0 + 2.0 * l } else { 0.0 }; } } } } } c }
    fn cost(&self, i: usize, r: &[P], lim: f64) -> f64 { let m = bounds(r); let e = &self.es[i]; let mut c = self.alone(e, r, &m); if c > lim { return c; } let s = self.o.sep; for (q, p) in self.rs.iter().enumerate() { if q == i || p.is_empty() { continue; } let b = &self.bb[q]; if b[0] - s > m[2] || b[2] + s < m[0] || b[1] - s > m[3] || b[3] + s < m[1] { continue; } c += self.between(r, p); if c > lim { return c; } } c }
    fn best(&self, i: usize, mut lim: f64) -> Option<(f64, Vec<P>)> {
        let e = &self.es[i]; let (a, b) = (&e.a, &e.b); let mut best: Option<C4> = None;
        let mut test = |r: [P; 4], n: usize| { let (mut q, mut m) = ([r[0]; 4], 1); for p in &r[1..n] { if (p[0] - q[m - 1][0]).abs() + (p[1] - q[m - 1][1]).abs() > 0.5 { q[m] = *p; m += 1; } } if m < 2 { return; } let c = self.cost(i, &q[..m], lim); if c < lim { lim = c; best = Some((q, m)); } };
        let side = |r: &R, k: usize, hi: bool, f: f64| { let mut p = [0.0; 2]; p[k] = if hi { r[k] + r[k + 2] } else { r[k] }; p[1 - k] = r[1 - k] + r[1 - k + 2] * f; p };
        for k in 0..2 { let j = 1 - k; let f = mid(b, k) >= mid(a, k);
            if gap(a, b, k).max(gap(b, a, k)) >= 16.0 { let (lo, hi) = (a[j].max(b[j]) + 6.0, (a[j] + a[j + 2]).min(b[j] + b[j + 2]) - 6.0);
                if hi >= lo { for w in [mid(a, j), mid(b, j), (lo + hi) / 2.0, lo, hi, lo * 0.75 + hi * 0.25, lo * 0.25 + hi * 0.75] { if w >= lo && w <= hi { let (mut p, mut q) = (side(a, k, f, 0.5), side(b, k, !f, 0.5)); p[j] = w; q[j] = w; test([p, q, q, q], 2); } } }
                for u in F { for v in F { let (p, q) = (side(a, k, f, u), side(b, k, !f, v)); for w in [0.5, 0.2, 0.35, 0.65, 0.8, 0.08, 0.92] { let x = p[k] + (q[k] - p[k]) * w; if (x - p[k]).abs().min((x - q[k]).abs()) < 9.0 { continue; } let (mut a1, mut b1) = (p, q); a1[k] = x; b1[k] = x; test([p, a1, b1, q], 4); } } } }
            for u in F { for v in F { for s1 in [false, true] { for s2 in [false, true] { let (p, q) = (side(a, k, s1, u), side(b, j, s2, v)); let mut c = [0.0; 2]; c[k] = q[k]; c[j] = p[j]; if (c[k] - p[k]) * (if s1 { 1.0 } else { -1.0 }) < 14.0 || (c[j] - q[j]) * (if s2 { 1.0 } else { -1.0 }) < 14.0 { continue; } test([p, c, q, q], 3); } } } }
            for s in [false, true] { for u in [0.5, 0.25, 0.75] { for v in [0.5, 0.25, 0.75] { for d in [18.0, 34.0, 50.0] { let (p, q) = (side(a, k, s, u), side(b, k, s, v)); let x = if s { p[k].max(q[k]) + d } else { p[k].min(q[k]) - d }; let (mut a1, mut b1) = (p, q); a1[k] = x; b1[k] = x; test([p, a1, b1, q], 4); } } } } }
        best.map(|(q, n)| (lim, q[..n].to_vec())) }
    /// Shortest way on the grid of lines that run beside every box.
    fn maze(&self, i: usize, lim: f64) -> Option<Vec<P>> {
        let e = &self.es[i]; let mut g = [vec![], vec![]]; for k in 0..2 { for b in e.nodes.iter().chain(&e.conts) { g[k].push(b[k] - 16.0); g[k].push(b[k] + b[k + 2] + 16.0); } for b in [&e.a, &e.b] { for f in F { g[k].push(b[k] + b[k + 2] * f); } g[k].push(b[k] - 18.0); g[k].push(b[k] + b[k + 2] + 18.0); }
            g[k].sort_by(f64::total_cmp); let keep: Vec<f64> = [&e.a, &e.b].iter().map(|b| mid(b, k)).collect(); let mut o: Vec<f64> = vec![]; for &x in &g[k] { if o.last().is_none_or(|l| x - l > 3.0) { o.push(x); } else if keep.contains(&x) { *o.last_mut().unwrap() = x; } } g[k] = o; }
        let (nx, ny) = (g[0].len(), g[1].len()); let id = |x: usize, y: usize, d: usize| (y * nx + x) * 2 + d; let mut dist = vec![f64::MAX; nx * ny * 2]; let mut from = vec![usize::MAX; nx * ny * 2];
        let segs: Vec<(P, P)> = self.rs.iter().enumerate().filter(|(q, _)| *q != i).flat_map(|(_, r)| r.windows(2).map(|w| (w[0], w[1]))).collect();
        let toll = |p: P, q: P| { if e.nodes.iter().any(|b| seg_hit(p, q, b, 9.0)) || [&e.a, &e.b].iter().any(|b| seg_hit(p, q, &[b[0] + 1.0, b[1] + 1.0, b[2] - 2.0, b[3] - 2.0], 0.0)) { return f64::MAX; } let k = if p[0] == q[0] { 0 } else { 1 }; let j = 1 - k; let (lo, hi) = (p[j].min(q[j]), p[j].max(q[j])); let mut c = hi - lo;
            for b in &e.conts { if seg_hit(p, q, b, 0.0) { c += 60.0 + (hi - lo); } }
            for (u, v) in &segs { if (u[j] - v[j]).abs() < 0.5 { if u[j] > lo && u[j] <= hi && p[k] > u[k].min(v[k]) && p[k] < u[k].max(v[k]) { c += CROSS; } } else if (u[k] - p[k]).abs() < self.o.sep { let l = hi.min(u[j].max(v[j])) - lo.max(u[j].min(v[j])); if l > 1.0 { c += (1.0 - (u[k] - p[k]).abs() / self.o.sep) * 2.0 * l + 10.0; } } } c };
        #[derive(PartialEq)] struct S(f64, usize); impl Eq for S {} impl PartialOrd for S { fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } } impl Ord for S { fn cmp(&self, o: &Self) -> std::cmp::Ordering { o.0.total_cmp(&self.0).then(o.1.cmp(&self.1)) } }
        // the ends: where a grid line meets a side
        let ports = |b: &R| { let mut o = vec![]; for (x, &gx) in g[0].iter().enumerate() { if gx > b[0] + 5.0 && gx < b[0] + b[2] - 5.0 { for hi in [false, true] { let y = if hi { b[1] + b[3] } else { b[1] }; if let Some(n) = if hi { g[1].iter().position(|v| *v > y + 8.0) } else { g[1].iter().rposition(|v| *v < y - 8.0) } { o.push(([gx, y], x, n, 1)); } } } }
            for (y, &gy) in g[1].iter().enumerate() { if gy > b[1] + 5.0 && gy < b[1] + b[3] - 5.0 { for hi in [false, true] { let x = if hi { b[0] + b[2] } else { b[0] }; if let Some(n) = if hi { g[0].iter().position(|v| *v > x + 8.0) } else { g[0].iter().rposition(|v| *v < x - 8.0) } { o.push(([x, gy], n, y, 0)); } } } } o };
        let offs = |p: P, b: &R, d: usize| 0.8 * (p[1 - d] - mid(b, 1 - d)).abs().min(30.0);
        let (ps, pt) = (ports(&e.a), ports(&e.b)); let mut h = BinaryHeap::new(); let mut first = vec![[0.0; 2]; nx * ny * 2]; let mut ends: std::collections::HashMap<usize, Vec<(P, f64)>> = Default::default();
        for (p, x, y, d) in ps { let c = toll(p, [g[0][x], g[1][y]]); if c == f64::MAX { continue; } let c = c + offs(p, &e.a, d); let n = id(x, y, d); if c < dist[n] { dist[n] = c; first[n] = p; from[n] = usize::MAX - 1; h.push(S(c, n)); } }
        for (p, x, y, d) in pt { let c = toll([g[0][x], g[1][y]], p); if c < f64::MAX { ends.entry(id(x, y, d)).or_default().push((p, c + offs(p, &e.b, d))); } }
        let mut best: Option<(f64, usize, P)> = None;
        while let Some(S(c, n)) = h.pop() { if c > dist[n] { continue; } if c > best.map_or(lim, |b| b.0) { break; } let (x, y, d) = (n / 2 % nx, n / 2 / nx, n % 2);
            for (p, t) in ends.get(&n).into_iter().flatten() { if best.is_none_or(|b| c + t < b.0) { best = Some((c + t, n, *p)); } }
            let mut go = |nn: usize, c2: f64| if c2 < dist[nn] { dist[nn] = c2; from[nn] = n; h.push(S(c2, nn)); }; go(id(x, y, 1 - d), c + BEND);
            let here = [g[0][x], g[1][y]]; let steps: [(bool, usize, usize); 2] = if d == 0 { [(x > 0, x.wrapping_sub(1), y), (x + 1 < nx, x + 1, y)] } else { [(y > 0, x, y.wrapping_sub(1)), (y + 1 < ny, x, y + 1)] };
            for (ok, a, b) in steps { if ok { let t = toll(here, [g[0][a], g[1][b]]); if t < f64::MAX { go(id(a, b, d), c + t); } } } }
        let (_, mut n, end) = best?; let mut r = vec![end]; loop { r.push([g[0][n / 2 % nx], g[1][n / 2 / nx]]); if from[n] == usize::MAX - 1 { r.push(first[n]); break; } n = from[n]; } r.reverse(); Some(clean(&r)) }
    fn set(&mut self, i: usize, r: Vec<P>) { self.bb[i] = bounds(&r); self.rs[i] = r; }
    fn polish(&mut self) {
        let n = self.es.len(); for pass in 0..5 { let mut ch = false; let mut todo: Vec<(f64, usize)> = (0..n).filter(|i| !self.es[*i].nest).map(|i| (self.cost(i, &self.rs[i], f64::MAX), i)).collect(); todo.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            for (_, i) in todo { let cur = self.cost(i, &self.rs[i], f64::MAX); let mut now = cur - 8.0; if let Some((c, r)) = self.best(i, now) { self.set(i, r); now = c - 8.0; ch = true; }
                if pass > 0 && now > length(&self.rs[i]) + 330.0 { if let Some(r) = self.maze(i, now) { if self.cost(i, &r, now) < now { self.set(i, r); ch = true; } } } }
            if !ch && pass > 0 { break; } } }
    fn total(&self) -> f64 { let mut c = 0.0; for i in 0..self.es.len() { c += self.alone(&self.es[i], &self.rs[i], &self.bb[i]); for j in i + 1..self.es.len() { let (a, b, s) = (&self.bb[i], &self.bb[j], self.o.sep); if a[0] - s < b[2] && b[0] - s < a[2] && a[1] - s < b[3] && b[1] - s < a[3] { c += self.between(&self.rs[i], &self.rs[j]); } } } c }
}
/// An Edge that is already drawn follows its ends, if its corners can stay square.
fn stretch(r: &[P], a0: &R, a1: &R, b0: &R, b1: &R) -> Option<Vec<P>> {
    let n = r.len(); let map = |p: P, a: &R, b: &R| -> P { [0, 1].map(|k| if (p[k] - a[k]).abs() < 1.0 { b[k] } else if (p[k] - a[k] - a[k + 2]).abs() < 1.0 { b[k] + b[k + 2] } else { b[k] + (p[k] - a[k]) / a[k + 2] * b[k + 2] }) };
    let (s, t) = (map(r[0], a0, a1), map(r[n - 1], b0, b1)); let mut o = r.to_vec();
    for k in 0..2 { let (ds, dt) = (s[k] - r[0][k], t[k] - r[n - 1][k]); let mut i = 0; while i < n { let mut j = i; while j + 1 < n && (r[j + 1][k] - r[j][k]).abs() < 0.3 { j += 1; } let d = if i == 0 && j == n - 1 { if (ds - dt).abs() > 0.5 { return None; } ds } else if i == 0 { ds } else if j == n - 1 { dt } else if i * 2 < n { ds } else { dt }; for p in &mut o[i..=j] { p[k] += d; } i = j + 1; } }
    for (x, y) in [(0, 1), (n - 1, n - 2)] { let k = if (r[y][0] - r[x][0]).abs() > (r[y][1] - r[x][1]).abs() { 0 } else { 1 }; if (o[y][k] - o[x][k]) * (r[y][k] - r[x][k]).signum() < 7.0 { return None; } } Some(o)
}
fn hit(a: &R, b: &R, m: f64) -> bool { a[0] < b[0] + b[2] + m && b[0] < a[0] + a[2] + m && a[1] < b[1] + b[3] + m && b[1] < a[1] + a[3] + m }

impl Wire {
    pub fn draw(m: &Model, o: &Opt, step: usize, boxes: Vec<Option<R>>, near: Option<&Wire>) -> Wire {
        let st = &m.steps[step]; let has: Vec<usize> = st.items.iter().map(|x| x.0).collect(); let bx = |i: usize| boxes[i].unwrap();
        let es: Vec<Ed> = st.edges.iter().map(|&id| { let e = &m.e[id]; let (u, v) = (m.up(e.s), m.up(e.t)); let free: Vec<usize> = has.iter().copied().filter(|x| !u.contains(x) && !v.contains(x)).collect(); let boxed = |i: &usize| m.v[*i].container; Ed { id, s: e.s, t: e.t, a: bx(e.s), b: bx(e.t), nodes: free.iter().filter(|i| !boxed(i)).map(|i| bx(*i)).collect(), conts: free.iter().filter(|i| boxed(i)).map(|i| bx(*i)).collect(), nest: u.contains(&e.t) || v.contains(&e.s), lab: if e.label.is_empty() { 0.0 } else { label_size(&e.label).0 } } }).collect();
        let first: Vec<Vec<P>> = es.iter().map(|e| if e.nest { let up = m.up(e.t).contains(&e.s); let (c, k) = if up { (&e.a, &e.b) } else { (&e.b, &e.a) }; let y = mid(k, 1); let r = if k[0] - c[0] < c[0] + c[2] - k[0] - k[2] { vec![[c[0], y], [k[0], y]] } else { vec![[c[0] + c[2], y], [k[0] + k[2], y]] }; if up { r } else { r.into_iter().rev().collect() } } else { let (r, n) = sketch(&e.a, &e.b); r[..n].to_vec() }).collect();
        let run = |rs: Vec<Vec<P>>, es: Vec<Ed>| { let mut p = Pass { bb: rs.iter().map(|r| bounds(r)).collect(), es, o, rs }; p.polish(); let c = p.total(); (p, c) };
        let old = near.map(|w| es.iter().zip(&first).map(|(e, f)| { if e.nest { return f.clone(); } let q = &m.e[e.id]; w.routes.iter().find(|(i, _)| { let x = &m.e[*i]; x.id == q.id && m.v[x.s].id == m.v[q.s].id && m.v[x.t].id == m.v[q.t].id }).and_then(|(i, r)| { let x = &m.e[*i]; stretch(r, &w.boxes[x.s]?, &e.a, &w.boxes[x.t]?, &e.b) }).unwrap_or_else(|| f.clone()) }).collect::<Vec<_>>());
        let es2: Vec<Ed> = es.iter().map(|e| Ed { nodes: e.nodes.clone(), conts: e.conts.clone(), ..*e }).collect();
        let (mut p, mut cost) = run(first, es); if let Some(old) = old { let (k, c) = run(old, es2); if c <= cost + 250.0 { p = k; cost = c; } }
        // labels, each on a free stretch of its Edge
        let leaves: Vec<R> = has.iter().filter(|i| !m.v[**i].container).map(|i| bx(*i)).collect(); let mut labels: Vec<(usize, R)> = vec![];
        for (i, e) in p.es.iter().enumerate() { let l = &m.e[e.id].label; if l.is_empty() { continue; } let (w, h) = label_size(l); let mut spots: Vec<(f64, R)> = vec![]; for z in p.rs[i].windows(2) { for f in [0.5, 0.3, 0.7] { let r = [z[0][0] + (z[1][0] - z[0][0]) * f - w / 2.0, z[0][1] + (z[1][1] - z[0][1]) * f - h / 2.0, w, h]; let mut c = -((z[0][0] - z[1][0]).abs() * 1.5 + (z[0][1] - z[1][1]).abs()) + if f == 0.5 { 0.0 } else { 20.0 };
                c += 4000.0 * leaves.iter().filter(|n| hit(&r, n, 1.0)).count() as f64 + 4000.0 * labels.iter().filter(|n| hit(&r, &n.1, 1.0)).count() as f64; if o.look { c += 200.0 * p.rs.iter().enumerate().filter(|(q, s)| *q != i && s.windows(2).any(|w| seg_hit(w[0], w[1], &r, 0.0))).count() as f64; } spots.push((c, r)); } }
            spots.sort_by(|a, b| a.0.total_cmp(&b.0)); if spots[0].0 > 3000.0 { cost += 60.0; } labels.push((e.id, spots[0].1)); }
        let routes = p.es.iter().map(|e| e.id).zip(p.rs).collect(); Wire { step, boxes, routes, labels, cost }
    }
    pub fn out(&self, m: &Model) -> Out { Out { boxes: self.boxes.iter().enumerate().filter_map(|(i, b)| b.map(|b| (m.v[i].id.clone(), b))).collect(), routes: self.routes.iter().map(|(i, r)| (m.e[*i].id.clone(), r.clone())).collect(), labels: self.labels.iter().map(|(i, r)| (m.e[*i].id.clone(), *r)).collect(), ..Default::default() } }
}
