//! A slice of the Timeline: transport, ruler with Markers, tracks with Actions that can be dragged
//! and stretched with snapping. The bars are the animation, so the canvas follows at once.
use crate::App;
use crate::kit::{self, W, a, c, font};
use eframe::egui::{self, Align2, Color32, CursorIcon, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use scene::model::{LENGTH, Track};
use scene::theme::{icon, track};

pub struct Lane {
    /// Points per second, and the moment at the left edge.
    zoom: f32,
    from: f64,
    drag: Option<Drag>,
    guide: Option<f64>,
}
impl Default for Lane {
    fn default() -> Self {
        Self { zoom: 0.0, from: 0.0, drag: None, guide: None }
    }
}
#[derive(Clone, Copy)]
struct Drag {
    action: usize,
    edge: i8,
    start: f64,
    end: f64,
    grabbed: f64,
}

const HEAD: f32 = 224.0;
const ROW: f32 = 29.0;
const MARKERS: [(f64, &str); 3] = [(1.8, "Cache"), (6.0, "New layout"), (11.2, "Closing")];

fn clock(t: f64) -> String {
    let f = (t * 60.0).round() as u32;
    format!("{}:{:02}.{:02}", f / 3600, f / 60 % 60, f % 60 * 100 / 60)
}

impl App {
    pub fn timeline(&mut self, ui: &mut Ui, rect: Rect) {
        let t = self.theme;
        let p = ui.painter().clone();

        // Transport.
        let y = rect.top() + 23.0;
        let button = |x: f32| Rect::from_center_size(pos2(x, y), vec2(30.0, 30.0));
        if kit::icon_button(ui, &t, button(rect.left() + 25.0), icon::START, false, "To the start").clicked() {
            self.seek(0.0);
        }
        let (g, name) = if self.playing { (icon::PAUSE, "Pause") } else { (icon::PLAY, "Play") };
        if kit::icon_button(ui, &t, button(rect.left() + 57.0), g, false, name).clicked() {
            self.playing = !self.playing;
        }
        if kit::icon_button(ui, &t, button(rect.left() + 89.0), icon::LOOP, self.looping, "Loop").clicked() {
            self.looping = !self.looping;
        }
        kit::digits(&p, pos2(rect.left() + 118.0, y), &clock(self.t), 13.0, c(t.ink));
        kit::digits(&p, pos2(rect.left() + 172.0, y), &clock(LENGTH), 13.0, c(t.faint));
        if kit::icon_button(ui, &t, button(rect.right() - 95.0), icon::SNAP, self.snap, "Snap").clicked() {
            self.snap = !self.snap;
        }
        let zoom_out = kit::icon_button(ui, &t, button(rect.right() - 61.0), icon::MINUS, false, "Zoom out").clicked();
        let zoom_in = kit::icon_button(ui, &t, button(rect.right() - 27.0), icon::PLUS, false, "Zoom in").clicked();

        let area = Rect::from_min_max(pos2(rect.left() + HEAD, rect.top() + 46.0), rect.max);
        let ruler = Rect::from_min_max(area.min, pos2(area.right(), area.top() + 28.0));
        let fit = (area.width() - 64.0) / LENGTH as f32;
        if self.lane.zoom == 0.0 {
            self.lane.zoom = fit;
        }
        let input = ui.interact(area, kit::id("lane"), Sense::click_and_drag());
        input.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, "Actions"));
        let pointer = ui.input(|i| i.pointer.latest_pos());
        let mut zoom_by = if zoom_in { 1.4 } else if zoom_out { 1.0 / 1.4 } else { 1.0 };
        if input.contains_pointer() {
            let (scroll, z) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta()));
            zoom_by *= z;
            self.lane.from -= ((scroll.x + scroll.y) / self.lane.zoom) as f64;
        }
        let origin = area.left() + 16.0;
        if zoom_by != 1.0 {
            let at = pointer.filter(|q| area.contains(*q)).map_or(area.center().x, |q| q.x) - origin;
            let new = (self.lane.zoom * zoom_by).clamp(fit, 900.0);
            self.lane.from += (at / self.lane.zoom - at / new) as f64;
            self.lane.zoom = new;
        }
        self.lane.from = self.lane.from.clamp(0.0, (LENGTH - ((area.width() - 64.0) / self.lane.zoom) as f64).max(0.0));
        let (zoom, from) = (self.lane.zoom, self.lane.from);
        let x_of = |s: f64| origin + ((s - from) as f32) * zoom;
        let t_of = |x: f32| from + ((x - origin) / zoom) as f64;

        // Tracks.
        p.hline(rect.x_range(), area.top() - 0.5, Stroke::new(1.0, c(t.line)));
        let lanes = p.with_clip_rect(area);
        let step = [0.1, 0.25, 0.5, 1.0, 2.0, 5.0].into_iter().find(|s| *s as f32 * zoom > 58.0).unwrap_or(10.0);
        let mut s = (from / step).floor() * step;
        while x_of(s) < area.right() {
            let x = x_of(s);
            if s >= 0.0 && s <= LENGTH + 0.001 {
                lanes.vline(x, ruler.bottom()..=area.bottom(), Stroke::new(1.0, a(t.line, 0.65)));
                let label = if step < 1.0 { format!("{s:.1}") } else { format!("{s:.0} s") };
                let covered = MARKERS.iter().any(|m| x + 26.0 > x_of(m.0) && x < x_of(m.0) + 30.0 + m.1.len() as f32 * 6.5);
                if !covered {
                    lanes.text(pos2(x + 5.0, ruler.center().y), Align2::LEFT_CENTER, label, font(W::Regular, 11.0), c(t.faint));
                }
                lanes.vline(x, ruler.bottom() - 7.0..=ruler.bottom(), Stroke::new(1.0, c(t.hover)));
            }
            s += step;
        }
        p.hline(rect.x_range(), ruler.bottom() - 0.5, Stroke::new(1.0, c(t.line)));

        // One Track per property of an Element.
        let mut rows: Vec<(Option<usize>, Track, &str)> = vec![(None, Track::Structure, "Structure")];
        for (e, k, name) in [
            ("worker", Track::Effect, "Glow"),
            ("worker", Track::Emphasis, "Scale"),
            ("queue", Track::Flow, "Flow"),
            ("db", Track::Emphasis, "Scale"),
            ("lb", Track::Motion, "Rotation"),
            ("ops", Track::Emphasis, "Opacity"),
            ("globe", Track::Motion, "Rotation"),
            ("dashboard", Track::Motion, "Rotation"),
        ] {
            rows.push((Some(self.model.find(e)), k, name));
        }
        let mut hover_action = None;
        let head = p.with_clip_rect(Rect::from_min_max(rect.min, pos2(area.left(), rect.bottom())));
        for (n, (who, kind, property)) in rows.iter().enumerate() {
            let y0 = ruler.bottom() + n as f32 * ROW;
            let row = Rect::from_min_max(pos2(rect.left(), y0), pos2(rect.right(), y0 + ROW));
            if row.top() > rect.bottom() {
                break;
            }
            let on = who.is_some() && *who == self.selected;
            if on {
                p.rect_filled(row, 0.0, a(t.accent_soft, 0.5));
            }
            p.hline(rect.x_range(), row.bottom() - 0.5, Stroke::new(1.0, a(t.line, 0.6)));
            let label = who.map_or("Diagram", |i| self.model.elements[i].label.as_str());
            let (g, tint) = who.map_or((icon::DIAGRAM, t.soft), |i| match self.model.elements[i].kind {
                scene::Kind::Image(_) => (icon::IMAGE, t.faint),
                scene::Kind::Container => (icon::GROUP, self.model.elements[i].style.hue),
                _ => (icon::SHAPE, self.model.elements[i].style.hue),
            });
            head.text(pos2(rect.left() + 25.0, row.center().y), Align2::CENTER_CENTER, g, font(W::Icon, 13.0), c(tint));
            head.text(pos2(rect.left() + 41.0, row.center().y), Align2::LEFT_CENTER, label, font(W::Regular, 12.5), c(if on { t.ink } else { t.soft }));
            head.text(pos2(area.left() - 14.0, row.center().y), Align2::RIGHT_CENTER, property, font(W::Regular, 11.5), c(t.faint));
            let r = ui.interact(Rect::from_min_max(row.min, pos2(area.left(), row.bottom())), kit::id("track").with(n), Sense::click());
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{label}, {property}")));
            if r.clicked() {
                self.selected = *who;
            }
            for i in 0..self.model.actions.len() {
                let act = &self.model.actions[i];
                if act.element != *who || act.track != *kind {
                    continue;
                }
                let b = Rect::from_min_max(pos2(x_of(act.start), row.top() + 4.0), pos2(x_of(act.end), row.bottom() - 4.5));
                let near = b.expand2(vec2(3.0, 0.0));
                let over = pointer.is_some_and(|q| near.contains(q) && area.contains(q) && input.contains_pointer());
                if over {
                    let q = pointer.unwrap().x;
                    let edge = if q < b.left() + 6.0 { -1 } else if q > b.right() - 6.0 { 1 } else { 0 };
                    hover_action = Some((i, edge));
                }
                self.bar(&lanes, b, i, over || self.lane.drag.is_some_and(|d| d.action == i));
            }
        }
        p.vline(area.left() - 0.5, area.y_range(), Stroke::new(1.0, c(t.line)));

        // Markers sit in the ruler.
        for (at, name) in MARKERS {
            let x = x_of(at);
            let g = lanes.layout_no_wrap(name.into(), font(W::Medium, 10.5), c(t.ink));
            let b = Rect::from_min_size(pos2(x, ruler.top() + 5.0), vec2(g.size().x + 22.0, 17.0));
            lanes.rect_filled(b, 4.0, c(t.hover));
            lanes.vline(x + 0.5, b.top()..=area.bottom(), Stroke::new(1.0, a(t.faint, 0.45)));
            lanes.text(pos2(x + 9.0, b.center().y), Align2::CENTER_CENTER, icon::FLAG, font(W::Icon, 9.5), c(t.soft));
            lanes.galley(pos2(x + 16.0, b.center().y - g.size().y / 2.0), g, Color32::WHITE);
        }

        // Drag a bar, stretch it by its ends, or scrub.
        if input.drag_started()
            && let Some(q) = ui.input(|i| i.pointer.press_origin())
            && q.y > ruler.bottom()
            && let Some((i, edge)) = hover_action
        {
            let act = &self.model.actions[i];
            self.lane.drag = Some(Drag { action: i, edge, start: act.start, end: act.end, grabbed: t_of(q.x) });
            self.selected = act.element.or(self.selected);
        }
        self.lane.guide = None;
        if let (Some(d), Some(q)) = (self.lane.drag, pointer) {
            let mut by = t_of(q.x) - d.grabbed;
            if self.snap {
                let marks = self.model.actions.iter().enumerate().filter(|(i, _)| *i != d.action).flat_map(|(_, k)| [k.start, k.end]);
                let marks: Vec<f64> = marks.chain(MARKERS.map(|m| m.0)).chain([0.0, self.t]).collect();
                let mut ends = vec![];
                if d.edge <= 0 {
                    ends.push(d.start);
                }
                if d.edge >= 0 {
                    ends.push(d.end);
                }
                let best = ends.iter().flat_map(|e| marks.iter().map(move |m| (m - (e + by), *m))).min_by(|x, y| x.0.abs().total_cmp(&y.0.abs()));
                if let Some((off, at)) = best.filter(|b| b.0.abs() < (7.0 / zoom) as f64) {
                    by += off;
                    self.lane.guide = Some(at);
                }
            }
            let act = &mut self.model.actions[d.action];
            match d.edge {
                -1 => act.start = (d.start + by).clamp(0.0, d.end - 0.2),
                1 => act.end = (d.end + by).clamp(d.start + 0.2, LENGTH),
                _ => {
                    act.start = (d.start + by).clamp(0.0, LENGTH - (d.end - d.start));
                    act.end = act.start + d.end - d.start;
                }
            }
        } else if input.is_pointer_button_down_on()
            && let Some(q) = pointer
            && (input.dragged() || q.y < ruler.bottom() || hover_action.is_none())
        {
            self.playing = false;
            self.seek(t_of(q.x));
        }
        if input.clicked()
            && let Some((i, _)) = hover_action
        {
            self.selected = self.model.actions[i].element.or(self.selected);
        }
        if input.drag_stopped() {
            self.lane.drag = None;
        }
        if let Some(edge) = self.lane.drag.map(|d| d.edge).or(hover_action.map(|h| h.1)) {
            ui.ctx().set_cursor_icon(match (edge, self.lane.drag) {
                (0, Some(_)) => CursorIcon::Grabbing,
                (0, None) => CursorIcon::Grab,
                _ => CursorIcon::ResizeHorizontal,
            });
        }
        if let Some(g) = self.lane.guide {
            lanes.vline(x_of(g), ruler.bottom()..=area.bottom(), Stroke::new(1.0, c(t.accent)));
        }

        // Playhead.
        let x = x_of(self.t);
        lanes.vline(x, ruler.top() + 8.0..=area.bottom(), Stroke::new(1.5, c(t.accent)));
        let y = ruler.top() + 4.0;
        lanes.add(egui::Shape::convex_polygon(
            vec![pos2(x - 6.0, y), pos2(x + 6.0, y), pos2(x + 6.0, y + 8.0), pos2(x, y + 15.0), pos2(x - 6.0, y + 8.0)],
            c(t.accent),
            Stroke::NONE,
        ));
    }

    fn bar(&self, p: &egui::Painter, b: Rect, i: usize, over: bool) {
        let t = self.theme;
        let act = &self.model.actions[i];
        let col = track(act.track);
        p.rect_filled(b, 5.0, a(col, if t.dark { 0.34 } else { 0.24 } + if over { 0.12 } else { 0.0 }));
        if act.name == "Rearrange" {
            // Slivers show the stagger: Nodes leave and arrive one after the other.
            let q = p.with_clip_rect(b.intersect(p.clip_rect()));
            let n = 7;
            for k in 0..n {
                let s = k as f32 / (n - 1) as f32;
                let w = b.width() * 0.55;
                let x = b.left() + s * (b.width() - w);
                let y = b.top() + 2.0 + s * (b.height() - 4.0);
                let y = p.round_to_pixel_center(y);
                q.hline(x..=x + w, y, Stroke::new(1.0, a(col, 0.85)));
            }
        }
        if over {
            p.rect_stroke(b, 5.0, Stroke::new(1.25, c(col)), StrokeKind::Inside);
        }
        p.rect_filled(Rect::from_min_max(b.min, pos2(b.left() + 3.0, b.bottom())), egui::CornerRadius { nw: 5, sw: 5, ne: 0, se: 0 }, c(col));
        let ink = if t.dark { c(t.ink) } else { c(col).lerp_to_gamma(Color32::BLACK, 0.55) };
        let q = p.with_clip_rect(b.shrink2(vec2(4.0, 0.0)).intersect(p.clip_rect()));
        let g = q.layout_no_wrap(act.name.into(), font(W::Medium, 11.0), ink);
        let at = pos2(b.left() + 10.0, b.center().y - g.size().y / 2.0);
        if act.name == "Rearrange" {
            q.rect_filled(Rect::from_min_size(at, g.size()).expand2(vec2(4.0, 0.0)), 4.0, a(t.panel, 0.72));
        }
        q.galley(at, g, ink);
    }
}
