//! PROTOTYPE, throwaway. The same editor slice as `app-egui`, in Iced, to compare the two.
//!   cargo run --release -p app-iced              the editor
//!   cargo run --release -p app-iced -- measure   frame times of the same fixed run as egui
//!   cargo run --release -p app-iced -- align     checks that Iced's outlines sit on the picture
//!   cargo run --release -p app-iced -- shot <file.png> <seconds> <light: 0 or 1>
mod kit;
mod lane;
mod picture;
mod stage;

use iced::keyboard::{self, key::Named};
use iced::widget::{Widget, button, canvas, column, container, mouse_area, row, scrollable, shader, space, stack};
use iced::{Center, Color, Fill, Task, padding, window};
use kit::{El, a, c, label};
use picture::Picture;
use scene::kurbo::{Point, Size};
use scene::model::{Element, LENGTH};
use scene::script::Script;
use scene::theme::{DARK, LIGHT, Rgb, Theme, icon};
use scene::view::{self, Grip, Handles, View};
use scene::{Kind, Model, World};
use std::sync::Arc;
use std::time::Instant;

fn main() -> iced::Result {
    use scene::theme as t;
    let mode = std::env::args().nth(1).unwrap_or_default();
    let full = !mode.is_empty() && mode != "shot" && std::env::var("WINDOWED").is_err();
    iced::application(App::new, App::update, App::view)
        .title("Pygmalion prototype, Iced")
        .theme(|app: &App| if app.theme.dark { iced::Theme::Dark } else { iced::Theme::Light })
        .style(|app, _| iced::theme::Style { background_color: c(app.theme.desk), text_color: c(app.theme.ink) })
        .subscription(|_| iced::event::listen_with(keys))
        .fonts([t::INTER, t::INTER_MEDIUM, t::INTER_SEMIBOLD, t::LUCIDE])
        .font(kit::REGULAR)
        .antialiasing(true)
        .window(window::Settings {
            size: iced::Size::new(1600.0, 1000.0),
            min_size: Some(iced::Size::new(1080.0, 680.0)),
            fullscreen: full,
            #[cfg(target_os = "macos")]
            platform_specific: window::settings::PlatformSpecific { title_hidden: true, titlebar_transparent: true, fullsize_content_view: true },
            ..Default::default()
        })
        .run()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Field {
    X,
    Y,
    Rotation,
    Scale,
}
#[derive(Clone, Copy, Debug)]
pub enum Slider {
    Opacity,
    Corners,
    Radius,
    Strength,
    Flow,
}

#[derive(Clone, Debug)]
pub enum Message {
    Nothing,
    Frame(Size),
    Play,
    Loop,
    Snap,
    Panels,
    Light,
    Tool(usize),
    Step(f64),
    Scrub(f64),
    View(Option<View>),
    Select(Option<usize>),
    Fold(usize),
    Drag { element: usize, grip: Grip, handles: Handles, from: Point, to: Point, zoom: f64 },
    Type(Field, String),
    Typed,
    Nudge(Field, f64),
    Slide(Slider, f32),
    Glow(bool),
    Hue(Rgb),
    Lane(f32, f64),
    LaneZoom(f32),
    Move { action: usize, start: f64, end: f64, guide: Option<f64> },
    Released,
    MoveWindow,
    Shot(window::Screenshot),
}

pub struct App {
    theme: Theme,
    model: Arc<Model>,
    /// The Scene at `t`. Worked out once per change, and used by the picture, the handles and the panels.
    world: Arc<World>,
    t: f64,
    playing: bool,
    looping: bool,
    snap: bool,
    clock: Option<Instant>,
    view: Option<View>,
    selected: Option<usize>,
    tool: usize,
    panels: bool,
    squeeze: f64,
    closed: Vec<usize>,
    /// What is being typed, until it is entered.
    typing: Option<(Field, String)>,
    /// Zoom, relative to showing everything, and the moment at the left edge.
    lane: (f32, f64),
    guide: Option<f64>,
    gaps: Vec<(f64, f64)>,
    started: Instant,
    script: Option<Script>,
    align: Option<(u32, Vec<(usize, usize)>)>,
    shot: Option<u32>,
}

fn keys(event: iced::Event, status: iced::event::Status, _: window::Id) -> Option<Message> {
    use keyboard::{Event::KeyPressed, Key};
    let iced::Event::Keyboard(KeyPressed { key, .. }) = event else { return None };
    if status == iced::event::Status::Captured {
        return None;
    }
    Some(match key.as_ref() {
        Key::Named(Named::Space) | Key::Character(" ") => Message::Play,
        Key::Named(Named::Escape) => Message::Select(None),
        Key::Named(Named::ArrowLeft) => Message::Step(-1.0),
        Key::Named(Named::ArrowRight) => Message::Step(1.0),
        Key::Character("h") => Message::Panels,
        Key::Character("f") => Message::View(None),
        Key::Character("t") => Message::Light,
        _ => return None,
    })
}

/// The icon and colour of an Element in lists.
fn badge(e: &Element, t: &Theme) -> (char, Rgb) {
    match e.kind {
        Kind::Container => (icon::GROUP, e.style.hue),
        Kind::Node => (icon::SHAPE, e.style.hue),
        Kind::Image(_) => (icon::IMAGE, t.faint),
        Kind::Text => (icon::TEXT, t.faint),
    }
}
fn clock(t: f64) -> String {
    let f = (t * 60.0).round() as u32;
    format!("{}:{:02}.{:02}", f / 3600, f / 60 % 60, f % 60 * 100 / 60)
}

impl App {
    fn new() -> Self {
        let arg = |n| std::env::args().nth(n);
        let mode = arg(1).unwrap_or_default();
        let model = Model::new();
        let shot = mode == "shot";
        let t = if shot { arg(3).and_then(|v| v.parse().ok()).expect("seconds") } else { 0.0 };
        Self {
            theme: if shot && arg(4).as_deref() == Some("1") { LIGHT } else { DARK },
            world: Arc::new(model.at(t)),
            selected: Some(model.find("worker")),
            model: Arc::new(model),
            t,
            playing: !shot,
            looping: true,
            snap: true,
            clock: None,
            view: None,
            tool: 0,
            panels: true,
            squeeze: 0.0,
            closed: vec![],
            typing: None,
            lane: (1.0, 0.0),
            guide: None,
            gaps: vec![],
            started: Instant::now(),
            script: (mode == "measure").then(|| Script::new("Iced, unreleased main at 1778a67")),
            align: (mode == "align").then_some((0, vec![])),
            shot: shot.then_some(0),
        }
    }

    /// Whether every frame has something new to show.
    fn live(&self) -> bool {
        self.playing || self.shot.is_some()
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let mut task = Task::none();
        match message {
            Message::Nothing => return task,
            Message::Frame(size) => task = self.frame(size),
            Message::Play => {
                self.playing = !self.playing;
                self.clock = None;
            }
            Message::Loop => self.looping = !self.looping,
            Message::Snap => self.snap = !self.snap,
            Message::Panels => {
                self.panels = !self.panels;
                self.view = None;
            }
            Message::Light => self.theme = if self.theme.dark { LIGHT } else { DARK },
            Message::Tool(i) => self.tool = i,
            Message::Step(d) => self.scrub(self.t + d / 60.0),
            Message::Scrub(t) => self.scrub(t),
            Message::View(v) => self.view = v,
            Message::Select(i) => {
                self.selected = i;
                self.typing = None;
            }
            Message::Fold(i) => match self.closed.iter().position(|k| *k == i) {
                Some(k) => drop(self.closed.remove(k)),
                None => self.closed.push(i),
            },
            Message::Drag { element, grip, handles, from, to, zoom } => {
                view::drag(Arc::make_mut(&mut self.model), element, grip, &handles, from, to, zoom);
            }
            Message::Type(field, s) => {
                if let Ok(v) = s.trim().trim_end_matches(['%', '°']).parse() {
                    self.set(field, v);
                }
                self.typing = Some((field, s));
            }
            Message::Typed => self.typing = None,
            Message::Nudge(field, by) => {
                self.typing = None;
                if let Some(v) = self.get(field) {
                    self.set(field, v + by);
                }
            }
            Message::Slide(which, v) => {
                if let Some(s) = self.style() {
                    match which {
                        Slider::Opacity => s.opacity = v,
                        Slider::Corners => s.corner = v,
                        Slider::Radius => s.glow.radius = v,
                        Slider::Strength => s.glow.strength = v,
                        Slider::Flow => s.glow.speed = v,
                    }
                }
            }
            Message::Glow(on) => {
                if let Some(s) = self.style() {
                    s.glow.on = on;
                }
            }
            Message::Hue(hue) => {
                if let Some(s) = self.style() {
                    s.hue = hue;
                }
            }
            Message::Lane(zoom, from) => self.lane = (zoom, from),
            Message::LaneZoom(k) => {
                let (zoom, from) = self.lane;
                let new = (zoom * k).clamp(1.0, 12.0);
                // Around the middle of what shows.
                self.lane = (new, (from + LENGTH / 2.0 * (1.0 / zoom - 1.0 / new) as f64).max(0.0));
            }
            Message::Move { action, start, end, guide } => {
                let k = &mut Arc::make_mut(&mut self.model).actions[action];
                (k.start, k.end) = (start, end);
                self.guide = guide;
            }
            Message::Released => self.guide = None,
            Message::MoveWindow => return window::latest().and_then(window::drag),
            Message::Shot(shot) => return self.shoot(shot),
        }
        self.world = Arc::new(self.model.at(self.t));
        task
    }

    fn scrub(&mut self, t: f64) {
        self.playing = false;
        self.t = t.clamp(0.0, LENGTH);
    }
    fn style(&mut self) -> Option<&mut scene::Style> {
        let i = self.selected?;
        Some(&mut Arc::make_mut(&mut self.model).elements[i].style)
    }
    fn get(&self, field: Field) -> Option<f64> {
        let i = self.selected?;
        let (r, s) = (self.world.elements[i].rect, &self.model.elements[i].style);
        Some(match field {
            Field::X => r.x0,
            Field::Y => r.y0,
            Field::Rotation => s.rotation.to_degrees(),
            Field::Scale => s.scale * 100.0,
        })
    }
    fn set(&mut self, field: Field, v: f64) {
        let Some(old) = self.get(field) else { return };
        let Some(s) = self.style() else { return };
        match field {
            Field::X => s.offset.x += v.clamp(-9999.0, 9999.0) - old,
            Field::Y => s.offset.y += v.clamp(-9999.0, 9999.0) - old,
            Field::Rotation => s.rotation = v.to_radians(),
            Field::Scale => s.scale = v.clamp(10.0, 2000.0) / 100.0,
        }
    }

    /// Moves time on, at the start of a frame.
    fn frame(&mut self, size: Size) -> Task<Message> {
        let now = Instant::now();
        let shoot = || window::latest().and_then(window::screenshot).map(Message::Shot);
        if let Some(n) = &mut self.shot {
            *n += 1;
            return if *n == 30 { shoot() } else { Task::none() };
        }
        if let Some(last) = self.clock.replace(now) {
            let gap = (now - last).as_secs_f64();
            self.t += gap;
            if self.t > LENGTH {
                self.t = if self.looping { self.t % LENGTH } else { LENGTH };
                self.playing = self.looping;
            }
            let at = self.started.elapsed().as_secs_f64();
            self.gaps.push((at, gap * 1e3));
            self.gaps.retain(|g| g.0 > at - 3.0);
        }
        if let Some(s) = &mut self.script {
            let (cost, pixels, density) = picture::last();
            s.costs(None, cost, pixels);
            let Some(cue) = s.frame(size) else {
                println!("{}", s.report);
                std::process::exit(0);
            };
            (self.t, self.view, self.panels, self.squeeze) = (cue.t, cue.view, cue.panels, cue.squeeze / density);
        }
        if let Some((n, _)) = &mut self.align {
            // Fast zoom, pan and playback at once, on Elements that also move by themselves.
            *n += 1;
            let t = *n as f64 / 60.0;
            self.selected = Some(self.model.find(["worker", "lb", "globe", "dashboard"][(*n / 40) as usize % 4]));
            self.t = (4.6 + t) % LENGTH;
            self.view = Some(View::shake(size, t * 2.0));
            self.panels = false;
            if *n > 60 && n.is_multiple_of(13) {
                return shoot();
            }
        }
        Task::none()
    }

    fn shoot(&mut self, shot: window::Screenshot) -> Task<Message> {
        let Some((_, results)) = &mut self.align else {
            let path = std::env::args().nth(2).expect("a file name");
            scene::compositor::save_png(&path, &shot.rgba, shot.size.width, shot.size.height);
            std::process::exit(0);
        };
        results.push(view::leftover(&shot.rgba, shot.size.width as usize));
        if results.len() >= 40 {
            println!("alignment, {} captured frames during fast zoom, pan and playback, {:?}", results.len(), shot.size);
            println!("  frames with any picture showing past the toolkit's shape: {}", results.iter().filter(|v| v.0 > 0).count());
            println!("  widest strip: {} px", results.iter().map(|v| v.1).max().unwrap_or(0));
            std::process::exit(0);
        }
        Task::none()
    }

    fn view(&self) -> El<'_> {
        let t = &self.theme;
        let picture = shader(picture::Source(move |bounds| {
            let size = stage::size(bounds);
            Picture {
                model: self.model.clone(),
                world: self.world.clone(),
                camera: self.view.unwrap_or(View::fit(size)).affine(size),
                mark: self.selected.filter(|_| self.align.as_ref().is_some_and(|a| a.0 > 20)),
            }
        }));
        let stage = stack![picture.width(Fill).height(Fill), canvas(stage::Stage(self)).width(Fill).height(Fill)];
        if !self.panels {
            return stage.boxed();
        }
        let middle = row![
            self.elements(),
            container(stage).padding(padding::right(self.squeeze as f32)).width(Fill).height(Fill),
            self.properties(),
        ];
        column![self.top_bar(), kit::hline(t), middle.height(Fill), kit::hline(t), self.timeline()].boxed()
    }

    fn top_bar(&self) -> El<'_> {
        let t = &self.theme;
        let tools = [
            (icon::SELECT, "Select"),
            (icon::HAND, "Move the view"),
            (icon::DIAGRAM, "Diagram"),
            (icon::SHAPE, "Shape"),
            (icon::EDGE, "Edge"),
            (icon::TEXT, "Text"),
            (icon::IMAGE, "Image"),
            (icon::EFFECT, "Effect"),
        ];
        let tool = |i: usize| kit::icon_button(t, tools[i].0, self.tool == i, tools[i].1, 32.0, Message::Tool(i));
        let title = row![label("Order flow", kit::SEMI, 13.0, c(t.ink)), label("Edited", kit::REGULAR, 12.0, c(t.faint))].spacing(8).align_y(Center);
        let split = container(kit::vline(t)).height(18).padding(padding::horizontal(4));
        let middle = row![row((0..2).map(tool)).spacing(4), split, row((2..8).map(tool)).spacing(4)].align_y(Center);
        let (g, tip) = if t.dark { (icon::SUN, "Light interface") } else { (icon::MOON, "Dark interface") };
        let end = row![
            kit::icon_button(t, icon::UNDO, false, "Undo", 32.0, Message::Nothing),
            kit::icon_button(t, icon::REDO, false, "Redo", 32.0, Message::Nothing),
            space::horizontal().width(8),
            kit::icon_button(t, g, false, tip, 32.0, Message::Light),
            space::horizontal().width(6),
            kit::primary(t, icon::EXPORT, "Export"),
        ]
        .spacing(2)
        .align_y(Center);
        // Room on the left for the window's own buttons.
        let bar = row![container(title).padding(padding::left(92)).width(Fill), middle, container(end).align_right(Fill).padding(padding::right(12))];
        mouse_area(container(bar.height(48).align_y(Center)).style(kit::fill(c(t.panel)))).on_press(Message::MoveWindow).boxed()
    }

    fn elements(&self) -> El<'_> {
        let t = self.theme;
        let kids = self.model.children();
        let mut order = kids[&None].clone();
        order.sort_by_key(|i| (self.model.elements[*i].kind == Kind::Node, *i));
        let mut rows = vec![];
        for i in order {
            rows.push(self.element(i, 0));
            if !self.closed.contains(&i) {
                rows.extend(kids.get(&Some(i)).into_iter().flatten().map(|k| self.element(*k, 1)));
            }
        }
        let bar = scrollable::Scrollbar::new().width(6).scroller_width(6).margin(2);
        let list = scrollable(column(rows).padding(padding::horizontal(8))).height(Fill).direction(scrollable::Direction::Vertical(bar)).style(move |theme, s| {
            let shown = !matches!(s, scrollable::Status::Active { .. });
            let mut style = scrollable::default(theme, s);
            style.vertical_rail.background = None;
            style.vertical_rail.scroller.background = if shown { a(t.faint, 0.5) } else { Color::TRANSPARENT }.into();
            style
        });
        let head = container(label("Elements", kit::SEMI, 12.5, c(t.ink))).height(40).padding(padding::left(16).top(14));
        row![container(column![head, list]).width(223).style(kit::fill(c(t.panel))), kit::vline(&t)].boxed()
    }

    fn element(&self, i: usize, depth: u32) -> El<'_> {
        let t = self.theme;
        let e = &self.model.elements[i];
        let present = self.world.elements[i].present;
        let on = self.selected == Some(i);
        let (g, tint) = badge(e, &t);
        let dim = if present { 1.0 } else { 0.4 };
        let arrow: El = if e.kind == Kind::Container {
            let g = if self.closed.contains(&i) { icon::RIGHT } else { icon::DOWN };
            button(container(kit::icon(g, 12.0, c(t.faint))).center(Fill)).width(18).height(24).padding(0).style(|_, _| kit::flat(None, 0.0)).on_press(Message::Fold(i)).boxed()
        } else {
            space::horizontal().width(18).boxed()
        };
        let content = row![
            arrow,
            container(kit::icon(g, 13.0, a(tint, dim))).center_x(18),
            space::horizontal().width(7),
            label(&e.label, kit::REGULAR, 12.5, if on { c(t.ink) } else { a(t.soft, dim) }),
            kit::gap(),
            (!present).then(|| label("not yet here", kit::REGULAR, 11.0, c(t.faint))),
        ]
        .align_y(Center);
        let pill = button(content.height(Fill))
            .width(Fill)
            .height(26)
            .padding(padding::left(5.0 + depth as f32 * 16.0).right(8))
            .on_press(Message::Select(Some(i)))
            .style(move |_, s| {
                let hot = s == button::Status::Hovered;
                kit::flat(if on { Some(c(t.accent_soft)) } else { hot.then(|| a(t.hover, 0.6)) }, 6.0)
            });
        container(pill).padding(padding::vertical(1)).boxed()
    }

    fn properties(&self) -> El<'_> {
        let t = self.theme;
        let body: El = match self.selected {
            None => column![label("Scene", kit::SEMI, 12.5, c(t.ink)), label("Select an Element to change it.", kit::REGULAR, 12.5, c(t.faint))]
                .spacing(14)
                .padding(16)
                .boxed(),
            Some(i) => self.element_properties(i),
        };
        row![kit::vline(&t), container(body).width(263).height(Fill).style(kit::fill(c(t.panel)))].boxed()
    }

    fn element_properties(&self, i: usize) -> El<'_> {
        let t = self.theme;
        let e = &self.model.elements[i];
        let s = &e.style;
        let kind = match e.kind {
            Kind::Node => "Node",
            Kind::Container => "Container",
            Kind::Image(_) => "Image",
            Kind::Text => "Text",
        };
        let name = |s: &'static str, dim: f32| container(label(s, kit::REGULAR, 12.0, a(t.soft, dim))).width(74);
        let number = |field: Field, tag: &'static str, unit: &str| {
            let value = match &self.typing {
                Some((f, s)) if *f == field => s.clone(),
                _ => format!("{:.0}{unit}", self.get(field).unwrap_or(0.0)),
            };
            kit::number(&t, tag, value, move |s| Message::Type(field, s), Message::Typed, move |d| Message::Nudge(field, d))
        };
        let slide = |text: &'static str, value: f32, max: f32, shown: String, which: Slider, dim: f32| {
            row![
                name(text, dim),
                kit::slide(&t, value, max, move |v| Message::Slide(which, v)),
                container(label(shown, kit::REGULAR, 12.0, a(t.soft, dim))).align_right(42),
            ]
            .height(28)
            .align_y(Center)
        };
        let percent = |v: f32| format!("{:.0}%", v * 100.0);
        let title = |s: &'static str| label(s, kit::SEMI, 12.0, c(t.ink));

        let head = row![label(&e.label, kit::SEMI, 13.5, c(t.ink)), kit::gap(), label(kind, kit::REGULAR, 12.0, c(t.faint))].align_y(Center);
        let place = column![
            title("Place"),
            row![number(Field::X, "X", ""), number(Field::Y, "Y", "")].spacing(8),
            row![number(Field::Rotation, "R", "°"), number(Field::Scale, "S", "%")].spacing(8),
        ]
        .spacing(6);
        let colors = [[92, 168, 255], [146, 140, 255], [64, 200, 164], [244, 166, 62], [230, 122, 178], [150, 160, 184]];
        let swatch = |hue: Rgb| {
            let on = s.hue == hue;
            let dot = container(space::horizontal()).width(Fill).height(Fill).style(move |_| container::Style::from(c(hue)).border(iced::border::rounded(if on { 3.5 } else { 6.0 })));
            button(dot).width(22).height(22).padding(if on { 3.5 } else { 1.0 }).on_press(Message::Hue(hue)).style(move |_, _| button::Style {
                border: iced::border::rounded(6.5).color(c(t.accent)).width(if on { 1.75 } else { 0.0 }),
                ..kit::flat(None, 6.5)
            }).boxed()
        };
        let style = column![
            title("Style"),
            space::vertical().height(3),
            matches!(e.kind, Kind::Node | Kind::Container).then(|| row![name("Colour", 1.0), space::horizontal().width(6), row(colors.map(swatch)).spacing(3)].height(32).align_y(Center)),
            slide("Opacity", s.opacity, 1.0, percent(s.opacity), Slider::Opacity, 1.0),
            slide("Corners", s.corner, 40.0, format!("{:.0}", s.corner), Slider::Corners, 1.0),
        ];
        let dim = if s.glow.on { 1.0 } else { 0.45 };
        let glow = column![
            row![title("Glow"), kit::gap(), kit::switch(&t, s.glow.on, Message::Glow)].height(24).align_y(Center),
            slide("Radius", s.glow.radius, 60.0, format!("{:.0}", s.glow.radius), Slider::Radius, dim),
            slide("Strength", s.glow.strength, 2.0, percent(s.glow.strength), Slider::Strength, dim),
            slide("Flow", s.glow.speed, 2.0, percent(s.glow.speed), Slider::Flow, dim),
        ];
        let pad = padding::all(16).top(14);
        column![
            container(head).padding(padding::horizontal(16)).center_y(44),
            kit::hline(&t),
            container(place).padding(pad),
            kit::hline(&t),
            container(style).padding(pad.bottom(8)),
            kit::hline(&t),
            container(glow).padding(pad),
        ]
        .boxed()
    }

    fn timeline(&self) -> El<'_> {
        let t = &self.theme;
        let small = |g, on, name, m| kit::icon_button(t, g, on, name, 30.0, m);
        let (g, name) = if self.playing { (icon::PAUSE, "Pause") } else { (icon::PLAY, "Play") };
        let bar = row![
            small(icon::START, false, "To the start", Message::Scrub(0.0)),
            small(g, false, name, Message::Play),
            small(icon::LOOP, self.looping, "Loop", Message::Loop),
            space::horizontal().width(10),
            kit::digits(&clock(self.t), 13.0, c(t.ink)),
            space::horizontal().width(4),
            kit::digits(&clock(LENGTH), 13.0, c(t.faint)),
            kit::gap(),
            small(icon::SNAP, self.snap, "Snap", Message::Snap),
            small(icon::MINUS, false, "Zoom out", Message::LaneZoom(1.0 / 1.4)),
            small(icon::PLUS, false, "Zoom in", Message::LaneZoom(1.4)),
        ]
        .spacing(2)
        .align_y(Center);
        let lane = canvas(lane::Lane(self)).width(Fill).height(Fill);
        container(column![container(bar).padding(padding::horizontal(10)).center_y(45), kit::hline(t), lane]).height(335).style(kit::fill(c(t.panel))).boxed()
    }
}
