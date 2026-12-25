//! PROTOTYPE, throwaway. One JSON request in, one arrangement out, for both engines.
//! Used natively by `main.rs` (numbers) and as WebAssembly by the page (looks and feel).
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub mod hold;
pub mod metrics;
pub mod plan;
pub mod wire;
pub mod shoal;
pub mod tala;

pub type R = [f64; 4]; // x, y, w, h
pub type P = [f64; 2];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct N {
    pub id: String,
    pub w: f64,
    pub h: f64,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub container: bool,
    #[serde(default)]
    pub label: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct E {
    pub id: String,
    pub s: String,
    pub t: String,
    #[serde(default)]
    pub label: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Out {
    pub boxes: BTreeMap<String, R>,
    pub routes: BTreeMap<String, Vec<P>>,
    pub labels: BTreeMap<String, R>,
    #[serde(default)]
    pub ranks: BTreeMap<String, u32>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub raw: serde_json::Value,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prev {
    pub nodes: Vec<N>,
    pub edges: Vec<E>,
    pub out: Out,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Req {
    pub engine: String,
    /// fresh | close | hold (TALA's own locks) | place (our placement) | reroute (after a drag)
    pub mode: String,
    #[serde(default)]
    pub dir: String,
    #[serde(default)]
    pub seeds: Vec<i64>,
    pub nodes: Vec<N>,
    pub edges: Vec<E>,
    #[serde(default)]
    pub prev: Option<Prev>,
    /// Hand-placed Nodes: top-left in canvas coordinates.
    #[serde(default)]
    pub pins: BTreeMap<String, P>,
}

pub const CHAR: f64 = 6.6;
pub const PAD: f64 = 28.0;
pub const TITLE: f64 = 20.0;
pub fn label_size(s: &str) -> (f64, f64) {
    (s.chars().count() as f64 * CHAR + 8.0, 16.0)
}
impl Req {
    pub fn node(&self, id: &str) -> Option<&N> {
        self.nodes.iter().find(|n| n.id == id)
    }
    pub fn ancestors(&self, id: &str) -> Vec<String> {
        let mut out = vec![];
        let mut cur = self.node(id).and_then(|n| n.parent.clone());
        while let Some(p) = cur {
            cur = self.node(&p).and_then(|n| n.parent.clone());
            out.push(p);
        }
        out
    }
}

pub fn run(req: &Req) -> Result<Out, String> {
    let mut out = dispatch(req)?;
    // Drop points that lie on a straight run, so bends are counted alike.
    for r in out.routes.values_mut() {
        let mut i = 1;
        while i + 1 < r.len() {
            let (a, b, c) = (r[i - 1], r[i], r[i + 1]);
            if ((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])).abs() < 0.5 { r.remove(i); } else { i += 1; }
        }
    }
    Ok(out)
}
fn dispatch(req: &Req) -> Result<Out, String> {
    match (req.engine.as_str(), req.mode.as_str()) {
        ("tala", "place") | ("tala", "reroute") => hold::hold(req),
        ("tala", m) => tala::layout(req, m),
        ("shoal", "place") | ("shoal", "reroute") => hold::hold(req),
        ("shoal", m) if !req.pins.is_empty() => hold::around_pins(req, m),
        ("shoal", m) => shoal::layout(req, m),
        _ => Err("unknown engine or mode".into()),
    }
}

pub fn answer(input: &str) -> String {
    let v = (|| -> Result<serde_json::Value, String> {
        if input.starts_with("{\"plan\":") {
            #[derive(Deserialize)] struct W { plan: plan::PlanReq }
            let w: W = serde_json::from_str(input).map_err(|e| e.to_string())?;
            return serde_json::to_value(plan::plan(&w.plan)?).map_err(|e| e.to_string());
        }
        let req: Req = serde_json::from_str(input).map_err(|e| e.to_string())?;
        let out = run(&req)?;
        let m = metrics::measure(&req, &out);
        Ok(serde_json::json!({ "out": out, "metrics": m }))
    })();
    v.unwrap_or_else(|e| serde_json::json!({ "error": e })).to_string()
}

// Minimal C interface for the page.
#[unsafe(no_mangle)]
pub extern "C" fn buf(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len);
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}
#[unsafe(no_mangle)]
pub extern "C" fn call(ptr: *mut u8, len: usize) -> *mut u8 {
    let input = unsafe { String::from_utf8_unchecked(Vec::from_raw_parts(ptr, len, len)) };
    let text = answer(&input);
    let mut bytes = (text.len() as u32).to_le_bytes().to_vec();
    bytes.extend(text.into_bytes());
    Box::leak(bytes.into_boxed_slice()).as_mut_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn release(ptr: *mut u8, len: usize) {
    unsafe { drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len))) }
}
