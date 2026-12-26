//! The Timeline's ruler and tracks, drawn and handled in one `canvas`. Same rules as in egui.
use crate::kit::{self, a, c, mix, put};
use crate::{App, Message};
use iced::alignment::Horizontal::{Center, Left, Right};
use iced::mouse::{self, Interaction};
use iced::widget::Action;
use iced::widget::canvas::{self, Event, Frame, Geometry, Path, Stroke};
use iced::{Color, Point, Rectangle, Renderer, Size, border, keyboard};
use scene::model::{LENGTH, Track};
use scene::theme::{icon, track};

const HEAD: f32 = 224.0;
const RULER: f32 = 28.0;
const ROW: f32 = 29.0;
const MARKERS: [(f64, &str); 3] = [(1.8, "Cache"), (6.0, "New layout"), (11.2, "Closing")];

pub struct Lane<'a>(pub &'a App);

#[derive(Default)]
pub struct State {
    command: bool,
    drag: Option<Drag>,
    scrub: bool,
}
#[derive(Clone, Copy)]
struct Drag {
    action: usize,
    edge: i8,
    start: f64,
    end: f64,
    grabbed: f64,
}

/// Where moments are, in points from the canvas's left edge.
#[derive(Clone, Copy)]
struct Scale {
    zoom: f32,
    fit: f32,
    from: f64,
    longest: f64,
}
impl Scale {
    const ORIGIN: f32 = HEAD + 16.0;
    fn x(&self, t: f64) -> f32 {
        Self::ORIGIN + (t - self.from) as f32 * self.zoom
    }
    fn t(&self, x: f32) -> f64 {
        self.from + ((x - Self::ORIGIN) / self.zoom) as f64
    }
}

impl Lane<'_> {
    fn scale(&self, bounds: Rectangle) -> Scale {
        let seen = bounds.width - HEAD - 64.0;
        let fit = seen / LENGTH as f32;
        let zoom = fit * self.0.lane.0;
        let longest = (LENGTH - (seen / zoom) as f64).max(0.0);
        Scale { zoom, fit, from: self.0.lane.1.clamp(0.0, longest), longest }
    }
    fn rows(&self) -> Vec<(Option<usize>, Track, &'static str)> {
        let mut rows = vec![(None, Track::Structure, "Structure")];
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
            rows.push((Some(self.0.model.find(e)), k, name));
        }
        rows
    }
    fn bars(&self, s: Scale) -> impl Iterator<Item = (usize, Rectangle)> {
        let actions = &self.0.model.actions;
        self.rows().into_iter().enumerate().flat_map(move |(n, (who, kind, _))| {
            let y = RULER + n as f32 * ROW;
            actions.iter().enumerate().filter(move |(_, k)| k.element == who && k.track == kind).map(move |(i, k)| {
                (i, Rectangle { x: s.x(k.start), y: y + 4.0, width: s.x(k.end) - s.x(k.start), height: ROW - 8.5 })
            })
        })
    }
    /// The bar under the pointer, and which end of it.
    fn under(&self, s: Scale, p: Point) -> Option<(usize, i8)> {
        if p.x < HEAD {
            return None;
        }
        let (i, b) = self.bars(s).filter(|(_, b)| Rectangle { x: b.x - 3.0, width: b.width + 6.0, ..*b }.contains(p)).last()?;
        let edge = if p.x < b.x + 6.0 { -1 } else if p.x > b.x + b.width - 6.0 { 1 } else { 0 };
        Some((i, edge))
    }
    fn dragged(&self, d: Drag, s: Scale, x: f32) -> Message {
        let app = self.0;
        let mut by = s.t(x) - d.grabbed;
        let mut guide = None;
        if app.snap {
            let others = app.model.actions.iter().enumerate().filter(|(i, _)| *i != d.action).flat_map(|(_, k)| [k.start, k.end]);
            let marks: Vec<f64> = others.chain(MARKERS.map(|m| m.0)).chain([0.0, app.t]).collect();
            let ends = [(d.edge <= 0).then_some(d.start), (d.edge >= 0).then_some(d.end)];
            let best = ends.iter().flatten().flat_map(|e| marks.iter().map(move |m| (m - (e + by), *m))).min_by(|x, y| x.0.abs().total_cmp(&y.0.abs()));
            if let Some((off, at)) = best.filter(|b| b.0.abs() < (7.0 / s.zoom) as f64) {
                by += off;
                guide = Some(at);
            }
        }
        let (start, end) = match d.edge {
            -1 => ((d.start + by).clamp(0.0, d.end - 0.2), d.end),
            1 => (d.start, (d.end + by).clamp(d.start + 0.2, LENGTH)),
            _ => {
                let start = (d.start + by).clamp(0.0, LENGTH - (d.end - d.start));
                (start, start + d.end - d.start)
            }
        };
        Message::Move { action: d.action, start, end, guide }
    }
}

