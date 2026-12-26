//! PROTOTYPE, throwaway. Can egui show the animated Scene smoothly, and look like a product?
//!   cargo run --release -p app-egui              the editor
//!   cargo run --release -p app-egui -- measure   frame times of a fixed run, printed at the end
//!   cargo run --release -p app-egui -- shot <file.png> <seconds> <light: 0 or 1> [drags]
//!                                                one picture of the window, after drags like "x,y>x,y;..."
//!   cargo run --release -p app-egui -- align     checks that toolkit outlines sit on the picture
mod kit;
mod timeline;

use eframe::egui::{self, Align2, Color32, CursorIcon, Key, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};
use kit::{W, a, c, font};
use scene::kurbo::{Point, Size, Vec2};
use scene::model::LENGTH;
use scene::script::Script;
use scene::stats::Series;
use scene::theme::{DARK, LIGHT, Theme, icon};
use scene::view::{self, Grip, Handles, View};
use scene::{Compositor, Kind, Model, World};
use std::sync::{Arc, Mutex};
use std::time::Instant;

fn main() -> eframe::Result {
    let mode = std::env::args().nth(1).unwrap_or_default();
    // Switches for finding out what sets the pace of the window.
    let set = |k: &str| std::env::var(k).ok();
    let mut wgpu_options = eframe::egui_wgpu::WgpuConfiguration::default();
    if let Some(n) = set("LATENCY") {
        wgpu_options.surface.desired_maximum_frame_latency = n.parse().ok();
    }
    if set("NOVSYNC").is_some() {
        wgpu_options.surface.present_mode = wgpu::PresentMode::AutoNoVsync;
    }
    let options = eframe::NativeOptions {
        wgpu_options,
        viewport: egui::ViewportBuilder::default()
            .with_title("Pygmalion prototype, egui")
            .with_inner_size([1600.0, 1000.0])
            .with_min_inner_size([1080.0, 680.0])
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
            .with_fullscreen(!mode.is_empty() && mode != "shot" && set("WINDOWED").is_none()),
        ..Default::default()
    };
    eframe::run_native("pygmalion-egui", options, Box::new(move |cc| Ok(Box::new(App::new(cc, &mode)))))
}

struct Grab {
    grip: Grip,
    last: Point,
}

pub struct App {
    pub theme: Theme,
    pub model: Model,
    compositor: Compositor,
    texture: egui::TextureId,
    pub t: f64,
    pub playing: bool,
    pub looping: bool,
    pub snap: bool,
    clock: Instant,
    view: Option<View>,
    pub selected: Option<usize>,
    grab: Option<Grab>,
    tool: usize,
    panels: bool,
    closed: Vec<usize>,
    pub lane: timeline::Lane,
    gaps: Vec<(f64, f64)>,
    last_frame: Instant,
    started: Instant,
    script: Option<Script>,
    align: Option<Align>,
    shot: Option<(String, u32)>,
}

struct Align {
    frame: u32,
    results: Arc<Mutex<Vec<(usize, usize)>>>,
}

impl App {
    fn new(cc: &eframe::CreationContext, mode: &str) -> Self {
        cc.egui_ctx.set_fonts(kit::fonts());
        let theme = DARK;
        kit::style(&cc.egui_ctx, &theme);
        let gpu = cc.wgpu_render_state.as_ref().expect("the wgpu renderer");
        println!("{:?}, surface {:?}", gpu.adapter.get_info().name, gpu.target_format);
        let compositor = Compositor::new(&gpu.device, &gpu.queue);
        // The one place where the picture reaches the toolkit: a texture on the same device. No copy.
        let texture = gpu.renderer.write().register_native_texture(&gpu.device, compositor.view(), wgpu::FilterMode::Nearest);
        let model = Model::new();
        Self {
            selected: Some(model.find("worker")),
            theme,
            model,
            compositor,
            texture,
            t: 0.0,
            playing: mode != "shot",
            looping: true,
            snap: true,
            clock: Instant::now(),
            view: None,
            grab: None,
            tool: 0,
            panels: true,
            closed: vec![],
            lane: timeline::Lane::default(),
            gaps: vec![],
            last_frame: Instant::now(),
            started: Instant::now(),
            script: (mode == "measure").then(|| Script::new("egui 0.38.1")),
            align: (mode == "align").then(|| Align { frame: 0, results: Default::default() }),
            shot: (mode == "shot").then(|| (std::env::args().nth(2).expect("a file name"), 0)),
        }
    }

