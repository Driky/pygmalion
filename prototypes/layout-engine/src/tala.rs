use crate::*;
use d2_rs_tala as t;
use t::board_continuity as bc;

fn pt(p: P) -> t::Point { t::Point { x: p[0], y: p[1] } }

pub struct Built { pub g: t::Graph, pub n: BTreeMap<String, t::NodeId>, pub e: BTreeMap<String, t::EdgeId> }

/// Smaller insets are accepted and then ignored: TALA never goes below 60.
pub fn insets(_: &N) -> t::Insets { t::Insets::uniform(60.0) }

pub fn build(req: &Req) -> Built {
    let mut g = match req.dir.as_str() {
        "right" => t::Graph::with_direction(t::Direction::Right),
        "down" => t::Graph::with_direction(t::Direction::Down),
        _ => t::Graph::default(),
    };
    let mut ids = BTreeMap::new();
    for n in &req.nodes {
        let title = label_size(&n.label);
        let mut node = t::Node::new(&n.id, t::Size { width: n.w.max(title.0), height: n.h.max(title.1) });
        if n.container { node.content_insets = insets(n); } else { node.fixed_width = true; node.fixed_height = true; }
        let (w, h) = label_size(&n.label);
        node.label_size = Some(t::Size { width: w, height: h });
        node.label_position = if n.container { t::LabelPosition::InsideTopLeft } else { t::LabelPosition::InsideMiddleCenter };
        ids.insert(n.id.clone(), g.add_node(node));
    }
    for n in &req.nodes {
        if let Some(p) = &n.parent { g.node_mut(ids[&n.id]).unwrap().parent = Some(ids[p]); }
    }
    let mut es = BTreeMap::new();
    for e in &req.edges {
        let id = g.add_edge(t::Edge { source: ids[&e.s], target: ids[&e.t] });
        g.set_edge_arrows(id, t::EdgeArrows { source: false, target: true });
        if !e.label.is_empty() {
            let (w, h) = label_size(&e.label);
            g.set_edge_label(id, Some(t::EdgeLabel { text: e.label.clone(), size: t::Size { width: w, height: h }, position: t::LabelPosition::Unset, percentage: 0.0 }));
        }
        es.insert(e.id.clone(), id);
    }
    Built { g, n: ids, e: es }
}

/// A lock on a contained node is relative to the Container's content origin.
fn lock(b: &mut Built, req: &Req, id: &str, at: P, boxes: &BTreeMap<String, R>) {
    let mut p = at;
    if let Some(parent) = req.node(id).and_then(|n| n.parent.clone()) {
        let Some(pb) = boxes.get(&parent) else { return };
        let i = insets(req.node(&parent).unwrap());
        p = [at[0] - pb[0] - i.left, at[1] - pb[1] - i.top];
    }
    let contained = !req.node(id).unwrap().container;
    let n = b.g.node_mut(b.n[id]).unwrap();
    n.locked_position = Some(pt(p));
    if let (true, Some(r)) = (contained, boxes.get(id)) { n.size = t::Size { width: r[2], height: r[3] }; }
}

pub fn layout(req: &Req, mode: &str) -> Result<Out, String> {
    let mut b = build(req);
    let empty = BTreeMap::new();
    let prev = req.prev.as_ref();
    let mut known = prev.map_or(&empty, |p| &p.out.boxes).clone();
    if mode == "hold" {
        for n in &req.nodes {
            if let Some(r) = known.get(&n.id).copied() { lock(&mut b, req, &n.id, [r[0], r[1]], &known.clone()); }
        }
    }
    for (id, p) in &req.pins {
        if !b.n.contains_key(id) { continue; }
        known.entry(id.clone()).and_modify(|r| { r[0] = p[0]; r[1] = p[1]; });
        lock(&mut b, req, id, *p, &known.clone());
    }
    let seeds = if req.seeds.is_empty() { vec![1] } else { req.seeds.clone() };
    let opts = t::LayoutOptions { seeds, max_concurrency: if cfg!(target_arch = "wasm32") { 1 } else { 0 } };
    let mut res = t::Engine.layout(&b.g, &opts).map_err(|e| format!("{e:?}"))?;
    let mut note = format!("seed {}", res.report.selected_seed);
    if mode == "close" {
        if let Some(prev) = prev {
            let preq = Req { nodes: prev.nodes.clone(), edges: prev.edges.clone(), prev: None, pins: Default::default(), ..req.clone() };
            let pb = build(&preq);
            let old: Option<t::LayoutResult> = serde_json::from_value(prev.out.raw.clone()).ok();
            if let Some(old) = old {
                let ok = bc::continue_board(&board(&preq, &pb, &old), &old, &board(req, &b, &res), &b.g, &mut res);
                note += if ok { ", continued" } else { ", not continued" };
            } else { note += ", no previous result"; }
        }
    }
    Ok(export(req, &b, &res, note))
}

fn abs(req: &Req, id: &str) -> String {
    let mut a = req.ancestors(id);
    a.reverse();
    a.push(id.into());
    a.join(".")
}

