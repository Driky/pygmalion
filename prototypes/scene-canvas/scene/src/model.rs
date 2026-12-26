//! The 30-Node reference Scene, and what it looks like at any moment. Computed, never stored (ADR 0003).
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use vello_gpu::kurbo::{Affine, Point, Rect, Vec2};

pub const FRAME: Rect = Rect::new(0.0, 0.0, 1920.0, 1080.0);
pub const LENGTH: f64 = 15.0;

#[derive(Deserialize)]
struct Data {
    nodes: Vec<DNode>,
    edges: Vec<DEdge>,
    steps: Vec<DStep>,
}
#[derive(Deserialize)]
struct DNode {
    id: String,
    label: String,
    parent: Option<String>,
    container: bool,
}
#[derive(Deserialize)]
struct DEdge {
    id: String,
    s: String,
    t: String,
    label: String,
}
#[derive(Deserialize)]
struct DStep {
    boxes: HashMap<String, [f64; 4]>,
    routes: HashMap<String, Vec<[f64; 2]>>,
    labels: HashMap<String, [f64; 4]>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Node,
    Container,
    Image(usize),
    Text,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Glow {
    pub on: bool,
    pub radius: f32,
    pub strength: f32,
    pub speed: f32,
}

/// What an author changed by hand in the editor. Applies on top of layout and Actions.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Style {
    pub offset: Vec2,
    pub scale: f64,
    pub rotation: f64,
    pub opacity: f32,
    pub corner: f32,
    pub hue: [u8; 3],
    pub glow: Glow,
}

#[derive(Clone)]
pub struct Element {
    pub id: String,
    pub label: String,
    pub kind: Kind,
    pub parent: Option<usize>,
    pub style: Style,
    boxes: Vec<Option<Rect>>,
    /// 0..1, left to right: when it leaves in a staggered move.
    rank: f64,
}

#[derive(Clone)]
struct Edge {
    s: usize,
    t: usize,
    label: String,
    parent: Option<usize>,
    routes: Vec<Option<Vec<Point>>>,
    labels: Vec<Option<Rect>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    Structure,
    Motion,
    Emphasis,
    Effect,
    Flow,
}

/// One bar on the Timeline.
#[derive(Clone, Debug)]
pub struct Action {
    pub element: Option<usize>,
    pub track: Track,
    pub name: &'static str,
    pub start: f64,
    pub end: f64,
}

#[derive(Clone)]
pub struct Model {
    pub elements: Vec<Element>,
    edges: Vec<Edge>,
    pub actions: Vec<Action>,
    children: BTreeMap<Option<usize>, Vec<usize>>,
}

#[derive(Clone, Debug)]
pub struct Drawn {
    pub index: usize,
    pub present: bool,
    pub rect: Rect,
    /// Rotation and scale, from layout coordinates to Scene coordinates, parents included.
    pub affine: Affine,
    pub opacity: f32,
    pub glow: f32,
}

#[derive(Clone, Debug)]
pub struct DrawnEdge {
    pub parent: Option<usize>,
    /// From its parent's layout coordinates to Scene coordinates.
    pub affine: Affine,
    pub points: Vec<Point>,
    pub opacity: f32,
    pub arrow: bool,
    pub label: Option<(String, Point, f32)>,
    /// Particles, as positions with a size.
    pub flow: Vec<(Point, f64)>,
}

/// The Scene at one moment.
pub struct World {
    pub t: f64,
    pub elements: Vec<Drawn>,
    pub edges: Vec<DrawnEdge>,
    pub counter: String,
}

/// Places in `Model::actions`. The bars on the Timeline are the animation: drag one and it changes.
const ADD_CACHE: usize = 0;
const ADD_WORKER: usize = 1;
const REARRANGE: usize = 2;
const BURSTS: [(usize, usize); 2] = [(3, 5), (4, 14)];
const GLOW: usize = 5;
const PULSE: usize = 6;
const GROW: usize = 7;
const SPIN: usize = 8;
const TURN: usize = 9;
const FADE: usize = 10;
const TILT: usize = 11;
const FOLLOW: usize = 12;

/// (step it leads to, start, length of one Element's move, stagger)
type Transition = (usize, f64, f64, f64);