    pub fn seek(&mut self, t: f64) {
        self.t = t.clamp(0.0, LENGTH);
        self.clock = Instant::now();
    }
}

impl eframe::App for App {
    /// Feeds pointer drags to a `shot`, to check the interactions without a hand on the mouse.
    fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
        let Some((_, n)) = self.shot else { return };
        let Some(list) = std::env::args().nth(5) else { return };
        let drags: Vec<Vec<f32>> = list.split(';').map(|d| d.split([',', '>']).map(|v| v.parse().expect("a number")).collect()).collect();
        let (k, step) = ((n as usize).saturating_sub(10) / 14, (n as usize).saturating_sub(10) % 14);
        let (Some(d), true) = (drags.get(k), n >= 10) else { return };
        let f = ((step as f32 - 2.0) / 8.0).clamp(0.0, 1.0);
        let pos = pos2(d[0] + (d[2] - d[0]) * f, d[1] + (d[3] - d[1]) * f);
        raw.events.push(egui::Event::PointerMoved(pos));
        if step == 1 || step == 12 {
            raw.events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: step == 1, modifiers: Default::default() });
        }
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let now = Instant::now();
        let gap = (now - self.last_frame).as_secs_f64() * 1e3;
        self.last_frame = now;
        if self.playing || self.grab.is_some() {
            let at = self.started.elapsed().as_secs_f64();
            self.gaps.push((at, gap));
            self.gaps.retain(|g| g.0 > at - 3.0);
        }
        if self.playing {
            self.t += (now - self.clock).as_secs_f64();
            if self.t > LENGTH {
                self.t = if self.looping { self.t % LENGTH } else { LENGTH };
                self.playing = self.looping;
            }
            ui.ctx().request_repaint();
        }
        self.clock = now;
        self.keys(ui);

        let full = ui.max_rect();
        let ppp = ui.ctx().pixels_per_point();
        let mut squeeze = 0.0;
        if let Some(mut s) = self.script.take() {
            // The canvas size of this case is only known once the panels are; last frame's will do.
            let size = self.compositor.texture().size();
            if let Some(cue) = s.frame(Size::new(size.width as f64, size.height as f64)) {
                self.t = cue.t;
                self.view = cue.view;
                self.panels = cue.panels;
                self.playing = true;
                squeeze = cue.squeeze as f32;
                self.script = Some(s);
            } else {
                println!("{}", s.report);
                std::process::exit(0);
            }
        }
        let p = ui.painter().clone();
        p.rect_filled(full, 0.0, c(self.theme.desk));
        if !self.panels {
            let world = self.model.at(self.t);
            self.canvas(ui, frame, full, &world, ppp);
        } else {
            let (top, left, right, bottom) = (48.0, 224.0, 264.0, 336.0);
            let body = Rect::from_min_max(pos2(full.left(), full.top() + top), pos2(full.right(), full.bottom() - bottom));
            let bar = Rect::from_min_max(full.min, pos2(full.right(), body.top()));
            let list = Rect::from_min_max(body.min, pos2(body.left() + left, body.bottom()));
            let props = Rect::from_min_max(pos2(body.right() - right, body.top()), body.max);
            let lane = Rect::from_min_max(pos2(full.left(), body.bottom()), full.max);
            for r in [bar, list, props, lane] {
                p.rect_filled(r, 0.0, c(self.theme.panel));
            }
            // Input first, picture after, so that a drag shows in the same frame.
            self.top_bar(ui, bar);
            self.timeline(ui, lane);
            let world = self.model.at(self.t);
            self.element_list(ui, list, &world);
            self.properties(ui, props, &world);
            let mut mid = Rect::from_min_max(pos2(list.right(), body.top()), pos2(props.left() - squeeze / ppp, body.bottom()));
            mid.max.x = mid.max.x.max(mid.min.x + 100.0);
            let world = self.model.at(self.t);
            self.canvas(ui, frame, mid, &world, ppp);
            let line = Stroke::new(1.0, c(self.theme.line));
            p.hline(full.x_range(), body.top() - 0.5, line);
            p.hline(full.x_range(), body.bottom() + 0.5, line);
            p.vline(list.right() - 0.5, body.y_range(), line);
            p.vline(props.left() + 0.5, body.y_range(), line);
        }
        if let Some(s) = &mut self.script {
            let size = self.compositor.texture().size();
            let app = frame.info().cpu_usage.unwrap_or(0.0) as f64 * 1e3;
            s.costs(Some(app), self.compositor.cost.total, (size.width, size.height));
        }
        self.screenshots(ui);
    }
}

