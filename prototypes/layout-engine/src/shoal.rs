use crate::*;
use merman_layout_shoal as s;
use std::hash::{Hash, Hasher};

fn sig(req_edges: &[E], id: &str) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut ids: Vec<_> = req_edges.iter().filter(|e| e.s == id || e.t == id).map(|e| &e.id).collect();
    ids.sort();
    ids.hash(&mut h);
    h.finish()
}

/// Smallest corner of the component a node belongs to, inside its own Container.
fn component_origin<'a>(prev: &'a Prev, id: &'a str) -> P {
    let parent: BTreeMap<&str, Option<&str>> = prev.nodes.iter().map(|n| (n.id.as_str(), n.parent.as_deref())).collect();
    let scope = parent.get(id).copied().flatten();
    let lift = |x: &str| -> Option<String> {
        let mut x = x.to_string();
        loop {
            let p = parent.get(x.as_str()).copied()?;
            if p == scope { return Some(x); }
            x = p?.to_string();
        }
    };
    let mut seen = vec![id.to_string()];
    let mut i = 0;
    while i < seen.len() {
        let cur = seen[i].clone();
        for e in &prev.edges {
            if let (Some(a), Some(b)) = (lift(&e.s), lift(&e.t)) {
                for (x, y) in [(&a, &b), (&b, &a)] { if *x == cur && !seen.contains(y) { seen.push(y.clone()); } }
            }
        }
        i += 1;
    }
    let mut o = [f64::MAX; 2];
    for id in seen { if let Some(r) = prev.out.boxes.get(&id) { o[0] = o[0].min(r[0]); o[1] = o[1].min(r[1]); } }
    o
}

pub fn layout(req: &Req, mode: &str) -> Result<Out, String> {
    let mut g = s::Graph::default();
    g.direction = if req.dir == "down" { s::Direction::Down } else { s::Direction::Right };
    let mut ids: BTreeMap<String, s::Endpoint> = BTreeMap::new();
    let (mut leaf, mut group) = (vec![], vec![]);
    for n in &req.nodes {
        if n.container { ids.insert(n.id.clone(), s::GroupId(group.len() as u32).into()); group.push(n); }
        else { ids.insert(n.id.clone(), s::NodeId(leaf.len() as u32).into()); leaf.push(n); }
    }
    let parent = |n: &N| n.parent.as_ref().and_then(|p| match ids[p] { s::Endpoint::Group(g) => Some(g), _ => None });
    for (i, n) in group.iter().enumerate() {
        let mut gs = s::GroupSpec::new(i as u32);
        gs.parent = parent(n);
        gs.padding = s::Insets { top: PAD, right: PAD, bottom: PAD, left: PAD };
        gs.title_position = s::TitlePosition::TopLeft;
        gs.min_size = s::Size { width: n.w, height: n.h };
        if !n.label.is_empty() { let (w, h) = label_size(&n.label); gs.title = Some(s::Size { width: w, height: h }); }
        g.groups.push(gs);
    }
    for (i, n) in leaf.iter().enumerate() {
        let mut ns = s::NodeSpec::new(s::Size { width: n.w, height: n.h }, i as u32);
        ns.parent = parent(n);
        if mode == "close" { if let Some(p) = &req.prev { if let (Some(r), Some(rank)) = (p.out.boxes.get(&n.id), p.out.ranks.get(&n.id)) {
            let c = [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0];
            ns.order_hint = Some(s::OrderHint { rank: *rank as i32, cross_key: if req.dir == "down" { c[0] } else { c[1] } });
            ns.order_hint_direction = Some(g.direction);
            let o = component_origin(p, &n.id);
            ns.set_position_hint(s::PositionHint { center: s::Point { x: c[0] - o[0], y: c[1] - o[1] }, size: s::Size { width: r[2], height: r[3] }, incident_signature: Some(sig(&p.edges, &n.id)) }, Some(sig(&req.edges, &n.id)));
        } } }
        g.nodes.push(ns);
    }
    for e in &req.edges {
        let mut es = s::EdgeSpec::new(ids[&e.s], ids[&e.t]);
        es.end_marker = s::MarkerMetrics { length: 9.0, width: 9.0 };
        es.shaft_width = 1.5;
        if !e.label.is_empty() { let (w, h) = label_size(&e.label); es.label = Some(s::Size { width: w, height: h }); }
        g.edges.push(es);
    }
    let mut o = s::Options::default();
    o.routing = s::RoutingStyle::Orthogonal;
    o.capture_node_ranks = true;
    let r = s::layout(&g, &o).map_err(|e| format!("{e:?}"))?;
    let mut out = Out { note: format!("{} reversed", r.stats.reversed_edges), ..Default::default() };
    for (i, n) in leaf.iter().enumerate() { let b = r.nodes[i]; out.boxes.insert(n.id.clone(), [b.x, b.y, b.width, b.height]); if let Some(k) = r.node_ranks.get(i) { out.ranks.insert(n.id.clone(), *k); } }
    for (i, n) in group.iter().enumerate() { let b = r.groups[i].rect; out.boxes.insert(n.id.clone(), [b.x, b.y, b.width, b.height]); }
    for (i, e) in req.edges.iter().enumerate() {
        out.routes.insert(e.id.clone(), r.edges[i].points.iter().map(|p| [p.x, p.y]).collect());
        if let Some(c) = r.edges[i].label_center { let (w, h) = label_size(&e.label); out.labels.insert(e.id.clone(), [c.x - w / 2.0, c.y - h / 2.0, w, h]); }
    }
    Ok(out)
}
