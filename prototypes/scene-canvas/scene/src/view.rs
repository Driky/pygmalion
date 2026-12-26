//! What both editors do with the canvas besides drawing: where the view is, and the maths of the
//! selection handles. The toolkits draw the handles themselves. Everything here is in pixels.
use crate::kurbo::{Affine, Point, Rect, Size, Vec2};
use crate::model::{FRAME, Model, World};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct View {
    /// Pixels per Scene unit.
    pub zoom: f64,
    /// The Scene point in the middle of the canvas.
    pub center: Point,
}

impl View {
    pub fn fit(size: Size) -> Self {
        Self { zoom: (size.width / FRAME.width()).min(size.height / FRAME.height()) * 0.95, center: FRAME.center() }
    }
    pub fn affine(&self, size: Size) -> Affine {
        Affine::translate(size.to_vec2() / 2.0) * Affine::scale(self.zoom) * Affine::translate(-self.center.to_vec2())
    }
    pub fn pan(&mut self, by: Vec2) {
        self.center -= by / self.zoom;
    }
    /// Zooms while keeping the point under the pointer in place.
    pub fn zoom_at(&mut self, at: Point, size: Size, factor: f64) {
        let from = at - size.to_vec2() / 2.0;
        let zoom = (self.zoom * factor).clamp(0.05, 60.0);
        self.center += from.to_vec2() / self.zoom - from.to_vec2() / zoom;
        self.zoom = zoom;
    }
    /// The motion used for measuring: fast zoom and pan at the same time.
    pub fn shake(size: Size, t: f64) -> Self {
        let fit = Self::fit(size);
        Self {
            zoom: fit.zoom * (1.0 + 2.5 * (0.5 - 0.5 * (t * 1.7).cos())),
            center: Point::new(700.0 + 400.0 * (t * 1.1).sin(), 540.0 + 250.0 * (t * 1.3).cos()),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Grip {
    Body,
    Corner(usize),
    Rotate,
}

/// The selection frame of one Element, in canvas pixels.
#[derive(Clone, Copy, Debug)]
pub struct Handles {
    pub corners: [Point; 4],
    pub knob: Point,
    pub top: Point,
    pub center: Point,
}

impl Handles {
    pub fn of(world: &World, element: usize, camera: Affine, density: f64) -> Option<Self> {
        let d = &world.elements[element];
        if !d.present {
            return None;
        }
        let tf = camera * d.affine;
        let r = d.rect;
        let c = |x, y| tf * Point::new(x, y);
        let corners = [c(r.x0, r.y0), c(r.x1, r.y0), c(r.x1, r.y1), c(r.x0, r.y1)];
        let top = corners[0].midpoint(corners[1]);
        let center = corners[0].midpoint(corners[2]);
        let up = (top - center).normalize();
        Some(Self { corners, top, center, knob: top + up * 24.0 * density })
    }
    pub fn grip(&self, p: Point, density: f64) -> Option<Grip> {
        let near = |q: Point| (q - p).hypot() < 9.0 * density;
        if near(self.knob) {
            return Some(Grip::Rotate);
        }
        if let Some(i) = self.corners.iter().position(|c| near(*c)) {
            return Some(Grip::Corner(i));
        }
        let inside = (0..4).all(|i| (self.corners[(i + 1) % 4] - self.corners[i]).cross(p - self.corners[i]) >= 0.0);
        inside.then_some(Grip::Body)
    }
}

/// Applies one step of a drag on a handle.
pub fn drag(model: &mut Model, element: usize, grip: Grip, h: &Handles, from: Point, to: Point, zoom: f64) {
    let s = &mut model.elements[element].style;
    let (a, b) = (from - h.center, to - h.center);
    match grip {
        Grip::Body => s.offset += (to - from) / zoom,
        Grip::Corner(_) => s.scale = (s.scale * b.hypot() / a.hypot().max(1.0)).clamp(0.1, 20.0),
        Grip::Rotate => {
            let mut d = b.atan2() - a.atan2();
            d -= (d / std::f64::consts::TAU).round() * std::f64::consts::TAU;
            s.rotation += d;
        }
    }
}

/// How much of the magenta test mark shows around a rectangle the toolkit drew exactly over it.
/// Returns (pixels still magenta, widest run of them in a row or column).
pub fn leftover(rgba: &[u8], width: usize) -> (usize, usize) {
    let hit = |i: usize| {
        let p = &rgba[i * 4..i * 4 + 4];
        p[0] > 160 && p[2] > 160 && p[1] < 110
    };
    let (n, height) = (rgba.len() / 4, rgba.len() / 4 / width);
    let total = (0..n).filter(|i| hit(*i)).count();
    let mut widest = 0;
    // A shifted outline leaves a strip: take the shorter of its two directions at each pixel.
    for i in (0..n).filter(|i| hit(*i)) {
        let (x, y) = (i % width, i / width);
        let row = (x..width).take_while(|x| hit(y * width + x)).count();
        let col = (y..height).take_while(|y| hit(y * width + x)).count();
        widest = widest.max(row.min(col));
    }
    (total, widest)
}

/// The Element a Rect of the frame is measured in. Handy for "zoom to selection".
pub fn zoom_to(world: &World, element: usize, size: Size) -> View {
    let d = &world.elements[element];
    let r: Rect = d.affine.transform_rect_bbox(d.rect);
    View { zoom: (size.width / r.width()).min(size.height / r.height()) * 0.35, center: r.center() }
}