impl canvas::Program<Message> for Lane<'_> {
    type State = State;

    fn update(&self, st: &mut State, event: &Event, bounds: Rectangle, cursor: mouse::Cursor) -> Option<Action<Message>> {
        let s = self.scale(bounds);
        let at = cursor.position().map(|p| Point::new(p.x - bounds.x, p.y - bounds.y));
        let inside = cursor.position_in(bounds);
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(m)) => {
                st.command = m.command();
                None
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let p = inside.filter(|p| p.x > HEAD)?;
                let (dx, dy) = match *delta {
                    mouse::ScrollDelta::Lines { x, y } => (x * 40.0, y * 40.0),
                    mouse::ScrollDelta::Pixels { x, y } => (x, y),
                };
                let (mut zoom, mut from) = (s.zoom, s.from);
                if st.command {
                    zoom = (s.zoom * (dy / 200.0).exp()).clamp(s.fit, 900.0);
                    let x = p.x - Scale::ORIGIN;
                    from += (x / s.zoom - x / zoom) as f64;
                } else {
                    from = (from - ((dx + dy) / s.zoom) as f64).min(s.longest);
                }
                Some(Action::publish(Message::Lane(zoom / s.fit, from.max(0.0))).and_capture())
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let p = inside?;
                if p.x < HEAD {
                    let row = ((p.y - RULER) / ROW).floor();
                    let who = self.rows().get(row as usize).filter(|_| row >= 0.0).map(|r| r.0);
                    return who.map(|who| Action::publish(Message::Select(who)).and_capture());
                }
                if let Some((action, edge)) = self.under(s, p) {
                    let k = &self.0.model.actions[action];
                    st.drag = Some(Drag { action, edge, start: k.start, end: k.end, grabbed: s.t(p.x) });
                    return Some(Action::publish(Message::Select(k.element.or(self.0.selected))).and_capture());
                }
                st.scrub = true;
                Some(Action::publish(Message::Scrub(s.t(p.x))).and_capture())
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let x = at?.x;
                if let Some(d) = st.drag {
                    Some(Action::publish(self.dragged(d, s, x)).and_capture())
                } else if st.scrub {
                    Some(Action::publish(Message::Scrub(s.t(x))).and_capture())
                } else {
                    inside.map(|_| Action::request_redraw())
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let held = st.drag.take().is_some() || st.scrub;
                st.scrub = false;
                held.then(|| Action::publish(Message::Released))
            }
            _ => None,
        }
    }

    fn mouse_interaction(&self, st: &State, bounds: Rectangle, cursor: mouse::Cursor) -> Interaction {
        let over = || self.under(self.scale(bounds), cursor.position_in(bounds)?).map(|h| h.1);
        match (st.drag.map(|d| d.edge).or_else(over), st.drag) {
            (Some(0), Some(_)) => Interaction::Grabbing,
            (Some(0), None) => Interaction::Grab,
            (Some(_), _) => Interaction::ResizingHorizontally,
            _ => Interaction::default(),
        }
    }

    fn draw(&self, st: &State, renderer: &Renderer, _: &iced::Theme, bounds: Rectangle, cursor: mouse::Cursor) -> Vec<Geometry> {
        let app = self.0;
        let t = app.theme;
        let s = self.scale(bounds);
        let (w, h) = (bounds.width, bounds.height);
        let mut f = Frame::new(renderer, bounds.size());
        let box_ = |f: &mut Frame, x: f32, y: f32, w: f32, h: f32, color: Color| f.fill_rectangle(Point::new(x, y), Size::new(w, h), color);

        // Row heads.
        let rows = self.rows();
        for (n, (who, _, property)) in rows.iter().enumerate() {
            let y = RULER + n as f32 * ROW;
            let mid = y + ROW / 2.0;
            let on = who.is_some() && *who == app.selected;
            if on {
                box_(&mut f, 0.0, y, w, ROW, a(t.accent_soft, 0.5));
            }
            box_(&mut f, 0.0, y + ROW - 1.0, w, 1.0, a(t.line, 0.6));
            let e = who.map(|i| &app.model.elements[i]);
            let (g, tint) = e.map_or((icon::DIAGRAM, t.soft), |e| crate::badge(e, &t));
            put(&mut f, Point::new(25.0, mid), Center, g, kit::ICON, 13.0, c(tint));
            put(&mut f, Point::new(41.0, mid), Left, e.map_or("Diagram", |e| &e.label), kit::REGULAR, 12.5, c(if on { t.ink } else { t.soft }));
            put(&mut f, Point::new(HEAD - 14.0, mid), Right, *property, kit::REGULAR, 11.5, c(t.faint));
        }
        box_(&mut f, 0.0, RULER - 1.0, w, 1.0, c(t.line));
        box_(&mut f, HEAD - 1.0, 0.0, 1.0, h, c(t.line));

        // Iced puts what is clipped below the rest of its frame, so the tracks get a frame of their own.
        let under = f.into_geometry();
        let mut f = Frame::new(renderer, bounds.size());
        let area = Rectangle { x: HEAD, y: 0.0, width: w - HEAD, height: h };
        f.with_clip(area, |f| {
            let step = [0.1, 0.25, 0.5, 1.0, 2.0, 5.0].into_iter().find(|v| *v as f32 * s.zoom > 58.0).unwrap_or(10.0);
            let mut at = (s.from / step).floor() * step;
            while at <= LENGTH + 0.001 && s.x(at) < w {
                let x = s.x(at).round();
                box_(f, x, RULER, 1.0, h, a(t.line, 0.65));
                box_(f, x, RULER - 7.0, 1.0, 7.0, c(t.hover));
                if !MARKERS.iter().any(|m| x + 26.0 > s.x(m.0) && x < s.x(m.0) + 30.0 + m.1.len() as f32 * 6.5) {
                    let text = if step < 1.0 { format!("{at:.1}") } else { format!("{at:.0} s") };
                    put(f, Point::new(x + 5.0, RULER / 2.0), Left, text, kit::REGULAR, 11.0, c(t.faint));
                }
                at += step;
            }
            let hover = cursor.position_in(bounds).and_then(|p| self.under(s, p)).map(|h| h.0);
            for (i, b) in self.bars(s) {
                self.bar(f, b, i, st.drag.map(|d| d.action).or(hover) == Some(i));
            }
            for (at, name) in MARKERS {
                let x = s.x(at).round();
                box_(f, x, 5.0, 1.0, h, a(t.faint, 0.45));
                let size = Size::new(kit::width(name, kit::MEDIUM, 10.5) + 22.0, 17.0);
                f.fill(&Path::rounded_rectangle(Point::new(x, 5.0), size, border::radius(4)), c(t.hover));
                put(f, Point::new(x + 9.0, 13.5), Center, icon::FLAG, kit::ICON, 9.5, c(t.soft));
                put(f, Point::new(x + 16.0, 13.5), Left, name, kit::MEDIUM, 10.5, c(t.ink));
            }
            if let Some(g) = app.guide {
                box_(f, s.x(g), RULER, 1.0, h, c(t.accent));
            }
            let x = s.x(app.t);
            box_(f, x - 0.75, 8.0, 1.5, h, c(t.accent));
            let tip = [(-6.0, 4.0), (6.0, 4.0), (6.0, 12.0), (0.0, 19.0), (-6.0, 12.0)];
            f.fill(&Path::new(|b| tip.iter().for_each(|(dx, y)| b.line_to(Point::new(x + dx, *y)))), c(t.accent));
        });
        vec![under, f.into_geometry()]
    }
}