impl App {
    fn keys(&mut self, ui: &Ui) {
        if ui.ctx().egui_wants_keyboard_input() {
            return;
        }
        let hit = |k| ui.input(|i| i.key_pressed(k));
        if hit(Key::Space) {
            self.playing = !self.playing;
        }
        if hit(Key::H) {
            self.panels = !self.panels;
            self.view = None;
        }
        if hit(Key::F) {
            self.view = None;
        }
        if hit(Key::T) {
            self.theme = if self.theme.dark { LIGHT } else { DARK };
            kit::style(ui.ctx(), &self.theme);
        }
        if hit(Key::Escape) {
            self.selected = None;
        }
        for (k, d) in [(Key::ArrowLeft, -1.0), (Key::ArrowRight, 1.0)] {
            if hit(k) {
                self.playing = false;
                self.seek(self.t + d / 60.0);
            }
        }
    }

    fn canvas(&mut self, ui: &mut Ui, frame: &mut eframe::Frame, rect: Rect, world: &World, ppp: f32) {
        // Whole pixels, or the picture would be resampled and lose its sharpness.
        let rect = Rect::from_min_max(((rect.min.to_vec2() * ppp).round() / ppp).to_pos2(), ((rect.max.to_vec2() * ppp).round() / ppp).to_pos2());
        let px = |p: Pos2| Point::new(((p.x - rect.left()) * ppp) as f64, ((p.y - rect.top()) * ppp) as f64);
        let pt = |p: Point| pos2(rect.left() + p.x as f32 / ppp, rect.top() + p.y as f32 / ppp);
        let size = Size::new((rect.width() * ppp).round() as f64, (rect.height() * ppp).round() as f64);
        let density = ppp as f64;
        let mut view = self.view.unwrap_or(View::fit(size));
        let r = ui.interact(rect, kit::id("canvas"), Sense::click_and_drag());

        // View.
        if r.contains_pointer() && self.script.is_none() {
            let (scroll, zoom, at) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta(), i.pointer.latest_pos()));
            if zoom != 1.0
                && let Some(at) = at
            {
                view.zoom_at(px(at), size, zoom as f64);
                self.view = Some(view);
            } else if scroll != egui::Vec2::ZERO {
                view.pan(Vec2::new(scroll.x as f64, scroll.y as f64) * density);
                self.view = Some(view);
            }
        }
        let hand = self.tool == 1 || r.dragged_by(egui::PointerButton::Middle);
        if hand && r.dragged() {
            let d = r.drag_delta();
            view.pan(Vec2::new(d.x as f64, d.y as f64) * density);
            self.view = Some(view);
        }

        // Selection.
        let camera = view.affine(size);
        let handles = self.selected.and_then(|i| Handles::of(world, i, camera, density));
        let pointer = ui.input(|i| i.pointer.latest_pos()).filter(|p| rect.contains(*p) && r.contains_pointer()).map(px);
        let under = pointer.and_then(|p| self.model.hit(world, camera.inverse() * p));
        let mut changed = false;
        if !hand {
            if r.drag_started()
                && let Some(p) = ui.input(|i| i.pointer.press_origin()).map(px)
            {
                let grip = handles.and_then(|h| h.grip(p, density));
                let hit = self.model.hit(world, camera.inverse() * p);
                self.grab = match grip {
                    Some(grip) if grip != Grip::Body || hit == self.selected => Some(Grab { grip, last: p }),
                    _ => {
                        self.selected = hit;
                        hit.map(|_| Grab { grip: Grip::Body, last: p })
                    }
                };
            }
            if r.clicked() {
                self.selected = under;
            }
            if let (Some(g), Some(i), Some(to)) = (&mut self.grab, self.selected, ui.input(|i| i.pointer.latest_pos()).map(px))
                && let Some(h) = Handles::of(world, i, camera, density)
            {
                view::drag(&mut self.model, i, g.grip, &h, g.last, to, view.zoom);
                g.last = to;
                changed = true;
            }
            if r.drag_stopped() {
                self.grab = None;
            }
        }
        // A drag changed the Scene after it was worked out for this frame, so work it out again.
        let fresh;
        let world = if changed {
            fresh = self.model.at(self.t);
            &fresh
        } else {
            world
        };

        // The picture.
        if let Some(a) = &self.align
            && a.frame > 20
        {
            self.compositor.mark(self.selected);
        }
        if std::env::var("NOCANVAS").is_ok() {
            return;
        }
        let resized = self.compositor.render(&self.model, world, camera, (size.width as u32, size.height as u32));
        let gpu = frame.wgpu_render_state().expect("wgpu");
        if resized {
            gpu.renderer.write().update_egui_texture_from_wgpu_texture(&gpu.device, self.compositor.view(), wgpu::FilterMode::Nearest, self.texture);
        }
        let p = ui.painter().with_clip_rect(rect);
        p.image(self.texture, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);

        // The handles, by egui, on the same moment and the same view.
        let blue = c(self.theme.accent);
        let quad = |h: &Handles| h.corners.iter().map(|q| pt(*q)).collect::<Vec<_>>();
        if self.align.is_some() {
            if let Some(h) = self.selected.and_then(|i| Handles::of(world, i, camera, density)) {
                p.add(egui::Shape::convex_polygon(quad(&h), Color32::GREEN, Stroke::NONE));
            }
            return;
        }
        if self.grab.is_none()
            && let Some(h) = under.filter(|u| Some(*u) != self.selected).and_then(|i| Handles::of(world, i, camera, density))
        {
            p.add(egui::Shape::closed_line(quad(&h), Stroke::new(1.5, blue.gamma_multiply(0.7))));
        }
        if let Some(h) = self.selected.and_then(|i| Handles::of(world, i, camera, density)) {
            p.add(egui::Shape::closed_line(quad(&h), Stroke::new(1.5, blue)));
            p.line_segment([pt(h.top), pt(h.knob)], Stroke::new(1.5, blue));
            p.circle(pt(h.knob), 4.5, Color32::WHITE, Stroke::new(1.5, blue));
            for q in h.corners {
                p.rect(Rect::from_center_size(pt(q), vec2(8.0, 8.0)), 2.0, Color32::WHITE, Stroke::new(1.5, blue), StrokeKind::Middle);
            }
            let cursor = match self.grab.as_ref().map(|g| g.grip).or(pointer.and_then(|q| h.grip(q, density))) {
                Some(Grip::Corner(i)) if i % 2 == 0 => Some(CursorIcon::ResizeNwSe),
                Some(Grip::Corner(_)) => Some(CursorIcon::ResizeNeSw),
                Some(Grip::Rotate) => Some(CursorIcon::Alias),
                Some(Grip::Body) => Some(CursorIcon::Move),
                None => None,
            };
            if let Some(k) = cursor {
                ui.ctx().set_cursor_icon(k);
            }
        }
        if hand && r.hovered() {
            ui.ctx().set_cursor_icon(if r.dragged() { CursorIcon::Grabbing } else { CursorIcon::Grab });
        }

        // Frame times, so that "it felt slow" can be checked against numbers.
        if !self.gaps.is_empty() && self.script.is_none() && self.shot.is_none() {
            let s = Series(self.gaps.iter().map(|g| g.1 as f32).collect());
            let msg = format!("{:.0} fps, slowest frame {:.1} ms in the last 3 s", 1000.0 / s.mean(), s.pct(1.0));
            let g = p.layout_no_wrap(msg, font(W::Medium, 11.0), c(self.theme.soft));
            let b = Rect::from_min_size(rect.left_bottom() + vec2(12.0, -36.0), vec2(g.size().x + 20.0, 24.0));
            p.rect_filled(b, 6.0, a(self.theme.panel, 0.92));
            p.galley(b.min + vec2(10.0, 12.0 - g.size().y / 2.0), g, Color32::WHITE);
        }
        let zoom = format!("{:.0}%", view.zoom / density * 100.0);
        let b = Rect::from_min_size(rect.right_bottom() - vec2(64.0, 36.0), vec2(52.0, 24.0));
        p.rect_filled(b, 6.0, a(self.theme.panel, 0.92));
        p.text(b.center(), Align2::CENTER_CENTER, zoom, font(W::Medium, 11.0), c(self.theme.soft));
    }

    fn top_bar(&mut self, ui: &mut Ui, bar: Rect) {
        let t = self.theme;
        let p = ui.painter().clone();
        let y = bar.center().y;
        // An empty part of the bar moves the window, as a title bar would.
        if ui.interact(bar, kit::id("title"), Sense::click_and_drag()).drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        let name = kit::text(&p, pos2(92.0, y), Align2::LEFT_CENTER, "Order flow", font(W::Semi, 13.0), c(t.ink));
        kit::text(&p, pos2(name.right() + 8.0, y), Align2::LEFT_CENTER, "Edited", font(W::Regular, 12.0), c(t.faint));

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
        let w = tools.len() as f32 * 36.0 + 9.0;
        let mut x = bar.center().x - w / 2.0;
        for (i, (g, name)) in tools.into_iter().enumerate() {
            if i == 2 {
                p.vline(x + 4.0, y - 9.0..=y + 9.0, Stroke::new(1.0, c(t.line)));
                x += 9.0;
            }
            if kit::icon_button(ui, &t, Rect::from_center_size(pos2(x + 18.0, y), vec2(32.0, 32.0)), g, self.tool == i, name).clicked() {
                self.tool = i;
            }
            x += 36.0;
        }

        let export = Rect::from_min_size(pos2(bar.right() - 100.0, y - 15.0), vec2(88.0, 30.0));
        kit::primary(ui, &t, export, icon::EXPORT, "Export");
        let theme = Rect::from_center_size(pos2(export.left() - 26.0, y), vec2(32.0, 32.0));
        let (g, tip) = if t.dark { (icon::SUN, "Light interface") } else { (icon::MOON, "Dark interface") };
        if kit::icon_button(ui, &t, theme, g, false, tip).clicked() {
            self.theme = if t.dark { LIGHT } else { DARK };
            kit::style(ui.ctx(), &self.theme);
        }
        kit::icon_button(ui, &t, theme.translate(vec2(-44.0, 0.0)), icon::REDO, false, "Redo");
        kit::icon_button(ui, &t, theme.translate(vec2(-78.0, 0.0)), icon::UNDO, false, "Undo");
    }

    fn element_list(&mut self, ui: &mut Ui, rect: Rect, world: &World) {
        let t = self.theme;
        let p = ui.painter().clone();
        kit::text(&p, rect.min + vec2(16.0, 22.0), Align2::LEFT_CENTER, "Elements", font(W::Semi, 12.5), c(t.ink));
        let area = Rect::from_min_max(rect.min + vec2(0.0, 40.0), rect.max - vec2(1.0, 0.0));
        let kids = self.model.children();
        let mut rows: Vec<(usize, usize)> = vec![];
        let mut order: Vec<usize> = kids[&None].clone();
        order.sort_by_key(|i| (self.model.elements[*i].kind == Kind::Node, *i));
        for i in order {
            rows.push((i, 0));
            if !self.closed.contains(&i) {
                rows.extend(kids.get(&Some(i)).into_iter().flatten().map(|k| (*k, 1)));
            }
        }
        let mut child = ui.new_child(UiBuilder::new().max_rect(area));
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(&mut child, 28.0, rows.len(), |ui, range| {
            for (i, depth) in rows[range].iter().copied() {
                let (row, r) = ui.allocate_exact_size(vec2(area.width(), 28.0), Sense::click());
                let e = &self.model.elements[i];
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &e.label));
                let on = self.selected == Some(i);
                let pill = row.shrink2(vec2(8.0, 1.0));
                if on || r.hovered() {
                    ui.painter().rect_filled(pill, 6.0, if on { c(t.accent_soft) } else { a(t.hover, 0.6) });
                }
                let x = pill.left() + 8.0 + depth as f32 * 16.0;
                let y = row.center().y;
                let dim = if world.elements[i].present { 1.0 } else { 0.4 };
                let mut toggled = false;
                if e.kind == Kind::Container {
                    let hit = Rect::from_center_size(pos2(x + 6.0, y), vec2(18.0, 24.0));
                    toggled = ui.interact(hit, r.id.with("open"), Sense::click()).clicked();
                    let g = if self.closed.contains(&i) { icon::RIGHT } else { icon::DOWN };
                    kit::text(ui.painter(), pos2(x + 6.0, y), Align2::CENTER_CENTER, &g.to_string(), font(W::Icon, 12.0), c(t.faint));
                }
                let g = match e.kind {
                    Kind::Container => icon::GROUP,
                    Kind::Node => icon::SHAPE,
                    Kind::Image(_) => icon::IMAGE,
                    Kind::Text => icon::TEXT,
                };
                let tint = if matches!(e.kind, Kind::Node | Kind::Container) { a(e.style.hue, dim) } else { a(t.faint, dim) };
                kit::text(ui.painter(), pos2(x + 24.0, y), Align2::CENTER_CENTER, &g.to_string(), font(W::Icon, 13.0), tint);
                let ink = if on { c(t.ink) } else { a(t.soft, dim) };
                kit::text(ui.painter(), pos2(x + 40.0, y), Align2::LEFT_CENTER, &e.label, font(W::Regular, 12.5), ink);
                if !world.elements[i].present {
                    kit::text(ui.painter(), pos2(pill.right() - 8.0, y), Align2::RIGHT_CENTER, "not yet here", font(W::Regular, 11.0), c(t.faint));
                }
                if toggled {
                    match self.closed.iter().position(|k| *k == i) {
                        Some(k) => drop(self.closed.remove(k)),
                        None => self.closed.push(i),
                    }
                } else if r.clicked() {
                    self.selected = Some(i);
                }
            }
        });
    }

    fn properties(&mut self, ui: &mut Ui, rect: Rect, world: &World) {
        let t = self.theme;
        let p = ui.painter().clone();
        let Some(i) = self.selected else {
            kit::text(&p, rect.min + vec2(16.0, 22.0), Align2::LEFT_CENTER, "Scene", font(W::Semi, 12.5), c(t.ink));
            kit::text(&p, rect.min + vec2(16.0, 52.0), Align2::LEFT_CENTER, "Select an Element to change it.", font(W::Regular, 12.5), c(t.faint));
            return;
        };
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect).id_salt(("props", i)));
        let ui = &mut child;
        let (x0, x1) = (rect.left() + 16.0, rect.right() - 16.0);
        let half = (x1 - x0 - 8.0) / 2.0;
        let mut y = rect.top();
        let title = |y: f32, s: &str| kit::text(&p, pos2(x0, y), Align2::LEFT_CENTER, s, font(W::Semi, 12.0), c(t.ink));
        let name = |y: f32, s: &str| kit::text(&p, pos2(x0, y), Align2::LEFT_CENTER, s, font(W::Regular, 12.0), c(t.soft));
        let rule = |y: f32| p.hline(rect.left()..=rect.right(), y, Stroke::new(1.0, c(t.line)));
        let left = |y: f32| Rect::from_min_size(pos2(x0, y), vec2(half, 28.0));
        let right = |y: f32| Rect::from_min_size(pos2(x0 + half + 8.0, y), vec2(half, 28.0));

        let e = &mut self.model.elements[i];
        kit::text(&p, pos2(x0, y + 22.0), Align2::LEFT_CENTER, &e.label, font(W::Semi, 13.5), c(t.ink));
        let kind = match e.kind {
            Kind::Node => "Node",
            Kind::Container => "Container",
            Kind::Image(_) => "Image",
            Kind::Text => "Text",
        };
        kit::text(&p, pos2(x1, y + 22.0), Align2::RIGHT_CENTER, kind, font(W::Regular, 12.0), c(t.faint));
        y += 44.0;
        rule(y);

        title(y + 22.0, "Place");
        y += 38.0;
        let d = &world.elements[i];
        let s = &mut e.style;
        use kit::Number;
        let far = -9999.0..=9999.0;
        let (mut px, mut py) = (d.rect.x0, d.rect.y0);
        if kit::number(ui, &t, left(y), &mut px, Number { name: "X position", tag: "X", speed: 1.0, decimals: 0, suffix: "", range: far.clone() }) {
            s.offset.x += px - d.rect.x0;
        }
        if kit::number(ui, &t, right(y), &mut py, Number { name: "Y position", tag: "Y", speed: 1.0, decimals: 0, suffix: "", range: far }) {
            s.offset.y += py - d.rect.y0;
        }
        y += 34.0;
        let mut deg = s.rotation.to_degrees();
        if kit::number(ui, &t, left(y), &mut deg, Number { name: "Rotation", tag: "R", speed: 1.0, decimals: 0, suffix: "°", range: -3600.0..=3600.0 }) {
            s.rotation = deg.to_radians();
        }
        let mut pc = s.scale * 100.0;
        if kit::number(ui, &t, right(y), &mut pc, Number { name: "Scale", tag: "S", speed: 1.0, decimals: 0, suffix: "%", range: 10.0..=2000.0 }) {
            s.scale = pc / 100.0;
        }
        y += 44.0;
        rule(y);

        title(y + 22.0, "Style");
        y += 40.0;
        let bar = |y: f32| Rect::from_min_max(pos2(x0 + 74.0, y - 10.0), pos2(x1 - 42.0, y + 10.0));
        let amount = |y: f32, s: String| kit::text(&p, pos2(x1, y), Align2::RIGHT_CENTER, &s, font(W::Regular, 12.0), c(t.soft));
        if matches!(e.kind, Kind::Node | Kind::Container) {
            name(y + 12.0, "Colour");
            let colors = [[92, 168, 255], [146, 140, 255], [64, 200, 164], [244, 166, 62], [230, 122, 178], [150, 160, 184]];
            for (k, col) in colors.into_iter().enumerate() {
                let r = Rect::from_min_size(pos2(x0 + 80.0 + k as f32 * 25.0, y + 1.0), vec2(22.0, 22.0));
                if kit::swatch(ui, &t, r, k, col, s.hue == col) {
                    s.hue = col;
                }
            }
            y += 32.0;
        }
        name(y + 10.0, "Opacity");
        kit::slider(ui, &t, bar(y + 10.0), "Opacity", &mut s.opacity, 1.0);
        amount(y + 10.0, format!("{:.0}%", s.opacity * 100.0));
        y += 28.0;
        name(y + 10.0, "Corners");
        kit::slider(ui, &t, bar(y + 10.0), "Corners", &mut s.corner, 40.0);
        amount(y + 10.0, format!("{:.0}", s.corner));
        y += 34.0;
        rule(y);

        title(y + 22.0, "Glow");
        kit::toggle(ui, &t, pos2(x1 - 15.0, y + 22.0), "Glow", &mut s.glow.on);
        y += 40.0;
        ui.scope(|ui| {
            if !s.glow.on {
                ui.disable();
            }
            let faded = |c: Color32| if s.glow.on { c } else { c.gamma_multiply(0.45) };
            for (label, value, max, unit) in [
                ("Radius", &mut s.glow.radius, 60.0, 1.0),
                ("Strength", &mut s.glow.strength, 2.0, 100.0),
                ("Flow", &mut s.glow.speed, 2.0, 100.0),
            ] {
                p.text(pos2(x0, y + 10.0), Align2::LEFT_CENTER, label, font(W::Regular, 12.0), faded(c(t.soft)));
                kit::slider(ui, &t, bar(y + 10.0), label, value, max);
                let v = if unit > 1.0 { format!("{:.0}%", *value * unit) } else { format!("{:.0}", *value) };
                p.text(pos2(x1, y + 10.0), Align2::RIGHT_CENTER, v, font(W::Regular, 12.0), faded(c(t.soft)));
                y += 28.0;
            }
        });
        let _ = y;
    }

    fn screenshots(&mut self, ui: &Ui) {
        if let Some((path, n)) = &mut self.shot {
            *n += 1;
            let t = |k: usize, d: f64| std::env::args().nth(k).and_then(|v| v.parse().ok()).unwrap_or(d);
            self.t = t(3, 10.0);
            if t(4, 0.0) > 0.0 && self.theme.dark {
                self.theme = LIGHT;
                kit::style(ui.ctx(), &self.theme);
            }
            ui.ctx().request_repaint();
            if *n == 30 + 14 * std::env::args().nth(5).map_or(0, |l| l.split(';').count() as u32) {
                let path = path.clone();
                ui.ctx().request_screenshot(move |img| {
                    let raw: Vec<u8> = img.pixels().iter().flat_map(|p| p.to_array()).collect();
                    scene::compositor::save_png(&path, &raw, img.resolution()[0] as u32, img.resolution()[1] as u32);
                    std::process::exit(0);
                });
            }
        }
        let Some(al) = &mut self.align else { return };
        // Fast zoom, pan and playback at once. Compares the finished window, not the Scene texture.
        al.frame += 1;
        let t = al.frame as f64 / 60.0;
        self.selected = Some(self.model.find(["worker", "lb", "globe", "dashboard"][(al.frame / 40) as usize % 4]));
        self.t = (4.6 + t) % LENGTH;
        let size = self.compositor.texture().size();
        self.view = Some(View::shake(Size::new(size.width as f64, size.height as f64), t * 2.0));
        self.playing = true;
        self.panels = false;
        if al.frame > 60 && al.frame.is_multiple_of(13) {
            let out = al.results.clone();
            ui.ctx().request_screenshot(move |img| {
                let raw: Vec<u8> = img.pixels().iter().flat_map(|p| p.to_array()).collect();
                out.lock().unwrap().push(view::leftover(&raw, img.resolution()[0]));
            });
        }
        let r = al.results.lock().unwrap();
        if r.len() >= 40 {
            println!("alignment, {} captured frames during fast zoom, pan and playback, {}x{} px", r.len(), size.width, size.height);
            println!("  frames with any picture showing past the toolkit's shape: {}", r.iter().filter(|v| v.0 > 0).count());
            println!("  widest strip: {} px", r.iter().map(|v| v.1).max().unwrap_or(0));
            std::process::exit(0);
        }
    }
}
