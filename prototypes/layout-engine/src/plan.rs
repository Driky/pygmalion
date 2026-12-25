//! PROTOTYPE, throwaway. A Recompute: plans every step of one Arrangement together.
//! 1. The full picture: one engine layout of every Node that is ever present. It only decides who is left of or above whom.
//! 2. Backward from the last step: each step is as compact as it can be, and stays close to the one after it.
//! 3. Forward from the first step: nothing moves before the step that needs it.
//! A Node that changes Container, or is put somewhere by hand, is a new "occurrence" from that step on: the full picture holds both.
//! Steps joined by Keep still share one picture (a "slab"), so the room is there in advance.
use crate::wire::{Wire, sketch, crosses, seg_hit};
use crate::*;
use std::collections::HashMap;

pub const GAP: f64 = 36.0;
pub const FAR: f64 = 56.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PStep { pub nodes: Vec<N>, pub edges: Vec<E>, #[serde(default)] pub at: BTreeMap<String, P>, #[serde(default)] pub still: bool }
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Opt { pub bent: f64, pub cont: f64, pub all: f64, pub align: f64, pub stack: f64, pub cross: f64, pub order: f64, pub sep: f64, pub partial: f64, pub deep: bool, pub look: bool, pub flow: f64, pub axis: usize, pub quick: usize }
impl Default for Opt { fn default() -> Self { Opt { bent: 30.0, cont: 1.0, all: 0.6, align: 4.0, stack: 5.0, cross: 200.0, order: 400.0, sep: 16.0, partial: 0.0, deep: true, look: true, flow: -1.0, axis: 0, quick: 1 } } }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlanReq {
    pub engine: String,
    #[serde(default)] pub dir: String,
    pub steps: Vec<PStep>,
    /// Placed and Pinned Nodes at the first step: top-left.
    #[serde(default)] pub hold: BTreeMap<String, P>,
    /// The last step as it is now, grown by Make room. One more full picture to compare.
    #[serde(default)] pub grown: Option<BTreeMap<String, R>>,
    #[serde(default)] pub opt: Opt,
    /// Only this start (a Web Worker each). None: all of them, in parallel.
    #[serde(default)] pub start: Option<usize>,
}
#[derive(Clone, Debug, Default, Serialize)]
pub struct Plan { pub cost: f64, pub from: usize, pub steps: Vec<Out>, pub metrics: Vec<metrics::M>, pub rearranged: Vec<(usize, Vec<String>, f64)>, pub ms: BTreeMap<String, f64> }

#[inline] pub fn gap(a: &R, b: &R, k: usize) -> f64 { b[k] - a[k] - a[k + 2] }
#[inline] pub fn mid(r: &R, k: usize) -> f64 { r[k] + r[k + 2] / 2.0 }

/// One occurrence of a Node.
pub struct V { pub id: String, pub parent: Option<usize>, pub container: bool, pub label: String, pub held: Option<P>, pub size: P }
pub struct Ev { pub id: String, pub s: usize, pub t: usize, pub label: String }
pub struct Step { pub items: Vec<(usize, P)>, pub edges: Vec<usize>, pub still: bool }
pub struct Model { pub v: Vec<V>, pub e: Vec<Ev>, pub steps: Vec<Step>, pub slabs: Vec<Vec<usize>> }

impl Model {
    pub fn new(req: &PlanReq) -> Model {
        let mut m = Model { v: vec![], e: vec![], steps: vec![], slabs: vec![] };
        let (mut keys, mut ekeys): (HashMap<String, usize>, HashMap<(String, usize, usize), usize>) = Default::default();
        let mut hand: HashMap<String, (usize, Option<String>, P)> = HashMap::new(); // epoch, Container, centre
        for (i, st) in req.steps.iter().enumerate() {
            let by: HashMap<&str, &N> = st.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
            for (id, p) in st.at.iter().chain(if i == 0 { Some(&req.hold) } else { None }.into_iter().flatten()) {
                if let Some(n) = by.get(id.as_str()) { let e = hand.get(id).map_or(0, |h| h.0); hand.insert(id.clone(), (e + (i > 0) as usize, n.parent.clone(), if n.container { *p } else { [p[0] + n.w / 2.0, p[1] + n.h / 2.0] })); }
            }
            let mut idx: HashMap<&str, usize> = HashMap::new();
            // parents first
            let depth = |n: &N| { let (mut d, mut c) = (0, n.parent.as_deref()); while let Some(p) = c { d += 1; c = by.get(p).and_then(|n| n.parent.as_deref()); } d };
            let mut ns: Vec<&N> = st.nodes.iter().collect(); ns.sort_by_key(|n| depth(n));
            for n in ns {
                let parent = n.parent.as_deref().map(|p| idx[p]);
                let h = hand.get(&n.id).filter(|h| h.1 == n.parent);
                let key = format!("{parent:?}/{}#{}{}", n.id, h.map_or(0, |h| h.0), if n.container { "[]" } else { "" });
                let at = *keys.entry(key).or_insert_with(|| { m.v.push(V { id: n.id.clone(), parent, container: n.container, label: n.label.clone(), held: h.map(|h| h.2), size: [0.0; 2] }); m.v.len() - 1 });
                if !n.container { let s = &mut m.v[at].size; s[0] = s[0].max(n.w); s[1] = s[1].max(n.h); }
                idx.insert(&n.id, at);
            }
            let items = st.nodes.iter().map(|n| (idx[n.id.as_str()], [n.w, n.h])).collect();
            let edges = st.edges.iter().map(|e| { let (s, t) = (idx[e.s.as_str()], idx[e.t.as_str()]); *ekeys.entry((e.id.clone(), s, t)).or_insert_with(|| { m.e.push(Ev { id: e.id.clone(), s, t, label: e.label.clone() }); m.e.len() - 1 }) }).collect();
            m.steps.push(Step { items, edges, still: st.still && i > 0 });
            if st.still && i > 0 { m.slabs.last_mut().unwrap().push(i) } else { m.slabs.push(vec![i]) }
        }
        m
    }
    pub fn up(&self, mut i: usize) -> Vec<usize> { let mut o = vec![i]; while let Some(p) = self.v[i].parent { o.push(p); i = p; } o }
    pub fn within(&self, i: usize, root: usize) -> bool { let mut c = Some(i); while let Some(x) = c { if x == root { return true; } c = self.v[x].parent; } false }

    /// The graph given to an engine: every occurrence at its largest size. `order` 1: the last step first. 2: backwards.
    fn union(&self, order: usize) -> (Vec<N>, Vec<E>, Vec<String>) {
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        let names: Vec<String> = self.v.iter().map(|v| { let n = seen.entry(&v.id).or_insert(0); *n += 1; if *n == 1 { v.id.clone() } else { format!("{}~{}", v.id, n) } }).collect();
        let mut vs: Vec<usize> = vec![]; for s in &self.steps { for (i, _) in &s.items { if !vs.contains(i) { vs.push(*i); } } }
        let rank: HashMap<usize, usize> = vs.iter().enumerate().map(|(a, b)| (*b, a)).collect();
        let mut es: Vec<usize> = (0..self.e.len()).collect();
        if order == 1 { let l: Vec<usize> = self.steps.last().unwrap().items.iter().map(|x| x.0).collect(); let rest: Vec<usize> = vs.iter().copied().filter(|x| !l.contains(x)).collect(); es.sort_by_key(|e| rank[&self.e[*e].s]); vs = l.into_iter().chain(rest).collect(); }
        if order == 2 { vs.reverse(); es.reverse(); }
        if order > 2 { let mut x = order as u64 * 7919; let mut rnd = |n: usize| { x = x * 48271 % 2147483647; x as usize % n }; for i in (1..vs.len()).rev() { vs.swap(i, rnd(i + 1)); } for i in (1..es.len()).rev() { es.swap(i, rnd(i + 1)); } }
        let ns = vs.iter().map(|&i| { let v = &self.v[i]; N { id: names[i].clone(), w: v.size[0], h: v.size[1], parent: v.parent.map(|p| names[p].clone()), container: v.container, label: v.label.clone() } }).collect();
        let es = es.iter().map(|&i| { let e = &self.e[i]; E { id: format!("{}:{i}", e.id), s: names[e.s].clone(), t: names[e.t].clone(), label: e.label.clone() } }).collect();
        (ns, es, names)
    }
}

// ---------------------------------------------------------------- order: which axis keeps two siblings apart, and who comes first
#[derive(Clone, Copy, Debug)]
pub struct Rel { pub k: u8, pub first: bool, pub gap: f32 }
#[derive(Clone)]
pub struct Rels { n: usize, m: Vec<Option<Rel>> }
impl Rels {
    pub fn get(&self, a: usize, b: usize) -> Option<Rel> { let r = self.m[a.min(b) * self.n + a.max(b)]?; Some(if a < b { r } else { Rel { first: !r.first, ..r } }) }
    pub fn set(&mut self, a: usize, b: usize, r: Rel) { self.m[a.min(b) * self.n + a.max(b)] = Some(if a < b { r } else { Rel { first: !r.first, ..r } }); }
    fn of(m: &Model, b: &[R]) -> Rels {
        let n = m.v.len(); let mut r = Rels { n, m: vec![None; n * n] };
        for i in 0..n { for j in i + 1..n { if m.v[i].parent == m.v[j].parent { r.set(i, j, rel_of(&b[i], &b[j])); } } } r
    }
}
fn rel_of(a: &R, b: &R) -> Rel { let g = [0, 1].map(|k| gap(a, b, k).max(gap(b, a, k))); let k = if g[0] >= g[1] { 0 } else { 1 }; Rel { k: k as u8, first: gap(a, b, k) >= gap(b, a, k), gap: g[k] as f32 } }

// ---------------------------------------------------------------- one slab, in flat arrays
pub struct G {
    pub v: Vec<usize>, pub local: Vec<usize>, pub leaves: Vec<usize>, conts: Vec<usize>, pub kids: Vec<Vec<usize>>, root: Vec<usize>, pub parent: Vec<Option<usize>>,
    pub size: Vec<P>, top: Vec<f64>, under: Vec<Vec<usize>>, edges: Vec<(usize, usize, f64)>, fixed: Vec<Option<P>>, isleaf: Vec<bool>,
    /// Nodes connected to nothing but one Container (or one Node) next to them: (Node, what it hangs off).
    hang: Vec<(usize, usize)>,
}
struct Pair { a: usize, b: usize, k: usize, c: f64 }
struct Look { a: usize, b: usize, k: usize, w: f64, how: u8 }
#[derive(Clone, Copy)] pub struct Move { pub moved: f64, pub far: f64 }
const BACK: Move = Move { moved: 14.0, far: 0.12 };
const LATE: Move = Move { moved: 80.0, far: 0.5 };
const NO: usize = usize::MAX;

impl G {
    pub fn new(m: &Model, slab: &[usize]) -> G {
        let mut v: Vec<usize> = vec![]; let mut sz: HashMap<usize, P> = HashMap::new(); let mut es: Vec<usize> = vec![];
        for &s in slab { for (i, d) in &m.steps[s].items { if !v.contains(i) { v.push(*i); } let q = sz.entry(*i).or_insert([0.0; 2]); q[0] = q[0].max(d[0]); q[1] = q[1].max(d[1]); } for e in &m.steps[s].edges { if !es.contains(e) { es.push(*e); } } }
        let n = v.len(); let mut local = vec![NO; m.v.len()]; for (i, x) in v.iter().enumerate() { local[*x] = i; }
        let parent: Vec<Option<usize>> = v.iter().map(|x| m.v[*x].parent.map(|p| local[p])).collect();
        let mut kids = vec![vec![]; n]; let mut root = vec![]; for i in 0..n { match parent[i] { Some(p) => kids[p].push(i), None => root.push(i) } }
        let isleaf: Vec<bool> = (0..n).map(|i| kids[i].is_empty()).collect(); let leaves: Vec<usize> = (0..n).filter(|i| isleaf[*i]).collect();
        let depth = |mut i: usize| { let mut d = 0; while let Some(p) = parent[i] { d += 1; i = p; } d };
        let mut conts: Vec<usize> = (0..n).filter(|i| !isleaf[*i]).collect(); conts.sort_by_key(|i| std::cmp::Reverse(depth(*i)));
        let mut under = vec![vec![]; n]; for &l in &leaves { let mut c = Some(l); while let Some(x) = c { under[x].push(l); c = parent[x]; } }
        let edges: Vec<(usize, usize, f64)> = es.iter().map(|e| (local[m.e[*e].s], local[m.e[*e].t], if m.e[*e].label.is_empty() { 0.0 } else { m.e[*e].label.chars().count() as f64 * CHAR + 44.0 })).collect();
        // what a Node hangs off: the sibling (or sibling of a Container around it) that holds every other end
        let mut hang = vec![]; for &l in &leaves { let sib: &[usize] = parent[l].map_or(&root, |p| &kids[p]); let mut on = None; let mut ok = true; for (s, t, _) in &edges { let o = if *s == l { *t } else if *t == l { *s } else { continue }; let mut a = o; while !sib.contains(&a) { match parent[a] { Some(p) => a = p, None => { a = NO; break; } } } if a == NO || a == l || on.is_some_and(|x| x != a) { ok = false; } on = Some(a); } if let (true, Some(a)) = (ok, on) { hang.push((l, a)); } }
        G { size: (0..n).map(|i| if m.v[v[i]].container { [140.0, 100.0] } else { sz[&v[i]] }).collect(), top: v.iter().map(|x| PAD + if m.v[*x].label.is_empty() { 0.0 } else { TITLE }).collect(), fixed: v.iter().map(|x| m.v[*x].held).collect(), v, local, leaves, conts, kids, root, parent, under, edges, isleaf, hang }
    }
    fn fill(&self, b: &mut [R]) { for &c in &self.conts { let (mut x0, mut y0, mut x1, mut y1) = (1e9f64, 1e9f64, -1e9f64, -1e9f64); for &i in &self.kids[c] { let q = &b[i]; x0 = x0.min(q[0]); y0 = y0.min(q[1]); x1 = x1.max(q[0] + q[2]); y1 = y1.max(q[1] + q[3]); } b[c] = [x0 - PAD, y0 - self.top[c], x1 - x0 + 2.0 * PAD, y1 - y0 + PAD + self.top[c]]; } }
    fn sib(&self, i: usize) -> &[usize] { match self.parent[i] { Some(p) => &self.kids[p], None => &self.root } }
    fn anchor(&self, i: usize) -> Option<usize> { self.hang.iter().find(|h| h.0 == i).map(|h| h.1) }
}

pub struct Tidy<'a> { g: &'a G, o: &'a Opt, pairs: Vec<Pair>, looks: Vec<Look>, order: Vec<(usize, usize, usize)>, refs: Vec<Option<P>>, w: Move, pub evals: std::cell::Cell<u64> }
impl<'a> Tidy<'a> {
    pub fn new(g: &'a G, rel: &Rels, o: &'a Opt, refs: Option<Vec<Option<P>>>, w: Move) -> Self {
        let n = g.v.len(); let (mut pairs, mut looks) = (vec![], vec![]);
        let mut need: HashMap<(usize, usize), f64> = HashMap::new(); // an Edge between two siblings, or into them, needs room for its label
        for (s, t, l) in &g.edges { let mut a = Some(*s); while let Some(x) = a { let mut b = Some(*t); while let Some(y) = b { if x != y && g.parent[x] == g.parent[y] { let e = need.entry((x.min(y), x.max(y))).or_insert(0.0); *e = e.max(l.max(1.0)); } b = g.parent[y]; } a = g.parent[x]; } }
        for list in std::iter::once(&g.root).chain(g.conts.iter().map(|c| &g.kids[*c])) { for (q, &i) in list.iter().enumerate() { for &j in &list[q + 1..] {
            let Some(r) = rel.get(g.v[i], g.v[j]) else { continue }; let k = r.k as usize; let (a, b) = if r.first { (i, j) } else { (j, i) };
            let stacked = o.look && matches!((g.anchor(i), g.anchor(j)), (Some(x), Some(y)) if x == y && x != i && x != j);
            let mut c = (r.gap as f64).clamp(if stacked { 24.0 } else { GAP }, if stacked { 24.0 } else { FAR }); if let Some(l) = need.get(&(i.min(j), i.max(j))) { c = c.max(if k == 0 { l.max(48.0) } else { 48.0 }); }
            if o.look && !g.isleaf[i] && !g.isleaf[j] { looks.push(Look { a: i, b: j, k: 1 - k, w: if k == 0 { o.align } else { 0.5 * o.align }, how: if k == 0 { 0 } else { 1 } }); } // tops level, or centres
            if stacked { let x = g.anchor(i).unwrap(); if let (Some(p), Some(q)) = (rel.get(g.v[x], g.v[i]), rel.get(g.v[x], g.v[j])) { if p.k == q.k && p.first == q.first { looks.push(Look { a: i, b: j, k: p.k as usize, w: 2.0 * o.stack, how: 2 }); } } }
            pairs.push(Pair { a, b, k, c });
        } } }
        let refs = refs.unwrap_or_else(|| vec![None; n]); let mut order = vec![];
        if o.order > 0.0 { for (q, &i) in g.leaves.iter().enumerate() { for &j in &g.leaves[q + 1..] { if let (Some(p), Some(r)) = (refs[i], refs[j]) { for k in 0..2 { if (p[k] - r[k]).abs() > 20.0 { order.push(if p[k] < r[k] { (i, j, k) } else { (j, i, k) }); } } } } } }
        Tidy { g, o, pairs, looks, order, refs, w, evals: Default::default() }
    }
    /// Lower is better. Gives up as soon as it is worse than `lim`.
    pub fn energy(&self, b: &mut [R], lim: f64) -> f64 {
        self.evals.set(self.evals.get() + 1); let g = self.g; let o = self.o; g.fill(b); let b = &*b; let mut e = 0.0;
        for p in &self.pairs { let v = p.c - gap(&b[p.a], &b[p.b], p.k); if v > 0.01 { e += 60.0 * v + 200.0; if e > lim { return e; } } }
        let (mut x0, mut y0, mut x1, mut y1) = (1e9f64, 1e9f64, -1e9f64, -1e9f64); for &i in &g.root { let q = &b[i]; x0 = x0.min(q[0]); y0 = y0.min(q[1]); x1 = x1.max(q[0] + q[2]); y1 = y1.max(q[1] + q[3]); } e += o.all * (x1 - x0 + y1 - y0);
        for &c in &g.conts { e += o.cont * (b[c][2] + b[c][3]); if let Some(f) = g.fixed[c] { let d = (b[c][0] - f[0]).abs() + (b[c][1] - f[1]).abs(); if d > 0.5 { e += 200.0 + 60.0 * d; } } }
        if e > lim { return e; }
        for &i in &g.leaves { if let Some(r) = self.refs[i] { let d = (mid(&b[i], 0) - r[0]).abs() + (mid(&b[i], 1) - r[1]).abs(); if d > 0.5 { e += self.w.moved + self.w.far * d; } } }
        if e > lim { return e; }
        for &(s, t, _) in &g.edges { let (a, c) = (&b[s], &b[t]); let (h, v) = (gap(a, c, 0).max(gap(c, a, 0)), gap(a, c, 1).max(gap(c, a, 1)));
            let (inx, iny) = (v > 0.0 && -h >= 20.0, h > 0.0 && -v >= 20.0); let wide = !g.isleaf[s] || !g.isleaf[t]; let off = |k: usize| if wide { 0.0 } else { (mid(a, k) - mid(c, k)).abs() };
            e += h.max(0.0) + v.max(0.0); if !inx && !iny { e += o.bent + 0.3 * (mid(a, 0) - mid(c, 0)).abs().min((mid(a, 1) - mid(c, 1)).abs()); } else { let d = off(if inx { 0 } else { 1 }); e += 0.15 * d.min(60.0) + if d > 1.0 { 4.0 } else { 0.0 }; }
            if o.flow > 0.0 && g.v[s] != NO && mid(c, o.axis) < mid(a, o.axis) + 20.0 && !g.under[s].contains(&t) && !g.under[t].contains(&s) { e += o.flow; }
            if e > lim { return e; } }
        for l in &self.looks { let (p, q) = (&b[l.a], &b[l.b]); let d = match l.how { 0 => (p[l.k] - q[l.k]).abs(), _ => (mid(p, l.k) - mid(q, l.k)).abs() }; if d > 1.0 { e += l.w * (12.0 + 0.4 * d).min(60.0); } }
        for &(i, j, k) in &self.order { if mid(&b[i], k) > mid(&b[j], k) + 1.0 { e += o.order; } }
        e
    }
    /// Shift a Node, a Container, or everything beyond one of them, as long as the picture gets better.
    pub fn run(&self, b: &mut Vec<R>, max: usize, push: Option<[f64; 2]>) -> f64 {
        let g = self.g; let n = g.v.len();
        for i in 0..n { if g.isleaf[i] { let c = match g.fixed[i] { Some(f) => f, None => [mid(&b[i], 0), mid(&b[i], 1)] }; b[i] = [c[0] - g.size[i][0] / 2.0, c[1] - g.size[i][1] / 2.0, g.size[i][0], g.size[i][1]]; } }
        if let Some(d) = push { for _ in 0..200 { let mut ok = true; for p in &self.pairs { g.fill(b); let v = p.c - gap(&b[p.a], &b[p.b], p.k); if v > 0.01 { ok = false; for &i in &g.under[if d[p.k] > 0.0 { p.b } else { p.a }] { if g.fixed[i].is_none() { b[i][p.k] += d[p.k] * v; } } } } if ok { break; } } }
        let mut cur = self.energy(b, f64::MAX); let mut ds: Vec<f64> = vec![]; let mut groups: Vec<Vec<usize>> = vec![vec![]; 5];
        // only look again at what had something near it move since the last look
        let mut clock = 1u32; let mut moved = vec![1u32; n]; let mut seen = vec![[0u32; 2]; n]; let near: Vec<Vec<usize>> = (0..n).map(|id| { let own = |i: usize| g.under[i].iter().all(|l| g.under[id].contains(l)) && !g.under[i].is_empty(); let mut v: Vec<usize> = g.under[id].clone(); for &(s, t, _) in &g.edges { if own(s) != own(t) { v.extend(&g.under[s]); v.extend(&g.under[t]); } } for p in &self.pairs { if p.a == id { v.extend(&g.under[p.b]); } if p.b == id { v.extend(&g.under[p.a]); } } v.sort_unstable(); v.dedup(); v }).collect();
        for _ in 0..max { let before = cur;
            for id in 0..n { for k in 0..2 { if seen[id][k] >= near[id].iter().map(|i| moved[*i]).max().unwrap_or(0) { continue; } seen[id][k] = clock; g.fill(b); let me = b[id]; ds.clear();
                let mut put = |d: f64| { let d = (d * 4.0).round() / 4.0; if d.abs() > 0.4 && !ds.contains(&d) { ds.push(d); } };
                let own = |i: usize| { let mut c = Some(i); while let Some(x) = c { if x == id { return true; } c = g.parent[x]; } false };
                for &(s, t, _) in &g.edges { let (x, y) = (own(s), own(t)); if x != y { let (i, o) = if x { (s, t) } else { (t, s) }; put(mid(&b[o], k) - mid(&b[i], k)); } }
                for p in &self.pairs { if p.k == k && (p.a == id || p.b == id) { let s = gap(&b[p.a], &b[p.b], k) - p.c; put(if p.a == id { s } else { -s }); } }
                for &s in g.sib(id) { if s != id { put(mid(&b[s], k) - mid(&me, k)); if self.o.look && !g.isleaf[s] && !g.isleaf[id] { put(b[s][k] - me[k]); } } }
                if let Some(r) = self.refs[id] { put(r[k] - mid(&me, k)); } if let (Some(f), false) = (g.fixed[id], g.isleaf[id]) { put(f[k] - me[k]); }
                for q in &mut groups { q.clear(); } let free = |i: &&usize| g.fixed[**i].is_none();
                groups[0].extend(g.under[id].iter().filter(free)); for &s in g.sib(id) { if mid(&b[s], k) >= mid(&me, k) { groups[1].extend(g.under[s].iter().filter(free)); } if mid(&b[s], k) <= mid(&me, k) { groups[2].extend(g.under[s].iter().filter(free)); } }
                for &i in &g.leaves { if g.fixed[i].is_some() { continue; } if mid(&b[i], k) >= mid(&me, k) { groups[3].push(i); } if mid(&b[i], k) <= mid(&me, k) { groups[4].push(i); } } for q in &mut groups { q.sort_unstable(); }
                let mut best: Option<(f64, usize, f64)> = None;
                for q in 0..5 { if groups[q].is_empty() || (0..q).any(|p| groups[p] == groups[q]) { continue; } if groups[q].len() == g.leaves.len() && self.refs.iter().all(|r| r.is_none()) { continue; } for &d in &ds { let lim = best.map_or(cur - 0.5, |x| x.0); for &i in &groups[q] { b[i][k] += d; } let e = self.energy(b, lim); if e < lim { best = Some((e, q, d)); } for &i in &groups[q] { b[i][k] -= d; } } }
                if let Some((e, q, d)) = best { clock += 1; for &i in &groups[q] { b[i][k] += d; moved[i] = clock; } cur = e; } } }
            if before - cur < 1.0 { break; } }
        g.fill(b); cur
    }
}

// ---------------------------------------------------------------- the plan
type Boxes = Vec<Option<R>>; // by occurrence
fn cut(g: &G, b: &[R]) -> Vec<R> { g.v.iter().map(|&x| b[x]).collect() }
/// What a finished picture will cost beyond the shifts: crossings and Edges through Nodes, guessed from quick sketches.
fn tangles(g: &G, b: &[R]) -> f64 {
    let n = g.edges.len(); let mut cand: Vec<Vec<([P; 4], usize, f64)>> = Vec::with_capacity(n);
    for &(s, t, _) in &g.edges { let (p, q) = (&b[s], &b[t]); let mut v = vec![sketch(p, q)]; if v[0].1 == 4 { for k in 0..2 { let j = 1 - k; let (hi, lo) = (mid(q, k) > mid(p, k), mid(q, j) > mid(p, j)); let (mut x, mut z) = ([0.0; 2], [0.0; 2]); x[k] = if hi { p[k] + p[k + 2] } else { p[k] }; x[j] = mid(p, j); z[j] = if lo { q[j] } else { q[j] + q[j + 2] }; z[k] = mid(q, k); let mut c = [0.0; 2]; c[k] = z[k]; c[j] = x[j]; if (c[k] - x[k]) * (if hi { 1.0 } else { -1.0 }) > 14.0 && (z[j] - c[j]) * (if lo { 1.0 } else { -1.0 }) > 14.0 { v.push(([x, c, z, z], 3)); } } }
        cand.push(v.into_iter().map(|(r, m)| { let hits = g.leaves.iter().filter(|&&l| l != s && l != t && !g.under[s].contains(&l) && !g.under[t].contains(&l) && (1..m).any(|q| seg_hit(r[q - 1], r[q], &b[l], 2.0))).count(); (r, m, hits as f64) }).collect()); }
    let mut pick = vec![0usize; n]; let cost = |i: usize, c: usize, pick: &[usize]| { let (r, m, h) = &cand[i][c]; let mut e = *h; for q in 0..n { if q != i { let (d, l, _) = &cand[q][pick[q]]; e += crosses(&r[..*m], &d[..*l]) as f64; } } e };
    let mut c = 0.0; for pass in 0..2 { c = 0.0; for i in 0..n { let mut best = (cost(i, pick[i], &pick), pick[i]); if best.0 > 0.0 { for k in 0..cand[i].len() { let e = cost(i, k, &pick); if e < best.0 { best = (e, k); } } } pick[i] = best.1; let h = cand[i][best.1].2; c += (best.0 - h) / 2.0 + h; } if c == 0.0 || pass == 1 { break; } }
    c }

struct Built { cost: f64, steps: Vec<Wire>, slabs: Vec<Boxes>, rels: Vec<Rels>, split: Vec<(usize, Vec<String>, f64)> }
/// The slabs `lo..hi`, and the picture they start from if they are not the first.
struct Span { lo: usize, hi: usize, from: Option<Boxes>, only: Option<Vec<bool>> }
struct Planner<'a> { m: &'a Model, o: &'a Opt, gs: Vec<G> }
impl<'a> Planner<'a> {
    fn value(&self, b: &[R], rel: &Rels, rounds: usize, span: &Span) -> (f64, Vec<R>) {
        let mut all = b.to_vec(); let mut e = 0.0; let (lo, n) = (span.lo, span.hi);
        for q in if n > lo + 1 { vec![n - 1, lo] } else { vec![lo] } { let g = &self.gs[q]; let refs = span.from.as_ref().map(|b| self.centres(g, b)); let mut z = cut(g, &all); e += Tidy::new(g, rel, self.o, refs, LATE).run(&mut z, if q == lo && n > lo + 1 { rounds.min(5) } else { rounds }, None); e += self.o.cross * tangles(g, &z) + self.sides(g, rel); for (i, x) in g.v.iter().enumerate() { all[*x] = z[i]; } } (e, all) }
    /// Nodes that hang off the same thing should be on the same side of it.
    fn sides(&self, g: &G, rel: &Rels) -> f64 { if !self.o.look { return 0.0; } let mut c = 0.0; for (q, &(a, x)) in g.hang.iter().enumerate() { for &(b, y) in &g.hang[q + 1..] { if x == y { if let (Some(p), Some(r)) = (rel.get(g.v[x], g.v[a]), rel.get(g.v[x], g.v[b])) { if p.k != r.k || p.first != r.first { c += 90.0 * self.o.stack; } } } } } c }
    /// The engine's picture is only a starting point: a block may go to a better side of something it is connected to.
    fn relocate(&self, b: &[R], rel: &Rels, span: &Span) -> (Vec<R>, Rels) {
        let m = self.m; let last = &self.gs[span.hi - 1]; let refs = || span.from.as_ref().map(|b| self.centres(last, b)); let here: Vec<bool> = (0..m.v.len()).map(|x| self.gs[span.lo..span.hi].iter().any(|g| g.local[x] != NO)).collect(); let (mut ce, mut cb) = self.value(b, rel, 40, span); let mut rel = rel.clone();
        let nv = m.v.len(); let mut sibs: BTreeMap<Option<usize>, Vec<usize>> = BTreeMap::new(); for i in (0..nv).filter(|i| here[*i]) { sibs.entry(m.v[i].parent).or_default().push(i); }
        let lift = |mut x: usize, p: Option<usize>| loop { if m.v[x].parent == p { return Some(x); } x = m.v[x].parent?; };
        let hung = |x: usize| { let l = last.local[x]; if l == NO { None } else { last.anchor(l) } };
        for _ in 0..if span.only.is_some() { 1 } else { 2 } { let mut changed = false;
            for (p, list) in &sibs { if p.is_some() && !self.o.deep || list.len() < 2 { continue; }
                let mut near: HashMap<usize, Vec<usize>> = HashMap::new(); for e in m.e.iter().filter(|e| here[e.s] && here[e.t]) { if let (Some(a), Some(c)) = (lift(e.s, *p), lift(e.t, *p)) { if a != c { near.entry(a).or_default().push(c); near.entry(c).or_default().push(a); } } }
                for &i in list { if m.v[i].held.is_some() || span.only.as_ref().is_some_and(|o| !o[i]) { continue; }
                    let mut tries: Vec<(f64, Vec<R>, Rels)> = vec![]; let mut seen: Vec<(usize, usize, bool, usize)> = vec![];
                    for &(ls, lt, _) in &last.edges { let (es, et) = (last.v[ls], last.v[lt]); let (a, c) = (m.within(es, i), m.within(et, i)); if a == c { continue; } let (mine, other) = if a { (es, et) } else { (et, es) }; let Some(over) = lift(other, *p) else { continue }; if over == i { continue; }
                        let mut h = vec![i]; let mut q = 0; while q < h.len() { for &x in near.get(&h[q]).into_iter().flatten() { if x != over && !h.contains(&x) { h.push(x); } } q += 1; }
                        let sets = if h.len() > 1 && h.len() <= list.len() / 2 && h.iter().all(|x| m.v[*x].held.is_none()) { vec![h, vec![i]] } else { vec![vec![i]] };
                        for set in &sets { for k in 0..2 { for after in [false, true] { let key = (other, k, after, set.len()); if seen.contains(&key) { continue; } seen.push(key); let j = 1 - k; let mut d = [0.0; 2];
                            d[k] = if after { cb[over][k] + cb[over][k + 2] + FAR } else { cb[over][k] - cb[i][k + 2] - FAR } - cb[i][k]; d[j] = mid(&cb[other], j) - mid(&cb[mine], j); if d[0].abs() + d[1].abs() < 20.0 { continue; }
                            let mut b = cb.clone(); for x in 0..nv { if set.iter().any(|s| m.within(x, *s)) { b[x][0] += d[0]; b[x][1] += d[1]; } }
                            let mut r = rel.clone(); for &c in set { for &q in list { if set.contains(&q) { continue; } let g = [0, 1].map(|k| gap(&b[c], &b[q], k).max(gap(&b[q], &b[c], k))); let free = g[0].max(g[1]) >= 0.0; let mates = self.o.look && q != over && hung(c).is_some() && hung(c) == hung(q); let ax = if free { if g[0] >= g[1] { 0 } else { 1 } } else if mates { j } else { k }; let first = if free { gap(&b[c], &b[q], ax) >= gap(&b[q], &b[c], ax) } else if q == over { !after } else if mates { mid(&b[c], j) <= mid(&b[q], j) } else { after }; r.set(c, q, Rel { k: ax as u8, first, gap: if free { g[ax] } else { GAP } as f32 }); } }
                            let e = match self.o.quick { 0 => self.value(&b, &r, 1, span).0, 1 => { let mut z = cut(last, &b); let e = Tidy::new(last, &r, self.o, refs(), LATE).run(&mut z, 0, Some([1.0, 1.0])); e + self.o.cross * tangles(last, &z) + self.sides(last, &r) } _ => { let mut z = cut(last, &b); let e = Tidy::new(last, &r, self.o, refs(), LATE).run(&mut z, 1, None); e + self.o.cross * tangles(last, &z) + self.sides(last, &r) } }; tries.push((e, b, r)); } } } }
                    for &q in list { if q <= i || m.v[q].held.is_some() || here[q] != here[i] { continue; } // or trade places with a neighbour
                        let d = [0, 1].map(|k| mid(&cb[q], k) - mid(&cb[i], k)); let mut b = cb.clone(); for x in 0..nv { let s = if m.within(x, i) { 1.0 } else if m.within(x, q) { -1.0 } else { continue }; b[x][0] += s * d[0]; b[x][1] += s * d[1]; }
                        let mut r = rel.clone(); for &x in list { if x != i && x != q { let (u, w) = (rel.get(i, x), rel.get(q, x)); if let (Some(u), Some(w)) = (u, w) { r.set(i, x, w); r.set(q, x, u); } } } if let Some(u) = rel.get(i, q) { r.set(q, i, u); }
                        let mut z = cut(last, &b); let e = Tidy::new(last, &r, self.o, refs(), LATE).run(&mut z, 0, Some([1.0, 1.0])) + self.o.cross * tangles(last, &z) + self.sides(last, &r); tries.push((e, b, r)); }
                    tries.sort_by(|x, y| x.0.total_cmp(&y.0)); let mut best: Option<(f64, Vec<R>, Rels)> = None;
                    for (_, b, r) in tries.into_iter().take(if self.o.quick == 1 { 4 } else { 3 }) { let (e, z) = self.value(&b, &r, 6, span); if e < ce - 25.0 && best.as_ref().is_none_or(|x| e < x.0) { best = Some((e, z, r)); } }
                    if let Some((e, z, r)) = best { ce = e; cb = z; rel = r; changed = true; } } }
            if !changed { break; } }
        (cb, rel)
    }
    /// How much the structure changes at a slab, beyond Nodes that arrive or leave with their Edges:
    /// Edges that come or go between Nodes that stay, and Nodes that leave behind others that were connected through them.
    fn upheaval(&self, i: usize) -> usize {
        let m = self.m; let of = |s: usize| { let st = &m.steps[s]; (st.items.iter().map(|x| m.v[x.0].id.as_str()).collect::<std::collections::BTreeSet<_>>(), st.items.iter().map(|x| (m.v[x.0].id.as_str(), m.v[x.0].parent.map(|p| m.v[p].id.as_str()))).collect::<HashMap<_, _>>(), st.edges.iter().map(|e| (m.v[m.e[*e].s].id.as_str(), m.v[m.e[*e].t].id.as_str())).collect::<std::collections::BTreeSet<_>>()) };
        let (a, b) = (of(*self.m.slabs[i - 1].last().unwrap()), of(*self.m.slabs[i].last().unwrap()));
        let rewired = a.2.symmetric_difference(&b.2).filter(|e| (a.0.contains(e.0) && b.0.contains(e.0)) && (a.0.contains(e.1) && b.0.contains(e.1))).count();
        let moved = b.0.iter().filter(|x| a.1.get(*x).is_some_and(|p| *p != b.1[*x])).count(); let hubs: usize = a.0.difference(&b.0).map(|x| a.2.iter().filter(|e| e.0 == *x || e.1 == *x).count().saturating_sub(1)).sum(); rewired + moved + hubs }
    /// Whatever the change at a slab is about: Nodes that come, go, change Container or are connected differently, and the Containers around them.
    fn touched(&self, i: usize) -> Vec<bool> {
        let m = self.m; let (a, b) = (&self.gs[i - 1], &self.gs[i]); let nv = m.v.len(); let mut o = vec![false; nv]; for x in 0..nv { o[x] = (a.local[x] == NO) != (b.local[x] == NO); }
        let set = |s: usize| -> std::collections::BTreeSet<(&str, &str)> { m.steps[s].edges.iter().map(|e| (m.v[m.e[*e].s].id.as_str(), m.v[m.e[*e].t].id.as_str())).collect() }; let (p, q) = (set(*m.slabs[i - 1].last().unwrap()), set(*m.slabs[i].last().unwrap()));
        for (s, t) in p.symmetric_difference(&q) { for x in 0..nv { if m.v[x].id == *s || m.v[x].id == *t { o[x] = true; } } } for x in 0..nv { if o[x] { let mut c = m.v[x].parent; while let Some(p) = c { o[p] = true; c = m.v[p].parent; } } } o }
    /// A big structural change may start its own order of Nodes: some blocks go to another side, if that is worth the motion.
    /// The price of a whole plan: what every step looks like, and what moves between them.
    fn price(&self, b: &Built) -> f64 { let mut c = b.steps.iter().map(|w| w.cost).sum::<f64>(); for i in 0..b.slabs.len() { let g = &self.gs[i]; let mut z: Vec<R> = g.v.iter().map(|x| b.slabs[i][*x].unwrap()).collect(); c += self.shape(g, &b.rels[i], &mut z); if i > 0 { for x in 0..self.m.v.len() { if self.m.v[x].container { continue; } if let (Some(p), Some(q)) = (b.slabs[i - 1][x], b.slabs[i][x]) { let d = (mid(&p, 0) - mid(&q, 0)).abs() + (mid(&p, 1) - mid(&q, 1)).abs(); if d > 1.0 { c += LATE.moved + LATE.far * d; } } } } } c }
    fn split(&self, mut best: Built) -> Built {
        let n = self.gs.len(); if std::env::var("SPLIT").is_ok() { eprintln!("upheaval {:?}", (1..n).map(|i| self.upheaval(i)).collect::<Vec<_>>()); }
        for j in 1..n { if (self.upheaval(j) as f64) < self.o.partial { continue; }
            let prev = best.split.last().map_or(0, |s| self.m.steps.iter().take(s.0).filter(|s| !s.still).count()); if prev >= j { continue; }
            let fill = |b: &Built, at: usize| -> Vec<R> { (0..self.m.v.len()).map(|x| b.slabs[at][x].or_else(|| b.slabs.iter().rev().find_map(|s| s[x])).unwrap()).collect() };
            // the steps before it no longer have to suit those after it
            let base = if prev > 0 { let mut p = Built { cost: 0.0, steps: vec![], slabs: best.slabs[..prev].to_vec(), rels: best.rels[..prev].to_vec(), split: best.split.clone() }; let k: usize = self.m.slabs[..prev].iter().map(|s| s.len()).sum(); p.steps = best.steps[..k].to_vec(); Some(p) } else { None };
            let only = self.touched(j); let from = (prev > 0).then(|| best.slabs[prev - 1].clone()); let start = fill(&best, j - 1); let (b1, r1) = self.relocate(&start, &best.rels[j - 1], &Span { lo: prev, hi: j, from, only: Some(only.clone()) });
            let mut rels = best.rels[..prev].to_vec(); rels.extend(vec![r1; j - prev]); let first = self.build(&b1, rels.clone(), base.as_ref());
            let from = Some(first.slabs[j - 1].clone()); let start: Vec<R> = { let o = fill(&best, n - 1); let d = [0, 1].map(|k| { let c: Vec<f64> = (0..self.m.v.len()).filter_map(|x| Some(first.slabs[j - 1][x]?[k] - best.slabs[j][x]?[k])).collect(); if c.is_empty() { 0.0 } else { let mut c = c; c.sort_by(f64::total_cmp); c[c.len() / 2] } }); o.into_iter().map(|r| [r[0] + d[0], r[1] + d[1], r[2], r[3]]).collect() };
            let (b2, r2) = self.relocate(&start, &best.rels[j], &Span { lo: j, hi: n, from, only: Some(only) }); let mut r = rels; r.extend(vec![r2; n - j]); let mut whole = self.build(&b2, r, Some(&first));
            let gain = self.price(&best) - self.price(&whole); if std::env::var("SPLIT").is_ok() { eprintln!("  at {j}: gain {gain:.0}"); }
            if gain > 0.0 { let ids: Vec<String> = { let l = self.m.v.len(); let (r0, r1) = (&whole.rels[j - 1], &whole.rels[j]); (0..l).filter(|&x| { let mut n = 0; let mut c = 0; for y in 0..l { if x != y && whole.slabs[j - 1][x].is_some() && whole.slabs[j - 1][y].is_some() && whole.slabs[j][x].is_some() && whole.slabs[j][y].is_some() { if let (Some(p), Some(q)) = (r0.get(x, y), r1.get(x, y)) { n += 1; if p.k != q.k || p.first != q.first { c += 1; } } } } n > 0 && c * 2 >= n }).map(|x| self.m.v[x].id.clone()).collect() }; whole.split.push((self.m.slabs[j][0], ids, gain)); best = whole; } }
        best
    }
    fn centres(&self, g: &G, b: &Boxes) -> Vec<Option<P>> { g.v.iter().map(|&x| b[x].map(|r| [mid(&r, 0), mid(&r, 1)])).collect() }
    /// The picture of one step inside its slab, with that step's sizes.
    fn at(&self, s: usize, b: &Boxes) -> Boxes { let m = self.m; let st = &m.steps[s]; let mut o: Boxes = vec![None; m.v.len()]; let has: Vec<usize> = st.items.iter().map(|x| x.0).collect();
        fn go(m: &Model, st: &Step, has: &[usize], b: &Boxes, o: &mut Boxes, x: usize) { let kids: Vec<usize> = has.iter().copied().filter(|k| m.v[*k].parent == Some(x)).collect();
            if kids.is_empty() { let r = b[x].unwrap(); let d = if m.v[x].container { [140.0, 100.0] } else { st.items.iter().find(|i| i.0 == x).unwrap().1 }; o[x] = Some([mid(&r, 0) - d[0] / 2.0, mid(&r, 1) - d[1] / 2.0, d[0], d[1]]); return; }
            let (mut x0, mut y0, mut x1, mut y1) = (1e9f64, 1e9f64, -1e9f64, -1e9f64); for k in kids { go(m, st, has, b, o, k); let q = o[k].unwrap(); x0 = x0.min(q[0]); y0 = y0.min(q[1]); x1 = x1.max(q[0] + q[2]); y1 = y1.max(q[1] + q[3]); } let t = PAD + if m.v[x].label.is_empty() { 0.0 } else { TITLE }; o[x] = Some([x0 - PAD, y0 - t, x1 - x0 + 2.0 * PAD, y1 - y0 + PAD + t]); }
        for &x in &has { if m.v[x].parent.is_none() { go(m, st, &has, b, &mut o, x); } } o }
    fn wires(&self, slab: usize, b: &Boxes, near: Option<&Wire>) -> (Vec<Wire>, f64) { let mut out: Vec<Wire> = vec![]; let mut c = 0.0; for &s in &self.m.slabs[slab] { let w = Wire::draw(self.m, self.o, s, self.at(s, b), out.last().or(near)); c += w.cost; out.push(w); } (out, c) }
    fn shape(&self, g: &G, rel: &Rels, z: &mut Vec<R>) -> f64 { Tidy::new(g, rel, self.o, None, BACK).energy(z, f64::MAX) }

    fn build(&self, b: &[R], rels: Vec<Rels>, before: Option<&Built>) -> Built {
        // `before` is a finished plan of the first slabs: only the others are planned
        let nv = self.m.v.len(); let lo = before.map_or(0, |b| b.slabs.len()); let n = rels.len(); let mut back: Vec<Boxes> = vec![vec![]; n];
        for i in (lo..n).rev() { let g = &self.gs[i]; let mut z: Vec<R> = g.v.iter().map(|&x| if i + 1 < n { back[i + 1][x].unwrap_or(b[x]) } else { b[x] }).collect(); let refs = (i + 1 < n).then(|| self.centres(g, &back[i + 1])); Tidy::new(g, &rels[i], self.o, refs, BACK).run(&mut z, 40, None); let mut o = vec![None; nv]; for (j, x) in g.v.iter().enumerate() { o[*x] = Some(z[j]); } back[i] = o; }
        let (mut slabs, mut steps, mut cost) = match before { Some(b) => (b.slabs.clone(), b.steps.clone(), b.cost), None => { let (s, c) = self.wires(0, &back[0], None); (vec![back[0].clone()], s, c) } }; if before.is_none() { let g = &self.gs[0]; let mut z: Vec<R> = g.v.iter().map(|x| back[0][*x].unwrap()).collect(); cost += self.shape(g, &rels[0], &mut z); }
        for i in lo.max(1)..n { let g = &self.gs[i]; let (p, o) = (slabs[i - 1].clone(), &back[i]);
            let start: Vec<R> = g.v.iter().enumerate().map(|(l, &x)| p[x].unwrap_or_else(|| { let r = o[x].unwrap(); // a new Node starts where the backward plan had it, relative to its neighbours
                let mut near: Vec<usize> = g.edges.iter().filter_map(|e| if e.0 == l { Some(e.1) } else if e.1 == l { Some(e.0) } else { None }).map(|q| g.v[q]).filter(|q| p[*q].is_some()).collect(); if near.is_empty() { near = g.sib(l).iter().map(|q| g.v[*q]).filter(|q| p[*q].is_some()).collect(); }
                let d = [0, 1].map(|k| if near.is_empty() { 0.0 } else { near.iter().map(|q| p[*q].unwrap()[k] - o[*q].unwrap()[k]).sum::<f64>() / near.len() as f64 }); [r[0] + d[0], r[1] + d[1], r[2], r[3]] })).collect();
            let t = Tidy::new(g, &rels[i], self.o, Some(self.centres(g, &p)), LATE); let mut cands: Vec<(f64, Vec<R>)> = [None, Some([1.0, 1.0]), Some([1.0, -1.0]), Some([-1.0, 1.0]), Some([-1.0, -1.0])].into_iter().map(|q| { let mut z = start.clone(); let e = t.run(&mut z, 40, q); (e + self.o.cross * tangles(g, &z), z) }).collect();
            cands.sort_by(|x, y| x.0.total_cmp(&y.0)); cands.truncate(1); let mut same: Vec<R> = g.v.iter().map(|x| o[*x].unwrap()).collect(); let e = t.energy(&mut same, f64::MAX); cands.push((e, same));
            let mut best: Option<(f64, Vec<Wire>, Boxes, f64)> = None; for (q, (e, z)) in cands.into_iter().enumerate() { let mut o = vec![None; nv]; for (j, x) in g.v.iter().enumerate() { o[*x] = Some(z[j]); } let (w, c) = self.wires(i, &o, steps.last()); let e = if q == 0 { e - self.o.cross * tangles(g, &z) } else { e }; if best.as_ref().is_none_or(|b| e + c < b.0 - 1.0) { best = Some((e + c, w, o, e + c)); } }
            let (c, w, o, _) = best.unwrap(); cost += c; steps.extend(w); slabs.push(o); }
        Built { cost, steps, slabs, rels, split: before.map_or(vec![], |b| b.split.clone()) }
    }
}

pub fn starts(req: &PlanReq) -> usize { 8 + req.grown.is_some() as usize }
fn now() -> f64 { #[cfg(not(target_arch = "wasm32"))] { use std::time::*; SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64() * 1e3 } #[cfg(target_arch = "wasm32")] { 0.0 } }

/// One start: one full picture, planned as it is and with its blocks on better sides.
fn one(req: &PlanReq, m: &Model, k: usize) -> Option<(Built, BTreeMap<String, f64>)> {
    let mut ms = BTreeMap::new(); let t0 = now(); let base = starts(req) - req.grown.is_some() as usize;
    let mut b: Vec<R> = if k < base {
        let (order, seed) = if req.engine == "tala" { (k % 2, k as i64 / 2 + 1) } else { (k, 1) }; let (nodes, edges, names) = m.union(order);
        let r = Req { engine: req.engine.clone(), mode: "fresh".into(), dir: req.dir.clone(), seeds: vec![seed], nodes, edges, prev: None, pins: Default::default() }; let o = run(&r).ok()?; names.iter().map(|n| o.boxes.get(n).copied()).collect::<Option<_>>()?
    } else { let g = req.grown.as_ref()?; m.v.iter().map(|v| g.get(&v.id).copied()).collect::<Option<_>>()? };
    // Line the picture up with the Nodes put by hand, then put those where they belong.
    let held: Vec<(usize, P)> = m.v.iter().enumerate().filter(|(_, v)| !v.container).filter_map(|(i, v)| v.held.map(|h| (i, h))).collect();
    if !held.is_empty() { let d = [0, 1].map(|a| held.iter().map(|(i, h)| h[a] - mid(&b[*i], a)).sum::<f64>() / held.len() as f64); for r in &mut b { r[0] += d[0]; r[1] += d[1]; } for (i, h) in &held { b[*i][0] = h[0] - b[*i][2] / 2.0; b[*i][1] = h[1] - b[*i][3] / 2.0; } }
    ms.insert("engine".into(), now() - t0); let t1 = now();
    let p = Planner { m, o: &req.opt, gs: m.slabs.iter().map(|s| G::new(m, s)).collect() }; let n = p.gs.len(); let rel = Rels::of(m, &b);
    let all = Span { lo: 0, hi: n, from: None, only: None }; let (b2, rel2) = p.relocate(&b, &rel, &all); ms.insert("order".into(), now() - t1); let t2 = now();
    let (x, y) = (p.build(&b, vec![rel; n], None), p.build(&b2, vec![rel2; n], None)); let mut best = if p.price(&y) < p.price(&x) { y } else { x }; ms.insert("steps".into(), now() - t2);
    let t3 = now(); if req.opt.partial > 0.0 { best = p.split(best); } best.cost = p.price(&best); ms.insert("split".into(), now() - t3); Some((best, ms))
}

pub fn plan(req: &PlanReq) -> Result<Plan, String> {
    // The directed style keeps its direction. The compact one does not have any.
    let mut req = req.clone(); if req.opt.flow < 0.0 { req.opt.flow = if req.engine == "shoal" && !req.dir.is_empty() { 60.0 } else { 0.0 }; } req.opt.axis = (req.dir == "down") as usize; let req = &req;
    let t = now(); let m = Model::new(req); let all: Vec<usize> = match req.start { Some(k) => vec![k], None => (0..starts(req)).collect() };
    #[cfg(not(target_arch = "wasm32"))] let done: Vec<_> = std::thread::scope(|s| { let h: Vec<_> = all.iter().map(|&k| { let m = &m; s.spawn(move || (k, one(req, m, k))) }).collect(); h.into_iter().map(|h| h.join().unwrap_or((0, None))).collect() });
    #[cfg(target_arch = "wasm32")] let done: Vec<_> = all.iter().map(|&k| (k, one(req, &m, k))).collect();
    let (from, (b, mut ms)) = done.into_iter().filter_map(|(k, x)| x.map(|x| (k, x))).min_by(|a, b| a.1.0.cost.total_cmp(&b.1.0.cost)).ok_or("no layout")?;
    let steps: Vec<Out> = b.steps.iter().map(|w| w.out(&m)).collect(); let mut ms2 = vec![];
    for (i, o) in steps.iter().enumerate() { let s = &req.steps[i]; let prev = (i > 0).then(|| Prev { nodes: req.steps[i - 1].nodes.clone(), edges: req.steps[i - 1].edges.clone(), out: steps[i - 1].clone() }); ms2.push(metrics::measure(&Req { engine: req.engine.clone(), mode: String::new(), dir: req.dir.clone(), seeds: vec![], nodes: s.nodes.clone(), edges: s.edges.clone(), prev, pins: Default::default() }, o)); }
    let _ = &b.rels; ms.insert("total".into(), now() - t);
    Ok(Plan { cost: b.cost, from, steps, metrics: ms2, rearranged: b.split.clone(), ms })
}