impl Lane<'_> {
    fn bar(&self, f: &mut Frame, b: Rectangle, i: usize, over: bool) {
        let t = self.0.theme;
        let act = &self.0.model.actions[i];
        let hue = track(act.track);
        let shape = Path::rounded_rectangle(b.position(), b.size(), border::radius(5));
        f.fill(&shape, a(hue, if t.dark { 0.34 } else { 0.24 } + if over { 0.12 } else { 0.0 }));
        let ink = if t.dark { t.ink } else { mix(hue, [0; 3], 0.55) };
        let mid = b.center_y();
        if act.name == "Rearrange" {
            // Slivers show the stagger: Nodes leave and arrive one after the other.
            let n = 7;
            for k in 0..n {
                let v = k as f32 / (n - 1) as f32;
                let (x, y) = (b.x + v * b.width * 0.45, b.y + 2.0 + v * (b.height - 4.0));
                f.fill_rectangle(Point::new(x, y), Size::new(b.width * 0.55, 1.0), a(hue, 0.85));
            }
            let size = Size::new(kit::width(act.name, kit::MEDIUM, 11.0) + 8.0, 14.0);
            f.fill(&Path::rounded_rectangle(Point::new(b.x + 6.0, mid - 7.0), size, border::radius(4)), a(t.panel, 0.72));
        }
        if over {
            f.stroke(&shape, Stroke::default().with_color(c(hue)).with_width(1.25));
        }
        let edge = border::Radius { top_left: 5.0, bottom_left: 5.0, ..Default::default() };
        f.fill(&Path::rounded_rectangle(b.position(), Size::new(3.0, b.height), edge), c(hue));
        f.with_clip(Rectangle { x: b.x.max(HEAD), width: (b.x + b.width - 4.0 - b.x.max(HEAD)).max(0.0), ..b }, |f| {
            put(f, Point::new(b.x + 10.0, mid), Left, act.name, kit::MEDIUM, 11.0, c(ink));
        });
    }
}