fn board(req: &Req, b: &Built, res: &t::LayoutResult) -> bc::ContinuityBoard {
    let pos: BTreeMap<&str, usize> = req.nodes.iter().enumerate().map(|(i, n)| (n.id.as_str(), i)).collect();
    bc::ContinuityBoard {
        root_alignable: true,
        direction: req.dir.clone(),
        tala_seeds: None,
        objects: req.nodes.iter().map(|n| {
            let id = b.n[&n.id];
            let s = label_size(&n.label);
            let st = res.node_labels.get(&id);
            bc::ContinuityObject {
                node: id, abs_id: abs(req, &n.id), id: n.id.clone(), label: n.label.clone(), shape: String::new(),
                is_container: n.container, visible: true, alignable: true, sql_columns: None,
                parent: n.parent.as_ref().map(|p| pos[p.as_str()]),
                label_size: (s.0 as i64, s.1 as i64),
                label_position: st.map(|s| s.position).or(b.g.node(id).map(|n| n.label_position)),
                icon_position: None,
            }
        }).collect(),
        edges: req.edges.iter().enumerate().map(|(i, e)| bc::ContinuityEdge {
            id: b.e[&e.id], abs_id: e.id.clone(), source: pos[e.s.as_str()], target: pos[e.t.as_str()],
            source_arrow: false, target_arrow: true, index: i as i64,
        }).collect(),
        group_supported: true,
        leaf_supported: true,
    }
}

/// Routes `stale` with TALA on Nodes that are already placed. Other routes stay as they are.
pub fn route_on(req: &Req, stale: &[String], out: &mut Out) -> Result<(), String> {
    let mut b = build(req);
    for (id, r) in &out.boxes { let n = b.n[id]; b.g.set_initial_position(n, Some(pt([r[0], r[1]]))); b.g.node_mut(n).unwrap().size = t::Size { width: r[2], height: r[3] }; }
    for (id, r) in &out.routes { b.g.set_edge_route(b.e[id], r.iter().map(|p| pt(*p)).collect()); }
    // Routing alone refuses labels without a position. TALA still moves them if another spot is better.
    for e in &req.edges { if !e.label.is_empty() { let (w, h) = label_size(&e.label); b.g.set_edge_label(b.e[&e.id], Some(t::EdgeLabel { text: e.label.clone(), size: t::Size { width: w, height: h }, position: t::LabelPosition::InsideMiddleCenter, percentage: 0.5 })); } }
    let ids: Vec<_> = stale.iter().map(|s| b.e[s]).collect();
    if ids.is_empty() { return Ok(()); }
    let opts = t::LayoutOptions { seeds: vec![1], max_concurrency: 1 };
    let res = t::Engine.route_edges_selected(&b.g, &opts, &ids).map_err(|e| format!("{e:?}"))?;
    let got = export(req, &b, &res, String::new());
    for (id, r) in &got.boxes { if (0..4).any(|i| (r[i] - out.boxes[id][i]).abs() > 0.5) { out.note += &format!(", router moved {id}"); break; } }
    for id in stale { if let Some(r) = got.routes.get(id) { out.routes.insert(id.clone(), r.clone()); } if let Some(l) = got.labels.get(id) { out.labels.insert(id.clone(), *l); } }
    Ok(())
}

fn export(req: &Req, b: &Built, res: &t::LayoutResult, note: String) -> Out {
    let mut o = Out { note, ..Default::default() };
    for n in &req.nodes { if let Some(r) = res.boxes.get(&b.n[&n.id]) { o.boxes.insert(n.id.clone(), [r.origin.x, r.origin.y, r.size.width, r.size.height]); } }
    for e in &req.edges {
        let id = b.e[&e.id];
        if let Some(r) = res.routes.get(&id) {
            let pts: Vec<P> = r.iter().map(|p| [p.x, p.y]).collect();
            if !e.label.is_empty() {
                let (w, h) = label_size(&e.label);
                let c = label_center(&pts, res.edge_labels.get(&id), w, h);
                o.labels.insert(e.id.clone(), [c[0] - w / 2.0, c[1] - h / 2.0, w, h]);
            }
            o.routes.insert(e.id.clone(), pts);
        }
    }
    o.raw = serde_json::to_value(res).unwrap_or_default();
    o
}

/// Same rule as D2's `Position.GetPointOnRoute`: a label sits on the line or just beside it.
fn label_center(pts: &[P], l: Option<&t::EdgeLabel>, w: f64, h: f64) -> P {
    use t::LabelPosition::*;
    let Some(l) = l else { return hold::along(pts, 0.5) };
    let at = match l.position { InsideMiddleLeft | OutsideTopLeft | OutsideBottomLeft => 0.25, InsideMiddleRight | OutsideTopRight | OutsideBottomRight => 0.75, UnlockedTop | UnlockedMiddle | UnlockedBottom => l.percentage, _ => 0.5 };
    let side = match l.position { OutsideTopLeft | OutsideTopCenter | OutsideTopRight | UnlockedTop => -1.0, OutsideBottomLeft | OutsideBottomCenter | OutsideBottomRight | UnlockedBottom => 1.0, _ => 0.0 };
    let c = hold::along(pts, at);
    let (a, b) = (hold::along(pts, (at - 0.001).max(0.0)), hold::along(pts, (at + 0.001).min(1.0)));
    let len = (a[0] - b[0]).hypot(a[1] - b[1]).max(1e-9);
    let n = [(a[1] - b[1]) / len * side, (b[0] - a[0]) / len * side];
    [c[0] + n[0] * (w / 2.0 + 6.5), c[1] + n[1] * (h / 2.0 + 6.5)]
}
