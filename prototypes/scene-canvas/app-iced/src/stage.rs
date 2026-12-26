//! What Iced draws and handles on top of the picture: selection, handles, pan and zoom. In points.
use crate::kit::{self, a, c, put};
use crate::{App, Message};
use iced::mouse::{self, Interaction};
use iced::widget::Action;
use iced::widget::canvas::{self, Event, Frame, Geometry, Path, Stroke};
use iced::{Color, Point, Rectangle, Renderer, Size, border, keyboard, window};
use scene::kurbo::{self, Affine, Vec2};
use scene::stats::Series;
use scene::view::{Grip, Handles, View};
use std::time::Instant;

pub struct Stage<'a>(pub &'a App);

#[derive(Default)]
pub struct State {
    frame: Option<Instant>,
    command: bool,
    /// The Element held, how, and where the pointer was last.
    grab: Option<(usize, Grip, kurbo::Point)>,
    /// Panning, from the last pointer position.
    pan: Option<kurbo::Point>,
}

fn ku(p: Point) -> kurbo::Point {
    kurbo::Point::new(p.x as f64, p.y as f64)
}
fn pt(p: kurbo::Point) -> Point {
    Point::new(p.x as f32, p.y as f32)
}
pub fn size(b: Rectangle) -> kurbo::Size {
    kurbo::Size::new(b.width as f64, b.height as f64)
}

impl Stage<'_> {
    fn view(&self, b: Rectangle) -> View {
        self.0.view.unwrap_or(View::fit(size(b)))
    }
    fn camera(&self, b: Rectangle) -> Affine {
        self.view(b).affine(size(b))
    }
    fn handles(&self, i: Option<usize>, camera: Affine) -> Option<Handles> {
        Handles::of(&self.0.world, i?, camera, 1.0)
    }
}

