//! PROTOTYPE, throwaway. Can egui lay out real panels and hold complex controls?
//!   cargo run --release -p panels                    the editor
//!   cargo run --release -p panels -- check <folder>  drives it without a window: pictures, layout timing, accessibility tree
#[cfg(feature = "check")]
mod check;
mod controls;
mod docks;
mod icons;
#[path = "../../app-egui/src/kit.rs"]
#[allow(dead_code)]
mod kit;
mod lang;
mod list;
mod props;
#[path = "../../app-egui/src/timeline.rs"]
mod timeline;

use controls as ctl;
use eframe::egui::{self, Align2, Color32, CursorIcon, Id, Key, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use kit::{W, a, c, font};
use lang::Lang;
use props::{Long, Way};
use scene::kurbo::{Point, Size, Vec2};
use scene::model::LENGTH;
use scene::theme::{DARK, LIGHT, Theme, icon};
use scene::view::{self, Grip, Handles, View};
use scene::{Compositor, Kind, Model, World};
use std::collections::{HashMap, VecDeque};
use std::time::Instant;

pub fn native() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Pygmalion prototype, panels")
            .with_inner_size([1600.0, 1000.0])
            .with_min_inner_size([900.0, 600.0])
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false),
        ..Default::default()
    }
}

fn main() -> eframe::Result {
    #[cfg(feature = "check")]
    if std::env::args().nth(1).as_deref() == Some("check") {
        check::run(&std::env::args().nth(2).unwrap_or("out".into()));
        return Ok(());
    }
    eframe::run_native("pygmalion-panels", native(), Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Docking {
    EguiDock,
    EguiTiles,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tree {
    Ours,
    Ltreeview,
}
pub enum Dialog {
    Delete(usize),
    Rename(usize, String),
    Export { name: String, format: usize, quality: f32, looping: bool },
}
pub enum Do {
    Select(usize),
    Rename(usize),
    Delete(usize),
    Export,
    Say(String),
}

struct Grab {
    grip: Grip,
    last: Point,
}

pub struct App {
    pub theme: Theme,
    pub model: Model,
    gpu: eframe::egui_wgpu::RenderState,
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
    pub closed: Vec<usize>,
    pub lane: timeline::Lane,
    // What this prototype compares.
    pub way: Way,
    pub long: Long,
    pub docking: Docking,
    pub tree: Tree,
    pub lang: Lang,
    pub docks: docks::Docks,
    pub fonts: Vec<String>,
    font_of: HashMap<usize, usize>,
    pub notes: HashMap<usize, String>,
    pub stock: props::Stock,
    pub dialog: Option<Dialog>,
    back: Option<Id>,
    pub todo: Vec<Do>,
    /// Something had the focus, or a popup was open, at the end of the last frame.
    held: bool,
    pub log: VecDeque<String>,
    passes: VecDeque<usize>,
}

/// Names of the fonts on this machine. Only the names are used.
fn font_names() -> Vec<String> {
    let mut all: Vec<String> = ["/System/Library/Fonts", "/System/Library/Fonts/Supplemental"]
        .iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .filter_map(|f| Some(f.ok()?.path().file_stem()?.to_str()?.to_owned()))
        .filter(|n| !n.starts_with('.') && n != "Supplemental")
        .chain(["Inter".into(), "Éclair Display".into()])
        .collect();
    all.sort_by_key(|n| n.to_lowercase());
    all.dedup();
    all
}

impl App {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        cc.egui_ctx.set_fonts(kit::fonts());
        let theme = DARK;
        ctl::style(&cc.egui_ctx, &theme);
        let gpu = cc.wgpu_render_state.clone().expect("the wgpu renderer");
        let compositor = Compositor::new(&gpu.device, &gpu.queue);
        let texture = gpu.renderer.write().register_native_texture(&gpu.device, compositor.view(), wgpu::FilterMode::Nearest);
        let model = Model::new();
        let fonts = font_names();
        let notes = [(model.find("worker"), "Takes jobs from the queue.\nRésumé, naïve, Ærøskøbing, Łódź, señor.".to_owned())];
        Self {
            selected: Some(model.find("worker")),
            theme,
            model,
            gpu,
            compositor,
            texture,
            t: 6.0,
            playing: false,
            looping: true,
            snap: true,
            clock: Instant::now(),
            view: None,
            grab: None,
            tool: 0,
            closed: vec![],
            lane: timeline::Lane::default(),
            way: Way::Plain,
            long: Long::Above,
            docking: Docking::EguiDock,
            tree: Tree::Ours,
            lang: Lang::En,
            docks: docks::Docks::new(),
            fonts,
            font_of: HashMap::new(),
            notes: notes.into(),
            stock: props::Stock::default(),
            dialog: None,
            back: None,
            todo: vec![],
            held: false,
            log: VecDeque::new(),
            passes: VecDeque::new(),
        }
    }
    pub fn seek(&mut self, t: f64) {
        self.t = t.clamp(0.0, LENGTH);
        self.clock = Instant::now();
    }
    pub fn tr(&self, en: &'static str) -> &'static str {
        self.lang.tr(en)
    }
    pub fn say(&mut self, s: impl Into<String>) {
        self.log.push_front(s.into());
        self.log.truncate(60);
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
        for e in &raw.events {
            match e {
                egui::Event::Ime(i) => self.say(format!("input method: {i:?}")),
                egui::Event::Text(s) => self.say(format!("text: {s:?}")),
                egui::Event::AccessKitActionRequest(r) => self.say(format!("screen reader: {:?}", r.action)),
                egui::Event::Key { key, pressed: true, modifiers, repeat: false, .. } => {
                    let shift = if modifiers.shift { "Shift+" } else { "" };
                    self.say(format!("key: {shift}{key:?}"));
                }
                _ => {}
            }
        }
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let now = Instant::now();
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
        self.passes.push_front(ui.ctx().output(|o| o.num_completed_passes) + 1);
        self.passes.truncate(60);

        ui.painter().rect_filled(ui.max_rect(), 0.0, c(self.theme.desk));
        let bar = egui::Frame::new().fill(c(self.theme.panel));
        egui::Panel::top("bar").exact_size(48.0).frame(bar).show(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("choices").exact_size(40.0).frame(egui::Frame::new().fill(Color32::from_rgb(250, 214, 92))).show(ui, |ui| self.choices(ui));
        docks::show(self, ui);
        self.dialogs(ui.ctx());
        self.held = ui.memory(|m| m.focused().is_some()) || egui::Popup::is_any_open(ui.ctx());
        for d in std::mem::take(&mut self.todo) {
            match d {
                Do::Select(i) => self.selected = Some(i),
                Do::Rename(i) => self.open(ui.ctx(), Dialog::Rename(i, self.model.elements[i].label.clone())),
                Do::Delete(i) => self.open(ui.ctx(), Dialog::Delete(i)),
                Do::Export => {
                    let export = Dialog::Export { name: "Order flow".into(), format: 0, quality: 0.8, looping: true };
                    self.open(ui.ctx(), export);
                }
                Do::Say(s) => self.say(format!("command: {s}")),
            }
        }
    }
}

impl App {
    fn open(&mut self, ctx: &egui::Context, d: Dialog) {
        self.back = ctx.memory(|m| m.focused());
        self.dialog = Some(d);
        ctx.request_repaint();
    }

    fn keys(&mut self, ui: &Ui) {
        // A control reached with Tab keeps the keys to itself. After a mere click on a slider or the list, Space
        // still plays.
        let tabbed = ui.memory(|m| m.focused_via().is_some_and(|d| d != egui::FocusDirection::None));
        if ui.ctx().text_edit_focused() || tabbed || self.dialog.is_some() || egui::Popup::is_any_open(ui.ctx()) {
            return;
        }
        let hit = |k| ui.input(|i| i.key_pressed(k) && i.modifiers.is_none());
        if hit(Key::Space) {
            self.playing = !self.playing;
        }
        if hit(Key::F) {
            self.view = None;
        }
        if hit(Key::T) {
            self.switch_theme(ui.ctx());
        }
        // egui drops the focus on Escape before the app sees the key, so nothing seems to have the focus.
        // Escape is ours only if nothing had it a frame ago either.
        if hit(Key::Escape) && !self.held {
            self.selected = None;
        }
    }
    pub fn switch_theme(&mut self, ctx: &egui::Context) {
        self.theme = if self.theme.dark { LIGHT } else { DARK };
        ctl::style(ctx, &self.theme);
    }

    fn top_bar(&mut self, ui: &mut Ui) {
        let t = self.theme;
        let bar = ui.max_rect();
        if ui.interact(bar, kit::id("title"), Sense::DRAG).drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, c(t.line)));
        let tools = [(icon::SELECT, "Select"), (icon::HAND, "Move the view"), (icon::DIAGRAM, "Diagram"), (icon::SHAPE, "Shape"), (icon::EDGE, "Edge"), (icon::TEXT, "Text"), (icon::IMAGE, "Image")];
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add_space(84.0);
            ui.label(RichText::new("Order flow").font(font(W::Semi, 13.0)));
            ui.label(RichText::new("Edited").font(font(W::Regular, 12.0)).color(c(t.faint)));
            ui.spacing_mut().item_spacing.x = 4.0;
            let w = tools.len() as f32 * 36.0;
            ui.add_space((bar.center().x - w / 2.0 - ui.cursor().left()).max(12.0));
            for (i, (g, name)) in tools.into_iter().enumerate() {
                let (rect, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                if kit::icon_button(ui, &t, rect, g, self.tool == i, name).clicked() {
                    self.tool = i;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(12.0);
                if ctl::button(ui, &t, ctl::Kind::Primary, self.tr("Export"), None).clicked() {
                    self.todo.push(Do::Export);
                }
                let (rect, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                let (g, tip) = if t.dark { (icon::SUN, "Light interface") } else { (icon::MOON, "Dark interface") };
                if kit::icon_button(ui, &t, rect, g, false, tip).clicked() {
                    self.switch_theme(ui.ctx());
                }
            });
        });
    }

    /// The prototype's own bar, yellow so that nobody takes it for part of the design.
    fn choices(&mut self, ui: &mut Ui) {
        let ink = Color32::from_rgb(60, 46, 0);
        fn pick<T: PartialEq + Copy>(ui: &mut Ui, title: &str, now: &mut T, all: &[(T, &str)]) -> bool {
            let ink = Color32::from_rgb(60, 46, 0);
            let mut changed = false;
            ui.add_space(14.0);
            ui.label(RichText::new(title).font(font(W::Semi, 12.0)).color(ink));
            ui.add_space(4.0);
            for (v, name) in all {
                let on = now == v;
                let text = RichText::new(*name).font(font(W::Medium, 12.0)).color(if on { Color32::WHITE } else { ink });
                let b = egui::Button::new(text).fill(if on { ink } else { Color32::from_black_alpha(20) }).corner_radius(6).min_size(vec2(0.0, 24.0));
                let r = ui.scope(|ui| {
                    ui.spacing_mut().button_padding = vec2(8.0, 0.0);
                    ui.add(b)
                });
                if r.inner.has_focus() {
                    ui.painter().rect_stroke(r.inner.rect.expand(1.5), 7.0, Stroke::new(1.5, ink), StrokeKind::Outside);
                }
                if r.inner.clicked() {
                    *now = *v;
                    changed = true;
                }
                ui.add_space(3.0);
            }
            changed
        }
        egui::ScrollArea::horizontal().show(ui, |ui| ui.horizontal_centered(|ui| {
            if pick(ui, "Property panel", &mut self.way, &[(Way::Plain, "egui alone"), (Way::Taffy, "egui_taffy"), (Way::Flex, "egui_flex")]) {
                // egui_taffy needs three passes for a wrapping label, and jumps for a frame with egui's usual two.
                let passes = if self.way == Way::Taffy { 3 } else { 2 };
                ui.ctx().options_mut(|o| o.max_passes = passes.try_into().expect("not zero"));
            }
            if self.way == Way::Plain {
                pick(ui, "Setting, long labels", &mut self.long, &[(Long::Above, "above"), (Long::Ellipsis, "ellipsis")]);
            }
            pick(ui, "Element list", &mut self.tree, &[(Tree::Ours, "ours"), (Tree::Ltreeview, "egui_ltreeview")]);
            pick(ui, "Language", &mut self.lang, &lang::ALL);
            if pick(ui, "Panels", &mut false, &[(true, "Reset")]) {
                self.docks = docks::Docks::new();
            }
            let most = self.passes.iter().max().copied().unwrap_or(1);
            ui.add_space(14.0);
            ui.label(RichText::new(format!("{most} layout pass{}", if most > 1 { "es" } else { "" })).font(font(W::Regular, 12.0)).color(ink));
        }));
    }

    pub fn properties(&mut self, ui: &mut Ui) {
        let (t, lang) = (self.theme, self.lang);
        let Some(i) = self.selected else {
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                ui.add(egui::Label::new(RichText::new(self.tr("Select an Element to change it.")).color(c(t.faint))).wrap());
            });
            return;
        };
        let at = self.model.at(self.t).elements[i].rect.origin();
        let e = &mut self.model.elements[i];
        let inter = self.fonts.iter().position(|f| f == "Inter").unwrap_or(0);
        let s = props::Subject {
            key: i,
            label: &mut e.label,
            kind: e.kind,
            style: &mut e.style,
            at,
            notes: self.notes.entry(i).or_default(),
            font: self.font_of.entry(i).or_insert(inter),
            fonts: &self.fonts,
        };
        props::Panel { long: self.long, t, lang, s }.show(ui, self.way);
    }

    pub fn stock_panel(&mut self, ui: &mut Ui) {
        props::stock(ui, &self.theme, &self.fonts, &mut self.stock);
    }

    pub fn log_panel(&mut self, ui: &mut Ui) {
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            egui::Frame::new().inner_margin(16).show(ui, |ui| {
                for s in &self.log {
                    ui.add(egui::Label::new(RichText::new(s).font(font(W::Regular, 12.0)).color(c(self.theme.soft))).truncate());
                    ui.add_space(4.0);
                }
            });
        });
    }

    /// What a right click on an Element offers, in the list and on the canvas alike.
    pub fn element_menu(ui: &mut Ui, t: &Theme, lang: Lang, i: usize, todo: &mut Vec<Do>) {
        let ink = c(t.ink);
        let mut say = |ui: &mut Ui, g: char, s: &'static str, keys: &str| {
            if ctl::item(ui, t, g, lang.tr(s), keys, ink) {
                todo.push(match s {
                    "Rename" => Do::Rename(i),
                    _ => Do::Say(s.into()),
                });
            }
        };
        say(ui, icons::PENCIL, "Rename", "F2");
        say(ui, icons::COPY, "Duplicate", "⌘D");
        ctl::line(ui, t);
        ctl::submenu(ui, t, icon::EFFECT, lang.tr("Animate"), |ui| {
            ctl::submenu(ui, t, icon::PLAY, lang.tr("Reveal"), |ui| {
                say(ui, icon::SUN, "Fade", "");
                say(ui, icon::PLUS, "Grow", "");
                say(ui, icon::EDGE, "Draw on", "");
            });
            ctl::submenu(ui, t, icons::ACTIVITY, lang.tr("Emphasis"), |ui| {
                say(ui, icons::ACTIVITY, "Pulse", "");
                say(ui, icon::LOOP, "Shake", "");
            });
        });
        ctl::submenu(ui, t, icons::FRONT, lang.tr("Order"), |ui| {
            say(ui, icons::FRONT, "Bring to front", "⇧⌘]");
            say(ui, icons::UP, "Bring forward", "⌘]");
            say(ui, icons::DOWN, "Send backward", "⌘[");
            say(ui, icons::BACK, "Send to back", "⇧⌘[");
        });
        ctl::line(ui, t);
        if ctl::item(ui, t, icons::TRASH, lang.tr("Delete"), "⌫", Color32::from_rgb(232, 92, 98)) {
            todo.push(Do::Delete(i));
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.dialog.take() else {
            // One frame after the dialog, since egui refuses the focus to what is still under it.
            if let Some(back) = self.back.take() {
                ctx.memory_mut(|m| m.request_focus(back));
            }
            return;
        };
        let (t, lang) = (self.theme, self.lang);
        let mut done = false;
        let id = Id::unique("dialog");
        let first = !ctx.data(|d| d.get_temp::<bool>(id.with("open"))).unwrap_or(false);
        ctx.data_mut(|d| d.insert_temp(id.with("open"), true));
        let enter = ctx.input(|i| i.key_pressed(Key::Enter));
        let stay = match &mut d {
            Dialog::Delete(i) => ctl::dialog(ctx, &t, id, lang.tr("Delete this Element?"), 340.0, |ui| {
                ui.add(egui::Label::new(RichText::new(lang.tr("Its Actions on the Timeline go with it. You can undo this.")).color(c(t.soft))).wrap());
                let (go, cancel) = ctl::dialog_buttons(ui, &t, ctl::Kind::Danger, lang.tr("Delete"), lang.tr("Cancel"), first);
                if go {
                    self.todo.push(Do::Say(format!("delete {}", self.model.elements[*i].label)));
                }
                done = go || cancel;
            }),
            Dialog::Rename(i, name) => ctl::dialog(ctx, &t, id, lang.tr("Rename"), 340.0, |ui| {
                let r = ctl::text_field(ui, &t, lang.tr("Name"), "", name);
                if first {
                    r.request_focus();
                }
                let (go, cancel) = ctl::dialog_buttons(ui, &t, ctl::Kind::Primary, lang.tr("Rename"), lang.tr("Cancel"), false);
                if go || (r.lost_focus() && enter) {
                    self.model.elements[*i].label = name.clone();
                    done = true;
                }
                done |= cancel;
            }),
            Dialog::Export { name, format, quality, looping } => ctl::dialog(ctx, &t, id, lang.tr("Export video"), 400.0, |ui| {
                let formats: Vec<String> = ["MP4, H.264", "MP4, HEVC", "MP4, AV1", "GIF", "WebM, VP9", "MOV, ProRes 422"].map(String::from).into();
                let words = ctl::Words { search: lang.tr("Search"), nothing: lang.tr("Nothing found") };
                egui::Grid::new("export").num_columns(2).spacing(vec2(14.0, 8.0)).show(ui, |ui| {
                    let label = |ui: &mut Ui, s| ui.label(RichText::new(lang.tr(s)).font(font(W::Regular, 12.5)).color(c(t.soft)));
                    label(ui, "File name");
                    let r = ctl::text_field(ui, &t, lang.tr("File name"), "", name);
                    if first {
                        r.request_focus();
                    }
                    ui.end_row();
                    label(ui, "Format");
                    ctl::dropdown(ui, &t, lang.tr("Format"), &words, &formats, format);
                    ui.end_row();
                    label(ui, "Quality");
                    ctl::slider(ui, &t, lang.tr("Quality"), quality, 1.0, 0.05);
                    ui.end_row();
                    label(ui, "Loop forever");
                    ctl::toggle(ui, &t, lang.tr("Loop forever"), looping);
                    ui.end_row();
                });
                let (go, cancel) = ctl::dialog_buttons(ui, &t, ctl::Kind::Primary, lang.tr("Export"), lang.tr("Cancel"), false);
                if go {
                    self.todo.push(Do::Say(format!("export {name} as {}", formats[*format])));
                }
                done = go || cancel;
            }),
        };
        if stay && !done {
            self.dialog = Some(d);
            return;
        }
        ctx.data_mut(|d| d.remove::<bool>(id.with("open")));
        ctx.request_repaint();
    }

    pub fn canvas(&mut self, ui: &mut Ui) {
        let world = self.model.at(self.t);
        let ppp = ui.ctx().pixels_per_point();
        let rect = ui.max_rect();
        let rect = Rect::from_min_max(((rect.min.to_vec2() * ppp).round() / ppp).to_pos2(), ((rect.max.to_vec2() * ppp).round() / ppp).to_pos2());
        if rect.width() < 2.0 || rect.height() < 2.0 {
            return;
        }
        let px = |p: Pos2| Point::new(((p.x - rect.left()) * ppp) as f64, ((p.y - rect.top()) * ppp) as f64);
        let pt = |p: Point| pos2(rect.left() + p.x as f32 / ppp, rect.top() + p.y as f32 / ppp);
        let size = Size::new((rect.width() * ppp).round() as f64, (rect.height() * ppp).round() as f64);
        let density = ppp as f64;
        let mut view = self.view.unwrap_or(View::fit(size));
        let r = ui.interact(rect, kit::id("canvas"), Sense::CLICK | Sense::DRAG);
        if r.contains_pointer() {
            let (scroll, zoom, at) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta(), i.pointer.latest_pos()));
            if let (true, Some(at)) = (zoom != 1.0, at) {
                view.zoom_at(px(at), size, zoom as f64);
                self.view = Some(view);
            } else if scroll != egui::Vec2::ZERO {
                view.pan(Vec2::new(scroll.x as f64, scroll.y as f64) * density);
                self.view = Some(view);
            }
        }
        let camera = view.affine(size);
        let under = ui.input(|i| i.pointer.latest_pos()).filter(|_| r.contains_pointer()).and_then(|p| self.model.hit(&world, camera.inverse() * px(p)));
        let mut changed = false;
        if r.drag_started_by(egui::PointerButton::Primary)
            && let Some(p) = ui.input(|i| i.pointer.press_origin()).map(px)
        {
            let hit = self.model.hit(&world, camera.inverse() * p);
            let grip = self.selected.and_then(|i| Handles::of(&world, i, camera, density)).and_then(|h| h.grip(p, density));
            let on_handle = grip.filter(|g| *g != Grip::Body || hit == self.selected);
            if on_handle.is_none() {
                self.selected = hit;
            }
            self.grab = on_handle.or(hit.map(|_| Grip::Body)).map(|grip| Grab { grip, last: p });
        }
        if r.clicked() || r.secondary_clicked() {
            self.selected = under;
        }
        if let (Some(g), Some(i), Some(to)) = (&mut self.grab, self.selected, ui.input(|i| i.pointer.latest_pos()).map(px))
            && let Some(h) = Handles::of(&world, i, camera, density)
        {
            view::drag(&mut self.model, i, g.grip, &h, g.last, to, view.zoom);
            g.last = to;
            changed = true;
        }
        if r.drag_stopped() {
            self.grab = None;
        }
        let world: World = if changed { self.model.at(self.t) } else { world };
        if !ui.ctx().will_discard() {
            let resized = self.compositor.render(&self.model, &world, camera, (size.width as u32, size.height as u32));
            if resized {
                self.gpu.renderer.write().update_egui_texture_from_wgpu_texture(&self.gpu.device, self.compositor.view(), wgpu::FilterMode::Nearest, self.texture);
            }
        }
        let p = ui.painter().with_clip_rect(rect);
        p.image(self.texture, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        let blue = c(self.theme.accent);
        if let Some(h) = self.selected.and_then(|i| Handles::of(&world, i, camera, density)) {
            p.add(egui::Shape::closed_line(h.corners.iter().map(|q| pt(*q)).collect(), Stroke::new(1.5, blue)));
            p.line_segment([pt(h.top), pt(h.knob)], Stroke::new(1.5, blue));
            p.circle(pt(h.knob), 4.5, Color32::WHITE, Stroke::new(1.5, blue));
            for q in h.corners {
                p.rect(Rect::from_center_size(pt(q), vec2(8.0, 8.0)), 2.0, Color32::WHITE, Stroke::new(1.5, blue), StrokeKind::Middle);
            }
        }
        if self.grab.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
        let zoom = format!("{:.0}%", view.zoom / density * 100.0);
        let b = Rect::from_min_size(rect.right_bottom() - vec2(64.0, 36.0), vec2(52.0, 24.0));
        p.rect_filled(b, 6.0, a(self.theme.panel, 0.92));
        p.text(b.center(), Align2::CENTER_CENTER, zoom, font(W::Medium, 11.0), c(self.theme.soft));

        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Canvas, true, lang_name(self)));
        let (t, lang, todo) = (self.theme, self.lang, &mut self.todo);
        if let Some(i) = self.selected {
            let at = r.rect.center();
            ctl::context(&r, &t, at, false, |ui| Self::element_menu(ui, &t, lang, i, todo));
        }
    }
}
fn lang_name(app: &App) -> &'static str {
    app.tr("Canvas")
}
pub fn glyph(k: Kind) -> char {
    match k {
        Kind::Container => icon::GROUP,
        Kind::Node => icon::SHAPE,
        Kind::Image(_) => icon::IMAGE,
        Kind::Text => icon::TEXT,
    }
}