fn ease(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    if k < 0.5 { 4.0 * k * k * k } else { 1.0 - (-2.0 * k + 2.0).powi(3) / 2.0 }
}
fn out_back(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.4 * k.powi(3) + 1.4 * k * k
}
/// 0 outside, 1 in the middle part of a span.
fn plateau(t: f64, a: f64, b: f64, ramp: f64) -> f64 {
    ease((t - a) / ramp).min(ease((b - t) / ramp))
}
fn lerp_rect(a: Rect, b: Rect, k: f64) -> Rect {
    let l = |x: f64, y: f64| x + (y - x) * k;
    Rect::new(l(a.x0, b.x0), l(a.y0, b.y0), l(a.x1, b.x1), l(a.y1, b.y1))
}

pub fn hue(id: &str, parent: Option<&str>) -> [u8; 3] {
    match parent.unwrap_or(id) {
        "edge" | "cdn" => [92, 168, 255],
        "core" => [146, 140, 255],
        "data" => [64, 200, 164],
        "async" => [244, 166, 62],
        "ops" => [230, 122, 178],
        _ => [150, 160, 184],
    }
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

impl Model {
    pub fn new() -> Self {
        let d: Data = serde_json::from_str(include_str!("../../data/scene.json")).expect("bundled data");
        // Each engine's picture has its own origin. Put all of them at the same place in the frame.
        let shift: Vec<Vec2> = d
            .steps
            .iter()
            .map(|s| {
                let (mut x, mut y, mut b) = (f64::MAX, f64::MAX, f64::MIN);
                for r in s.boxes.values() {
                    x = x.min(r[0]);
                    y = y.min(r[1]);
                    b = b.max(r[1] + r[3]);
                }
                Vec2::new(56.0 - x, (1080.0 - (b - y)) / 2.0 - y)
            })
            .collect();
        let (first, last) = (Vec2::new(shift[0].x, shift[2].y), shift[3]);
        let shift = [first, first, first, last];
        let ix: HashMap<&str, usize> = d.nodes.iter().enumerate().map(|(i, n)| (n.id.as_str(), i)).collect();
        let rect = |b: &[f64; 4], s: Vec2| Rect::new(b[0], b[1], b[0] + b[2], b[1] + b[3]) + s;
        let style = |h| Style {
            offset: Vec2::ZERO,
            scale: 1.0,
            rotation: 0.0,
            opacity: 1.0,
            corner: 8.0,
            hue: h,
            glow: Glow { on: false, radius: 18.0, strength: 1.0, speed: 0.35 },
        };
        let mut elements: Vec<Element> = d
            .nodes
            .iter()
            .map(|n| {
                let boxes: Vec<_> =
                    d.steps.iter().zip(shift).map(|(s, o)| s.boxes.get(&n.id).map(|b| rect(b, o))).collect();
                let rank = boxes[2].map_or(0.0, |b| ((b.center().x - 56.0) / 1134.0).clamp(0.0, 1.0));
                let mut style = style(hue(&n.id, n.parent.as_deref()));
                style.corner = if n.container { 14.0 } else { 8.0 };
                style.glow.on = n.id == "worker";
                Element {
                    id: n.id.clone(),
                    label: n.label.clone(),
                    kind: if n.container { Kind::Container } else { Kind::Node },
                    parent: n.parent.as_deref().map(|p| ix[p]),
                    style,
                    boxes,
                    rank,
                }
            })
            .collect();
        for (id, label, kind, r) in [
            ("title", "What happens to an order", Kind::Text, Rect::new(1290.0, 84.0, 1850.0, 132.0)),
            ("counter", "Jobs done", Kind::Text, Rect::new(1290.0, 170.0, 1500.0, 246.0)),
            ("globe", "Earth", Kind::Image(0), Rect::new(1560.0, 170.0, 1850.0, 460.0)),
            ("dashboard", "Dashboard", Kind::Image(1), Rect::new(1290.0, 520.0, 1850.0, 870.0)),
        ] {
            let mut style = style([150, 160, 184]);
            style.corner = if id == "globe" { 145.0 } else { 12.0 };
            elements.push(Element {
                id: id.into(),
                label: label.into(),
                kind,
                parent: None,
                style,
                boxes: vec![Some(r); 4],
                rank: 1.0,
            });
        }
        let up = |mut i: usize| {
            let mut v = vec![];
            while let Some(p) = d.nodes[i].parent.as_deref() {
                i = ix[p];
                v.push(i);
            }
            v
        };
        let edges = d
            .edges
            .iter()
            .map(|e| {
                let (s, t) = (ix[e.s.as_str()], ix[e.t.as_str()]);
                let ut = up(t);
                Edge {
                    s,
                    t,
                    label: e.label.clone(),
                    parent: up(s).into_iter().find(|p| ut.contains(p)),
                    routes: d
                        .steps
                        .iter()
                        .zip(shift)
                        .map(|(q, o)| {
                            q.routes.get(&e.id).map(|r| round(&r.iter().map(|p| Point::new(p[0], p[1]) + o).collect::<Vec<_>>(), 12.0))
                        })
                        .collect(),
                    labels: d.steps.iter().zip(shift).map(|(q, o)| q.labels.get(&e.id).map(|b| rect(b, o))).collect(),
                }
            })
            .collect();
        let at = |id: &str| elements.iter().position(|e| e.id == id);
        let a = |id: &str, track, name, start, end| Action { element: at(id), track, name, start, end };
        let actions = vec![
            Action { element: None, track: Track::Structure, name: "Add cache", start: 1.8, end: 3.0 },
            Action { element: None, track: Track::Structure, name: "Add worker", start: 3.6, end: 5.2 },
            Action { element: None, track: Track::Structure, name: "Rearrange", start: 6.0, end: 8.6 },
            a("queue", Track::Flow, "Burst to worker", 4.9, 6.0),
            a("queue", Track::Flow, "Burst to worker", 8.8, 11.2),
            a("worker", Track::Effect, "Glow", 4.4, 14.2),
            a("worker", Track::Emphasis, "Pulse", 11.2, 12.2),
            a("db", Track::Emphasis, "Grow", 9.0, 10.8),
            a("globe", Track::Motion, "Spin", 8.4, 11.4),
            a("lb", Track::Motion, "Turn", 9.6, 11.0),
            a("ops", Track::Emphasis, "Fade group", 11.2, 13.6),
            a("dashboard", Track::Motion, "Tilt", 6.2, 8.2),
            a("counter", Track::Motion, "Follow burst", 8.8, 11.4),
        ];
        Self { children: Self::tree(&elements), elements, edges, actions }
    }

    pub fn find(&self, id: &str) -> usize {
        self.elements.iter().position(|e| e.id == id).unwrap()
    }

    fn span(&self, i: usize) -> (f64, f64) {
        (self.actions[i].start, self.actions[i].end)
    }
    fn transitions(&self) -> [Transition; 3] {
        let tr = |i: usize, stagger: f64| {
            let (a, b) = self.span(i);
            (i + 1, a, (b - a) * (1.0 - stagger), (b - a) * stagger)
        };
        [tr(ADD_CACHE, 0.0), tr(ADD_WORKER, 0.0), tr(REARRANGE, 0.45)]
    }

    fn progress(tr: Transition, rank: f64, t: f64) -> f64 {
        ease((t - tr.1 - rank * tr.3) / tr.2)
    }

    /// Everything about the Scene at `t` seconds.
    pub fn at(&self, t: f64) -> World {
        let mut out: Vec<Drawn> = Vec::with_capacity(self.elements.len());
        let transitions = self.transitions();
        let in_out = |i: usize, ramp: f64| {
            let (a, b) = self.span(i);
            plateau(t, a, b, ramp.min((b - a) / 2.0))
        };
        let through = |i: usize| {
            let (a, b) = self.span(i);
            ease((t - a) / (b - a))
        };
        for (index, e) in self.elements.iter().enumerate() {
            let mut rect = e.boxes[0];
            let (mut opacity, mut scale, mut rot) = (e.style.opacity, e.style.scale, e.style.rotation);
            let mut present = rect.is_some();
            for tr in transitions {
                let Some(to) = e.boxes[tr.0] else { continue };
                match rect {
                    Some(from) => {
                        let rank = if e.kind == Kind::Container { 0.5 } else { e.rank };
                        rect = Some(lerp_rect(from, to, Self::progress(tr, rank, t)));
                    }
                    None if t >= tr.1 => {
                        let k = (t - tr.1) / 0.55;
                        present = true;
                        rect = Some(to);
                        opacity *= k.clamp(0.0, 1.0) as f32;
                        scale *= 0.6 + 0.4 * out_back(k);
                    }
                    None => {}
                }
            }
            let rect = rect.unwrap_or(Rect::ZERO) + e.style.offset;
            let mut glow = 0.0;
            match e.id.as_str() {
                "worker" => {
                    glow = in_out(GLOW, 0.8);
                    scale *= 1.0 + 0.22 * in_out(PULSE, 0.5);
                }
                "db" => scale *= 1.0 + 0.7 * in_out(GROW, 0.6),
                "lb" => rot += std::f64::consts::TAU * through(TURN),
                "globe" => rot += std::f64::consts::TAU * through(SPIN),
                "dashboard" => rot -= 0.14 * in_out(TILT, 0.8),
                "ops" => opacity *= 1.0 - 0.88 * in_out(FADE, 0.8) as f32,
                _ => glow = 1.0,
            }
            let c = rect.center().to_vec2();
            out.push(Drawn {
                index,
                present,
                rect,
                affine: Affine::translate(c) * Affine::rotate(rot) * Affine::scale(scale) * Affine::translate(-c),
                opacity,
                glow: if e.style.glow.on { glow as f32 * e.style.glow.strength } else { 0.0 },
            });
        }
        self.fit_containers(&mut out, &transitions, t);
        // Parents carry their contents. Parents may come later in the list, so walk up from each.
        let own: Vec<Affine> = out.iter().map(|d| d.affine).collect();
        for i in 0..out.len() {
            let mut p = self.elements[i].parent;
            while let Some(q) = p {
                let o = self.elements[q].style.offset;
                out[i].affine = own[q] * Affine::translate(o) * out[i].affine;
                p = self.elements[q].parent;
            }
        }
        let edges = self.edges.iter().filter_map(|e| self.edge_at(e, &out, &transitions, t)).collect();
        let (a, b) = self.span(FOLLOW);
        let done = (((t - a - 0.4) / (b - a - 0.4)).clamp(0.0, 1.0) * 1284.0) as u32;
        let counter = if done > 999 { format!("1,{:03}", done % 1000) } else { done.to_string() };
        World { t, elements: out, edges, counter }
    }

    /// While its contents move at their own times, a Container wraps them, so nobody leaves the box.
    fn fit_containers(&self, out: &mut [Drawn], transitions: &[Transition; 3], t: f64) {
        let Some(tr) = transitions.iter().find(|tr| tr.3 > 0.0 && t > tr.1 && t < tr.1 + tr.2 + tr.3) else { return };
        let k = ease((t - tr.1) / (tr.2 + tr.3));
        for (i, e) in self.elements.iter().enumerate().filter(|(_, e)| e.kind == Kind::Container) {
            let around = |rect: &dyn Fn(usize) -> Option<Rect>| {
                self.elements.iter().enumerate().filter(|(_, c)| c.parent == Some(i)).filter_map(|(j, _)| rect(j)).reduce(|a, b| a.union(b))
            };
            let step = |s: usize| Some((e.boxes[s]?, around(&|j| self.elements[j].boxes[s])?));
            let (Some((a, ca)), Some((b, cb)), Some(now)) = (step(tr.0 - 1), step(tr.0), around(&|j| Some(out[j].rect))) else { continue };
            let l = |x: f64, y: f64| x + (y - x) * k;
            out[i].rect = Rect::new(
                now.x0 - l(ca.x0 - a.x0, cb.x0 - b.x0),
                now.y0 - l(ca.y0 - a.y0, cb.y0 - b.y0),
                now.x1 + l(a.x1 - ca.x1, b.x1 - cb.x1),
                now.y1 + l(a.y1 - ca.y1, b.y1 - cb.y1),
            ) + e.style.offset;
        }
    }

    fn edge_at(&self, e: &Edge, els: &[Drawn], transitions: &[Transition; 3], t: f64) -> Option<DrawnEdge> {
        let (mut points, mut label) = (e.routes[0].clone(), e.labels[0]);
        let (mut trim, mut opacity) = (1.0, 1.0);
        for tr in *transitions {
            let Some(to) = &e.routes[tr.0] else { continue };
            match &points {
                None if t >= tr.1 => {
                    trim = ease((t - tr.1 - 0.4) / 0.8);
                    points = Some(to.clone());
                    label = e.labels[tr.0];
                    opacity = ((t - tr.1 - 1.0) / 0.3).clamp(0.0, 1.0) as f32;
                }
                None => {}
                Some(from) if t > tr.1 => {
                    let (ks, kt) = (
                        Self::progress(tr, self.rank(e.s), t),
                        Self::progress(tr, self.rank(e.t), t),
                    );
                    let k = (ks + kt) / 2.0;
                    points = Some(if ks >= 1.0 && kt >= 1.0 { to.clone() } else { morph(from, to, k, ks, kt) });
                    label = match (label, e.labels[tr.0]) {
                        (Some(a), Some(b)) => Some(lerp_rect(a, b, k)),
                        (a, b) => a.or(b),
                    };
                }
                Some(_) => {}
            }
        }
        let mut points = points?;
        // Edges follow Nodes as drawn: moved by hand, scaled or rotated.
        let back = e.parent.map_or(Affine::IDENTITY, |p| {
            els[p].affine * Affine::translate(self.elements[p].style.offset)
        });
        let inv = back.inverse();
        let n = points.len() - 1;
        let end = |i: usize, p: Point, rank: f64| {
            let mut q = p + self.elements[i].style.offset;
            if self.elements[i].kind == Kind::Container {
                let (plain, now) = (self.box_at(i, rank, t) + self.elements[i].style.offset, els[i].rect);
                q = Point::new(
                    now.x0 + (q.x - plain.x0) / plain.width() * now.width(),
                    now.y0 + (q.y - plain.y0) / plain.height() * now.height(),
                );
            }
            inv * (els[i].affine * q) - p
        };
        let (d0, d1) = (end(e.s, points[0], self.rank(e.s)), end(e.t, points[n], self.rank(e.t)));
        if d0.hypot() + d1.hypot() > 1e-6 {
            let total = length(&points);
            let (mut at, mut prev) = (0.0, points[0]);
            for p in &mut points {
                at += (*p - prev).hypot();
                prev = *p;
                let s = at / total;
                *p += d0 * (1.0 - s) + d1 * s;
            }
            if let Some(l) = &mut label {
                *l = *l + (d0 + d1) * 0.5;
            }
        }
        // A Node hides the part of an Edge that is under it. A see-through Container does not.
        for (i, first) in [(e.s, true), (e.t, false)] {
            if self.elements[i].kind == Kind::Container {
                if !first {
                    points.reverse();
                }
                points = outside(&points, els[i].rect);
                if !first {
                    points.reverse();
                }
            }
        }
        let mut flow = vec![];
        if self.elements[e.s].id == "queue" && self.elements[e.t].id == "worker" {
            for (action, n) in BURSTS {
                let (a, b) = self.span(action);
                for i in 0..n {
                    let k = (t - a) / 0.7 - i as f64 * ((b - a) / 0.7 - 1.0) / (n - 1) as f64;
                    if (0.0..=1.0).contains(&k) {
                        flow.push((along(&points, k), 3.2 * (k * 8.0).min((1.0 - k) * 8.0).min(1.0)));
                    }
                }
            }
        }
        if trim < 1.0 {
            points = cut(&points, trim);
        }
        Some(DrawnEdge {
            parent: e.parent,
            affine: back,
            arrow: trim > 0.05,
            points,
            opacity: 1.0,
            label: label
                .filter(|_| !e.label.is_empty() && opacity > 0.0)
                .map(|r| (e.label.clone(), r.center(), opacity)),
            flow,
        })
    }

    /// Where layout alone puts an Element.
    fn box_at(&self, i: usize, rank: f64, t: f64) -> Rect {
        let b = &self.elements[i].boxes;
        let mut r = b[0].or(b[1]).or(b[2]).unwrap_or_default();
        for tr in self.transitions() {
            if let Some(to) = b[tr.0] {
                r = lerp_rect(r, to, Self::progress(tr, rank, t));
            }
        }
        r
    }

    fn rank(&self, i: usize) -> f64 {
        if self.elements[i].kind == Kind::Container { 0.5 } else { self.elements[i].rank }
    }

    /// The topmost Element at a point in Scene coordinates. Containers only by their border strip.
    pub fn hit(&self, w: &World, p: Point) -> Option<usize> {
        let inside = |d: &Drawn| d.present && d.opacity > 0.02 && d.rect.contains(d.affine.inverse() * p);
        let pick = |c: bool| {
            w.elements.iter().rev().find(|d| (self.elements[d.index].kind == Kind::Container) == c && inside(d))
        };
        pick(false).or_else(|| pick(true)).map(|d| d.index)
    }

    /// Element ids by parent, for the draw order and the layer list.
    pub fn children(&self) -> &BTreeMap<Option<usize>, Vec<usize>> {
        &self.children
    }

    fn tree(elements: &[Element]) -> BTreeMap<Option<usize>, Vec<usize>> {
        let mut m: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (i, e) in elements.iter().enumerate() {
            m.entry(e.parent).or_default().push(i);
        }
        m
    }
}

fn length(p: &[Point]) -> f64 {
    p.windows(2).map(|w| (w[1] - w[0]).hypot()).sum::<f64>().max(1e-9)
}

/// Rounded corners as fine polylines, so that two routes can be mixed point by point without a snap.
fn round(p: &[Point], radius: f64) -> Vec<Point> {
    let mut out = vec![p[0]];
    for w in p.windows(3) {
        let (a, b) = (w[0] - w[1], w[2] - w[1]);
        let r = radius.min(a.hypot() / 2.0).min(b.hypot() / 2.0);
        let (s, e) = (w[1] + a.normalize() * r, w[1] + b.normalize() * r);
        const N: usize = 14;
        for i in 0..=N {
            let k = i as f64 / N as f64;
            let (x, y) = (s.lerp(w[1], k), w[1].lerp(e, k));
            out.push(x.lerp(y, k));
        }
    }
    out.push(*p.last().unwrap());
    out
}

/// The rest of a route after it leaves a box it starts in.
fn outside(p: &[Point], r: Rect) -> Vec<Point> {
    let r = r.inflate(0.5, 0.5);
    let Some(i) = p.iter().position(|q| !r.contains(*q)).filter(|i| *i > 0) else { return p.to_vec() };
    let (mut a, mut b) = (p[i - 1], p[i]);
    for _ in 0..24 {
        let m = a.midpoint(b);
        if r.contains(m) { a = m } else { b = m }
    }
    std::iter::once(b).chain(p[i..].iter().copied()).collect()
}

fn along(p: &[Point], k: f64) -> Point {
    let mut left = length(p) * k;
    for w in p.windows(2) {
        let l = (w[1] - w[0]).hypot();
        if left <= l {
            return w[0].lerp(w[1], if l > 0.0 { left / l } else { 0.0 });
        }
        left -= l;
    }
    *p.last().unwrap()
}

fn cut(p: &[Point], k: f64) -> Vec<Point> {
    let mut left = length(p) * k;
    let mut out = vec![p[0]];
    for w in p.windows(2) {
        let l = (w[1] - w[0]).hypot();
        if left <= l {
            out.push(w[0].lerp(w[1], if l > 0.0 { left / l } else { 0.0 }));
            break;
        }
        out.push(w[1]);
        left -= l;
    }
    out
}

/// Bends route `a` into route `b`. Both are sampled at the corners of either, so each end of the
/// morph is exact, and each end of the line moves with its own Node.
fn morph(a: &[Point], b: &[Point], k: f64, ks: f64, kt: f64) -> Vec<Point> {
    let marks = |p: &[Point]| {
        let total = length(p);
        let mut at = 0.0;
        let mut v = vec![0.0];
        for w in p.windows(2) {
            at += (w[1] - w[0]).hypot();
            v.push(at / total);
        }
        v
    };
    let mut m = marks(a);
    m.extend(marks(b));
    m.sort_by(f64::total_cmp);
    m.dedup_by(|x, y| (*x - *y).abs() < 1e-6);
    let (s0, t0) = (b[0] - a[0], *b.last().unwrap() - *a.last().unwrap());
    let (ds, dt) = (s0 * (ks - k), t0 * (kt - k));
    m.iter().map(|&s| along(a, s).lerp(along(b, s), k) + ds * (1.0 - s) + dt * s).collect()
}