impl canvas::Program<Message> for Stage<'_> {
    type State = State;

    fn update(&self, s: &mut State, event: &Event, bounds: Rectangle, cursor: mouse::Cursor) -> Option<Action<Message>> {
        let app = self.0;
        let at = cursor.position().map(|p| ku(p) - ku(bounds.position()).to_vec2());
        let over = cursor.is_over(bounds);
        let camera = self.camera(bounds);
        let zoom = self.view(bounds).zoom;
        let moved = |by: Vec2| {
            let mut v = self.view(bounds);
            v.pan(by);
            Some(Action::publish(Message::View(Some(v))).and_capture())
        };
        match event {
            // Iced repeats this event until no message comes back, so the message moves time within
            // this very frame. Answering only once per frame keeps it from running for ever.
            Event::Window(window::Event::RedrawRequested(now)) if app.live() => {
                if s.frame.replace(*now) == Some(*now) {
                    Some(Action::request_redraw())
                } else {
                    Some(Action::publish(Message::Frame(size(bounds))))
                }
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(m)) => {
                s.command = m.command();
                None
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if over => {
                let d = match *delta {
                    mouse::ScrollDelta::Lines { x, y } => Vec2::new(x as f64, y as f64) * 40.0,
                    mouse::ScrollDelta::Pixels { x, y } => Vec2::new(x as f64, y as f64),
                };
                if !s.command {
                    return moved(d);
                }
                let mut v = self.view(bounds);
                v.zoom_at(at?, size(bounds), (d.y / 200.0).exp());
                Some(Action::publish(Message::View(Some(v))).and_capture())
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Middle)) if over => {
                s.pan = at;
                None
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if over => {
                let p = at?;
                if app.tool == 1 {
                    s.pan = at;
                    return Some(Action::capture());
                }
                let hit = app.model.hit(&app.world, camera.inverse() * p);
                let grip = self.handles(app.selected, camera).and_then(|h| h.grip(p, 1.0));
                s.grab = match (grip, app.selected) {
                    (Some(grip), Some(i)) if grip != Grip::Body || hit == app.selected => Some((i, grip, p)),
                    _ => hit.map(|i| (i, Grip::Body, p)),
                };
                let pick = s.grab.map(|g| g.0);
                Some(Action::publish(Message::Select(pick)).and_capture())
            }
            Event::Mouse(mouse::Event::ButtonReleased(_)) => {
                let held = s.grab.take().is_some() | s.pan.take().is_some();
                held.then(Action::request_redraw)
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let to = at?;
                if let Some(from) = s.pan.replace(to) {
                    return moved(to - from);
                }
                s.pan = None;
                if let Some((i, grip, from)) = s.grab {
                    let handles = self.handles(Some(i), camera)?;
                    s.grab = Some((i, grip, to));
                    return Some(Action::publish(Message::Drag { element: i, grip, handles, from, to, zoom }).and_capture());
                }
                over.then(Action::request_redraw)
            }
            _ => None,
        }
    }

    fn draw(&self, s: &State, renderer: &Renderer, _: &iced::Theme, bounds: Rectangle, cursor: mouse::Cursor) -> Vec<Geometry> {
        let app = self.0;
        let t = app.theme;
        let mut f = Frame::new(renderer, bounds.size());
        let camera = self.camera(bounds);
        let quad = |h: &Handles| {
            Path::new(|b| {
                b.move_to(pt(h.corners[0]));
                h.corners[1..].iter().for_each(|q| b.line_to(pt(*q)));
                b.close();
            })
        };
        let blue = Stroke::default().with_color(c(t.accent)).with_width(1.5);
        let selected = self.handles(app.selected, camera);
        if app.align.is_some() {
            if let Some(h) = selected {
                f.fill(&quad(&h), Color::from_rgb8(0, 255, 0));
            }
            return vec![f.into_geometry()];
        }
        let under = cursor.position_in(bounds).and_then(|p| app.model.hit(&app.world, camera.inverse() * ku(p)));
        if s.grab.is_none()
            && under != app.selected
            && let Some(h) = self.handles(under, camera)
        {
            f.stroke(&quad(&h), blue.with_color(a(t.accent, 0.7)));
        }
        if let Some(h) = selected {
            f.stroke(&quad(&h), blue);
            f.stroke(&Path::line(pt(h.top), pt(h.knob)), blue);
            let mut dot = |p: Path| {
                f.fill(&p, Color::WHITE);
                f.stroke(&p, blue);
            };
            dot(Path::circle(pt(h.knob), 4.5));
            for q in h.corners {
                dot(Path::rounded_rectangle(pt(q) - iced::Vector::new(4.0, 4.0), Size::new(8.0, 8.0), border::radius(2)));
            }
        }

        // Frame times and zoom.
        let mut badge = |x: f32, s: String, right: bool| {
            let w = kit::width(&s, kit::MEDIUM, 11.0) + 20.0;
            let at = Point::new(if right { x - w } else { x }, bounds.height - 36.0);
            f.fill(&Path::rounded_rectangle(at, Size::new(w, 24.0), border::radius(6)), a(t.panel, 0.92));
            put(&mut f, Point::new(at.x + w / 2.0, at.y + 12.0), iced::alignment::Horizontal::Center, s, kit::MEDIUM, 11.0, c(t.soft));
        };
        if !app.gaps.is_empty() && app.script.is_none() && app.shot.is_none() {
            let g = Series(app.gaps.iter().map(|g| g.1 as f32).collect());
            badge(12.0, format!("{:.0} fps, slowest frame {:.1} ms in the last 3 s", 1000.0 / g.mean(), g.pct(1.0)), false);
        }
        badge(bounds.width - 12.0, format!("{:.0}%", self.view(bounds).zoom * 100.0), true);
        vec![f.into_geometry()]
    }

    fn mouse_interaction(&self, s: &State, bounds: Rectangle, cursor: mouse::Cursor) -> Interaction {
        if s.pan.is_some() {
            return Interaction::Grabbing;
        }
        let Some(p) = cursor.position_in(bounds).map(ku) else { return Interaction::default() };
        if self.0.tool == 1 {
            return Interaction::Grab;
        }
        let near = || self.handles(self.0.selected, self.camera(bounds))?.grip(p, 1.0);
        match s.grab.map(|g| g.1).or_else(near) {
            Some(Grip::Corner(i)) if i % 2 == 0 => Interaction::ResizingDiagonallyDown,
            Some(Grip::Corner(_)) => Interaction::ResizingDiagonallyUp,
            Some(Grip::Rotate) => Interaction::Alias,
            Some(Grip::Body) => Interaction::Move,
            None => Interaction::default(),
        }
    }
}
