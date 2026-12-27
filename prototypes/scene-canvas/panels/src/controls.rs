//! Pygmalion's own controls, laid out by egui instead of placed by hand: each one takes the width it
//! is given. All of them work with the keyboard and describe themselves to a screen reader.
use crate::icons;
use crate::kit::{W, c, font};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, EventFilter, FocusDirection, Frame, Id, Key, Margin, Modal, Popup, PopupCloseBehavior,
    Pos2, Rect, Response, RichText, Role, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2, WidgetInfo, accesskit,
    pos2, vec2,
};
use scene::theme::{Rgb, Theme, icon};

pub const H: f32 = 28.0;

/// Buttons and sliders show their focus only when it came from the keyboard, as browsers do.
pub fn ring(ui: &Ui, t: &Theme, r: &Response, rect: Rect, radius: f32) {
    if r.focused_via().is_some_and(|d| d != FocusDirection::None) {
        ui.painter().rect_stroke(rect.expand(1.0), radius + 1.0, Stroke::new(1.75, c(t.accent)), StrokeKind::Outside);
    }
}
/// egui gives the focus to a clicked text field only. This gives it to the rest of what listens to the arrows.
fn focus_on_press(r: &Response) {
    if r.is_pointer_button_down_on() && r.ctx.input(|i| i.pointer.primary_pressed()) {
        r.request_focus();
    }
}
/// Where the focus is, as of the last frame. `read_response` would tell as well, but it takes the focus away from
/// a widget when the click was elsewhere, even one that asked for the focus in this very frame.
pub fn focused_place(ctx: &egui::Context) -> Option<(egui::LayerId, Rect)> {
    let id = ctx.memory(|m| m.focused())?;
    ctx.viewport(|v| v.prev_pass.widgets.get(id).map(|w| (w.layer_id, w.rect)))
}
fn full(ui: &Ui, least: f32) -> Vec2 {
    vec2(ui.available_width().max(least), H)
}

/// Arrow keys (Shift for ten steps), Home, End, and the same requests from a screen reader.
fn steps(ui: &Ui, r: &Response, axis_x: bool) -> f64 {
    // Asked before `input`: calling back into egui from inside one of its closures locks up for good.
    let focused = r.has_focus();
    if focused {
        let filter = EventFilter { horizontal_arrows: axis_x, vertical_arrows: !axis_x, ..Default::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(r.id, filter));
    }
    ui.input(|i| {
        let (less, more) = if axis_x { (Key::ArrowLeft, Key::ArrowRight) } else { (Key::ArrowDown, Key::ArrowUp) };
        let keys = if focused { i.num_presses(more) as f64 - i.num_presses(less) as f64 } else { 0.0 };
        let asked = i.num_accesskit_action_requests(r.id, accesskit::Action::Increment) as f64
            - i.num_accesskit_action_requests(r.id, accesskit::Action::Decrement) as f64;
        keys * if i.modifiers.shift { 10.0 } else { 1.0 } + asked
    })
}

/// All four arrows on one value, as sliders have it. An arrow that nobody claims moves the focus elsewhere.
fn all_steps(ui: &Ui, r: &Response) -> f64 {
    let keys = |k| ui.input(|i| i.num_presses(k)) as f64;
    let fast = if ui.input(|i| i.modifiers.shift) { 10.0 } else { 1.0 };
    let across = steps(ui, r, true);
    if !r.has_focus() {
        return across;
    }
    let both = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
    ui.memory_mut(|m| m.set_focus_lock_filter(r.id, both));
    across + (keys(Key::ArrowUp) - keys(Key::ArrowDown)) * fast
}

pub fn slider(ui: &mut Ui, t: &Theme, name: &str, value: &mut f32, max: f32, step: f32) -> Response {
    let (rect, mut r) = ui.allocate_exact_size(full(ui, 40.0), Sense::click_and_drag());
    focus_on_press(&r);
    let track = Rect::from_center_size(rect.center(), vec2(rect.width() - 14.0, 4.0));
    let old = *value;
    if let (true, Some(p)) = (r.dragged() || r.clicked(), r.interact_pointer_pos()) {
        *value = ((p.x - track.left()) / track.width()).clamp(0.0, 1.0) * max;
    }
    let by = all_steps(ui, &r) as f32;
    if by != 0.0 {
        *value = (((*value / step).round() + by) * step).clamp(0.0, max);
    }
    if r.has_focus() {
        ui.input(|i| {
            if i.key_pressed(Key::Home) {
                *value = 0.0;
            }
            if i.key_pressed(Key::End) {
                *value = max;
            }
        });
    }
    if *value != old {
        r.mark_changed();
    }
    r.widget_info(|| WidgetInfo::slider(ui.is_enabled(), *value as f64, name));
    ui.ctx().accesskit_node_builder(r.id, |n| {
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(max as f64);
        n.set_numeric_value_step(step as f64);
        n.add_action(accesskit::Action::Increment);
        n.add_action(accesskit::Action::Decrement);
    });

    let hover = ui.ctx().animate_bool_with_time(r.id, r.hovered() || r.dragged(), 0.08);
    let x = track.left() + track.width() * (*value / max).clamp(0.0, 1.0);
    let p = ui.painter();
    p.rect_filled(track, 2.0, c(t.hover));
    p.rect_filled(Rect::from_min_max(track.min, pos2(x, track.max.y)), 2.0, c(t.accent));
    p.circle_filled(pos2(x, track.center().y + 0.8), 6.4 + hover, Color32::from_black_alpha(50));
    p.circle_filled(pos2(x, track.center().y), 6.0 + hover, Color32::WHITE);
    ring(ui, t, &r, Rect::from_center_size(pos2(x, track.center().y), Vec2::splat(14.0)), 7.0);
    r
}

pub struct Number<'a> {
    pub name: &'a str,
    pub tag: &'a str,
    pub speed: f64,
    pub suffix: &'a str,
    pub range: std::ops::RangeInclusive<f64>,
}

/// egui's `DragValue` inside our own frame: it brings dragging, typing, arrow keys and its description.
pub fn number(ui: &mut Ui, t: &Theme, width: f32, value: &mut f64, n: Number) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(width, H), Sense::hover());
    let hover = ui.rect_contains_pointer(rect) && ui.is_enabled();
    ui.painter().rect_filled(rect, 6.0, if hover { c(t.hover) } else { c(t.field) });
    let tag = ui.painter().text(rect.left_center() + vec2(9.0, 0.0), Align2::LEFT_CENTER, n.tag, font(W::Regular, 12.0), c(t.faint));
    let left = if n.tag.is_empty() { rect.left() + 2.0 } else { tag.right() + 4.0 };
    let inner = Rect::from_min_max(pos2(left, rect.top()), rect.max - vec2(2.0, 0.0));
    // A child outside the flow: `rect` is already allocated.
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).id_salt(n.name));
    child.spacing_mut().interact_size = inner.size();
    let r = child.add_sized(inner.size(), egui::DragValue::new(value).speed(n.speed).fixed_decimals(0).suffix(n.suffix).range(n.range));
    if r.has_focus() {
        ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.5, c(t.accent)), StrokeKind::Inside);
    }
    r.accessible_name(n.name)
}

pub fn toggle(ui: &mut Ui, t: &Theme, name: &str, on: &mut bool) -> Response {
    let (rect, mut r) = ui.allocate_exact_size(vec2(30.0, 18.0), Sense::click());
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    r.widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), *on, name));
    let k = ui.ctx().animate_bool_with_time(r.id, *on, 0.12);
    ui.painter().rect_filled(rect, 9.0, c(t.hover).lerp_to_gamma(c(t.accent), k));
    ui.painter().circle_filled(pos2(rect.left() + 9.0 + 12.0 * k, rect.center().y), 6.5, Color32::WHITE);
    ring(ui, t, &r, rect, 9.0);
    r
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Plain,
    Primary,
    Danger,
}
/// As wide as its text, unless `width` says otherwise. A long text is cut with an ellipsis.
pub fn button(ui: &mut Ui, t: &Theme, kind: Kind, text: &str, width: Option<f32>) -> Response {
    let ink = if kind == Kind::Plain { c(t.ink) } else { c(t.on_accent) };
    let room = width.unwrap_or(ui.available_width()).max(H) - 24.0;
    let g = egui::WidgetText::from(RichText::new(text).font(font(W::Medium, 12.5)).color(ink)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        room,
        egui::TextStyle::Button,
    );
    let (rect, r) = ui.allocate_exact_size(vec2(width.unwrap_or(g.size().x + 24.0), 30.0), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), text));
    let k = ui.ctx().animate_bool_with_time(r.id, r.hovered(), 0.08);
    let fill = match kind {
        Kind::Plain => c(t.field).lerp_to_gamma(c(t.hover), k),
        Kind::Primary => c(t.accent).lerp_to_gamma(Color32::WHITE, 0.10 * k),
        Kind::Danger => Color32::from_rgb(205, 62, 70).lerp_to_gamma(Color32::WHITE, 0.10 * k),
    };
    ui.painter().rect_filled(rect, 7.0, fill);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, ink);
    ring(ui, t, &r, rect, 7.0);
    r
}

pub fn swatch(ui: &mut Ui, t: &Theme, color: Rgb, name: &str, on: bool) -> bool {
    let (cell, r) = ui.allocate_exact_size(vec2(22.0, H), Sense::click());
    let rect = Rect::from_center_size(cell.center(), Vec2::splat(22.0));
    r.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), on, name));
    ui.painter().rect_filled(rect.shrink(if on { 3.5 } else { 1.0 }), if on { 3.5 } else { 6.0 }, c(color));
    if on {
        ui.painter().rect_stroke(rect, 6.5, Stroke::new(1.75, c(t.accent)), StrokeKind::Inside);
    }
    ring(ui, t, &r, rect, 6.0);
    r.on_hover_text(name).clicked()
}

fn popup_frame(t: &Theme, margin: i8) -> Frame {
    Frame::new()
        .fill(c(t.panel))
        .stroke(Stroke::new(1.0, c(t.line)))
        .corner_radius(9)
        .inner_margin(margin)
        .shadow(egui::Shadow { offset: [0, 6], blur: 20, spread: 0, color: Color32::from_black_alpha(if t.dark { 110 } else { 40 }) })
}

fn field_frame(ui: &Ui, t: &Theme, id: Id, margin: Margin) -> Frame {
    let on = ui.memory(|m| m.has_focus(id));
    let stroke = Stroke::new(1.5, if on { c(t.accent) } else { Color32::TRANSPARENT });
    Frame::new().fill(c(t.field)).corner_radius(6).inner_margin(margin).stroke(stroke)
}

pub fn text_field(ui: &mut Ui, t: &Theme, name: &str, hint: &str, text: &mut String) -> Response {
    let id = ui.make_persistent_id(name);
    let frame = field_frame(ui, t, id, Margin::symmetric(8, 5));
    TextEdit::singleline(text).id(id).hint_text(hint).frame(frame).desired_width(f32::INFINITY).show(ui).response.response.accessible_name(name)
}

/// Several lines. Tab leaves the field, as in every form.
pub fn text_area(ui: &mut Ui, t: &Theme, name: &str, hint: &str, text: &mut String) -> Response {
    let id = ui.make_persistent_id(name);
    let frame = field_frame(ui, t, id, Margin::symmetric(8, 6));
    TextEdit::multiline(text)
        .id(id)
        .hint_text(hint)
        .frame(frame)
        .desired_rows(4)
        .desired_width(f32::INFINITY)
        .show(ui)
        .response
        .response
        .accessible_name(name)
}

// Searchable dropdown.

#[derive(Clone, Default)]
struct Search {
    query: String,
    at: usize,
}

/// Lower case and without accents, so that "e" finds "é".
fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|ch| match ch {
            'à'..='å' => 'a',
            'è'..='ë' => 'e',
            'ì'..='ï' => 'i',
            'ò'..='ö' => 'o',
            'ù'..='ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            _ => ch,
        })
        .collect()
}

pub struct Words<'a> {
    pub search: &'a str,
    pub nothing: &'a str,
}

pub fn dropdown(ui: &mut Ui, t: &Theme, name: &str, words: &Words, items: &[String], chosen: &mut usize) -> Response {
    let (rect, mut r) = ui.allocate_exact_size(full(ui, 60.0), Sense::click());
    let id = r.id.with("list");
    let open = Popup::is_id_open(ui.ctx(), id);
    // Arrow down opens it, as on every system.
    let by_key = r.has_focus() && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::ArrowDown));
    if (r.clicked() && !open) || by_key {
        Popup::open_id(ui.ctx(), id);
        ui.data_mut(|d| {
            d.insert_temp(id, Search { query: String::new(), at: *chosen });
            d.remove::<bool>(id.with("shown"));
        });
    }
    r.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), name);
        info.current_text_value = Some(items[*chosen].clone());
        info
    });
    ui.ctx().accesskit_node_builder(r.id, |n| n.set_expanded(open));
    ui.painter().rect_filled(rect, 6.0, if r.hovered() || open { c(t.hover) } else { c(t.field) });
    let inner = Rect::from_min_max(rect.min + vec2(9.0, 0.0), rect.max - vec2(26.0, 0.0));
    let g = egui::WidgetText::from(RichText::new(&items[*chosen]).font(font(W::Regular, 12.5)).color(c(t.ink))).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        inner.width(),
        egui::TextStyle::Body,
    );
    ui.painter().galley(pos2(inner.left(), rect.center().y - g.size().y / 2.0), g, c(t.ink));
    ui.painter().text(rect.right_center() - vec2(14.0, 0.0), Align2::CENTER_CENTER, icons::CHEVRONS, font(W::Icon, 12.0), c(t.faint));
    ring(ui, t, &r, rect, 6.0);

    let mut picked = None;
    Popup::from_response(&r)
        .id(id)
        .open_memory(None)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .align(egui::RectAlign::BOTTOM_START)
        .gap(4.0)
        .width(rect.width().max(220.0) - 14.0)
        .frame(popup_frame(t, 6))
        .accessible_name(name)
        .show(|ui| picked = search_list(ui, t, id, name, words, items, *chosen));
    if let Some(i) = picked {
        if i != *chosen {
            *chosen = i;
            r.mark_changed();
        }
        Popup::close_id(ui.ctx(), id);
    }
    // Focus goes back to where it came from, whichever way the list was closed.
    if open && !Popup::is_id_open(ui.ctx(), id) {
        r.request_focus();
    }
    r
}

fn search_list(ui: &mut Ui, t: &Theme, id: Id, name: &str, words: &Words, items: &[String], chosen: usize) -> Option<usize> {
    let mut s: Search = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let first = !ui.data(|d| d.get_temp::<bool>(id.with("shown"))).unwrap_or(false) || ui.is_sizing_pass();
    ui.data_mut(|d| d.insert_temp(id.with("shown"), true));
    let (up, down, enter) = ui.input_mut(|i| {
        let mut hit = |k| i.consume_key(egui::Modifiers::NONE, k);
        (hit(Key::ArrowUp), hit(Key::ArrowDown), hit(Key::Enter))
    });
    // The Enter that opened the list is still there in this frame.
    let enter = enter && !first;
    let field = id.with("query");
    let before = s.query.clone();
    let glass = RichText::new(icons::SEARCH).font(font(W::Icon, 12.0)).color(c(t.faint));
    let r = TextEdit::singleline(&mut s.query)
        .id(field)
        .hint_text(words.search)
        .prefix(glass)
        .frame(field_frame(ui, t, field, Margin::symmetric(8, 5)))
        .desired_width(f32::INFINITY)
        .show(ui)
        .response
        .response;
    if !r.has_focus() {
        r.request_focus();
    }
    let needle = fold(&s.query);
    let found: Vec<usize> = (0..items.len()).filter(|i| fold(&items[*i]).contains(&needle)).collect();
    let mut moved = first;
    if s.query != before {
        s.at = 0;
        moved = true;
    }
    if !found.is_empty() {
        s.at = s.at.min(found.len() - 1);
        if down || up {
            s.at = (s.at + if down { 1 } else { found.len() - 1 }) % found.len();
            moved = true;
        }
    }
    let mut picked = (enter && !found.is_empty()).then(|| found[s.at]);
    ui.add_space(6.0);
    let mut active = None;
    let shown = 9.0;
    ui.ctx().accesskit_node_builder(field, |n| {
        n.set_label(name);
        n.set_role(accesskit::Role::EditableComboBox);
    });
    if found.is_empty() {
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), H), Sense::hover());
        r.widget_info(|| WidgetInfo::labeled(Role::Label, true, words.nothing));
        ui.painter().text(rect.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, words.nothing, font(W::Regular, 12.5), c(t.faint));
    } else {
        let mut area = ScrollArea::vertical().max_height(26.0 * shown).min_scrolled_height(26.0 * (found.len() as f32).min(shown)).auto_shrink([false, true]);
        if moved {
            // Only the visible rows exist, so the list is scrolled by its numbers and not by a row.
            let last: f32 = ui.data(|d| d.get_temp(id.with("offset"))).unwrap_or(0.0);
            let y = s.at as f32 * 26.0;
            let to = if first { y - 26.0 * 4.0 } else { last.clamp(y - 26.0 * (shown - 1.0), y) };
            area = area.vertical_scroll_offset(to.max(0.0));
        }
        let out = area.show_rows(ui, 26.0, found.len(), |ui, range| {
            for k in range {
                let i = found[k];
                let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::CLICK);
                r.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, k == s.at, &items[i]));
                if r.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
                    s.at = k;
                }
                if k == s.at {
                    active = Some(r.id);
                    ui.painter().rect_filled(rect, 5.0, c(t.accent_soft));
                }
                if i == chosen {
                    ui.painter().text(rect.left_center() + vec2(12.0, 0.0), Align2::CENTER_CENTER, icons::CHECK, font(W::Icon, 12.0), c(t.accent));
                }
                let ink = if k == s.at { c(t.ink) } else { c(t.soft) };
                ui.painter().with_clip_rect(rect).text(rect.left_center() + vec2(24.0, 0.0), Align2::LEFT_CENTER, &items[i], font(W::Regular, 12.5), ink);
                if r.clicked() {
                    picked = Some(i);
                }
            }
        });
        ui.data_mut(|d| d.insert_temp(id.with("offset"), out.state.clamped_offset().y));
    }
    // Typing stays in the search field while the arrows move through the list.
    if let Some(row) = active {
        ui.ctx().accesskit_node_builder(field, |n| n.set_active_descendant(row.accesskit_id()));
    }
    ui.data_mut(|d| d.insert_temp(id, s));
    picked
}

// Colour picker.

pub fn hex(v: Rgb) -> String {
    format!("{:02X}{:02X}{:02X}", v[0], v[1], v[2])
}
fn parse_hex(s: &str) -> Option<Rgb> {
    let s = s.trim().trim_start_matches('#');
    let wide: String = if s.len() == 3 { s.chars().flat_map(|ch| [ch, ch]).collect() } else { s.into() };
    (wide.len() == 6 && wide.is_ascii()).then_some(())?;
    let part = |i| u8::from_str_radix(&wide[i..i + 2], 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}

/// Hue, saturation and brightness as every design tool counts them. egui's own `Hsva` works on linear
/// light, so its numbers do not match: it gives a hue of 23 where others say 34.
#[derive(Clone, Copy, PartialEq)]
struct Hsv {
    h: f32,
    s: f32,
    v: f32,
}
impl Hsv {
    fn of(c: Rgb) -> Self {
        let [r, g, b] = c.map(|x| x as f32 / 255.0);
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        let d = max - min;
        let h = if d == 0.0 {
            0.0
        } else if max == r {
            ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        Self { h: h / 6.0, s: if max == 0.0 { 0.0 } else { d / max }, v: max }
    }
    fn rgb(self) -> Rgb {
        let part = |n: f32| {
            let k = (n + self.h * 6.0) % 6.0;
            ((self.v - self.v * self.s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u8
        };
        [part(5.0), part(3.0), part(1.0)]
    }
}

#[derive(Clone)]
struct Pick {
    /// Hue and saturation have to survive a trip through black or grey, so the colour alone is not enough.
    hsv: Hsv,
    rgb: Rgb,
    hex: String,
}

pub struct ColourWords<'a> {
    pub pad: &'a str,
    pub hue: &'a str,
    pub saturation: &'a str,
    pub brightness: &'a str,
    pub hex: &'a str,
}

/// A picture of `w` by `h` colours stretched over a rounded rectangle.
fn gradient(ui: &Ui, id: Id, rect: Rect, radius: f32, w: usize, h: usize, at: impl Fn(f32, f32) -> Color32) {
    let px: Vec<Color32> = (0..w * h).map(|i| at((i % w) as f32 / (w - 1).max(1) as f32, (i / w) as f32 / (h - 1).max(1) as f32)).collect();
    let img = egui::ColorImage::new([w, h], px);
    let tex = match ui.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        Some(mut tex) => {
            tex.set(img, egui::TextureOptions::LINEAR);
            tex
        }
        None => ui.ctx().load_texture("gradient", img, egui::TextureOptions::LINEAR),
    };
    let (u, v) = (0.5 / w as f32, 0.5 / h as f32);
    let uv = Rect::from_min_max(pos2(u, if h == 1 { 0.5 } else { v }), pos2(1.0 - u, if h == 1 { 0.5 } else { 1.0 - v }));
    ui.painter().add(egui::epaint::RectShape::filled(rect, CornerRadius::same(radius as u8), Color32::WHITE).with_texture(tex.id(), uv));
    ui.data_mut(|d| d.insert_temp(id, tex));
}
fn knob(ui: &Ui, at: Pos2, fill: Color32) {
    ui.painter().circle_filled(at + vec2(0.0, 0.8), 8.0, Color32::from_black_alpha(70));
    ui.painter().circle(at, 6.5, fill, Stroke::new(2.0, Color32::WHITE));
}

/// The button that shows the colour. The picker opens under it.
pub fn colour(ui: &mut Ui, t: &Theme, name: &str, words: &ColourWords, value: &mut Rgb) -> Response {
    let (rect, mut r) = ui.allocate_exact_size(full(ui, 60.0), Sense::click());
    let id = r.id.with("picker");
    let open = Popup::is_id_open(ui.ctx(), id);
    if r.clicked() && !open {
        Popup::open_id(ui.ctx(), id);
    }
    r.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::ColorWell, ui.is_enabled(), name);
        info.current_text_value = Some(format!("#{}", hex(*value)));
        info
    });
    ui.ctx().accesskit_node_builder(r.id, |n| n.set_expanded(open));
    ui.painter().rect_filled(rect, 6.0, if r.hovered() || open { c(t.hover) } else { c(t.field) });
    let chip = Rect::from_center_size(rect.left_center() + vec2(15.0, 0.0), Vec2::splat(16.0));
    ui.painter().rect_filled(chip, 4.0, c(*value));
    ui.painter().text(rect.left_center() + vec2(31.0, 0.0), Align2::LEFT_CENTER, format!("#{}", hex(*value)), font(W::Regular, 12.5), c(t.ink));
    ring(ui, t, &r, rect, 6.0);

    let before = *value;
    Popup::from_response(&r)
        .id(id)
        .open_memory(None)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .align(egui::RectAlign::BOTTOM_START)
        .align_alternatives(&[egui::RectAlign::BOTTOM_END, egui::RectAlign::TOP_START, egui::RectAlign::LEFT_START])
        .gap(4.0)
        .width(236.0)
        .frame(popup_frame(t, 12))
        .accessible_name(name)
        .show(|ui| picker(ui, t, id, words, value, !open));
    if *value != before {
        r.mark_changed();
    }
    if open && !Popup::is_id_open(ui.ctx(), id) {
        r.request_focus();
    }
    r
}

fn picker(ui: &mut Ui, t: &Theme, id: Id, words: &ColourWords, value: &mut Rgb, first: bool) {
    let fresh = |v: Rgb| Pick { hsv: Hsv::of(v), rgb: v, hex: hex(v) };
    let mut s = ui.data(|d| d.get_temp::<Pick>(id)).filter(|p| p.rgb == *value).unwrap_or_else(|| fresh(*value));
    let old = s.hsv;
    let w = 212.0;
    ui.set_width(w);
    ui.spacing_mut().item_spacing = vec2(6.0, 10.0);

    // Saturation across, brightness up.
    let (pad, r) = ui.allocate_exact_size(vec2(w, 140.0), Sense::click_and_drag());
    focus_on_press(&r);
    if first {
        r.request_focus();
    }
    if let (true, Some(p)) = (r.is_pointer_button_down_on() || r.clicked(), r.interact_pointer_pos()) {
        s.hsv.s = ((p.x - pad.left()) / pad.width()).clamp(0.0, 1.0);
        s.hsv.v = 1.0 - ((p.y - pad.top()) / pad.height()).clamp(0.0, 1.0);
    }
    if r.has_focus() {
        s.hsv.s = (s.hsv.s + steps(ui, &r, true) as f32 / 100.0).clamp(0.0, 1.0);
        s.hsv.v = (s.hsv.v + steps(ui, &r, false) as f32 / 100.0).clamp(0.0, 1.0);
        let both = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(r.id, both));
    }
    r.widget_info(|| WidgetInfo::labeled(Role::Slider, true, words.pad));
    ui.ctx().accesskit_node_builder(r.id, |n| {
        n.set_value(format!("{} {:.0} %, {} {:.0} %", words.saturation, s.hsv.s * 100.0, words.brightness, s.hsv.v * 100.0));
    });
    let hue = s.hsv.h;
    gradient(ui, id.with("pad"), pad, 6.0, 32, 32, |x, y| c(Hsv { h: hue, s: x, v: 1.0 - y }.rgb()));
    knob(ui, pos2(pad.left() + pad.width() * s.hsv.s, pad.bottom() - pad.height() * s.hsv.v), c(s.hsv.rgb()));
    ring(ui, t, &r, pad, 6.0);

    let (bar, r) = ui.allocate_exact_size(vec2(w, 14.0), Sense::click_and_drag());
    focus_on_press(&r);
    if let (true, Some(p)) = (r.is_pointer_button_down_on() || r.clicked(), r.interact_pointer_pos()) {
        s.hsv.h = ((p.x - bar.left()) / bar.width()).clamp(0.0, 0.9999);
    }
    s.hsv.h = (s.hsv.h + all_steps(ui, &r) as f32 / 360.0).clamp(0.0, 0.9999);
    r.widget_info(|| WidgetInfo::slider(true, (s.hsv.h * 360.0) as f64, words.hue));
    gradient(ui, id.with("hue"), bar, 7.0, 64, 1, |x, _| c(Hsv { h: x, s: 1.0, v: 1.0 }.rgb()));
    knob(ui, pos2(bar.left() + bar.width() * s.hsv.h, bar.center().y), c(Hsv { h: s.hsv.h, s: 1.0, v: 1.0 }.rgb()));
    ring(ui, t, &r, bar, 7.0);

    ui.horizontal(|ui| {
        let third = (w - 12.0) / 3.0;
        for (name, tag, part, scale) in
            [(words.hue, "H", &mut s.hsv.h, 360.0), (words.saturation, "S", &mut s.hsv.s, 100.0), (words.brightness, "B", &mut s.hsv.v, 100.0)]
        {
            let mut v = (*part * scale) as f64;
            if number(ui, t, third, &mut v, Number { name, tag, speed: 0.5, suffix: "", range: 0.0..=scale as f64 }).changed() {
                *part = (v as f32 / scale).min(if scale == 360.0 { 0.9999 } else { 1.0 });
            }
        }
    });
    let typed = text_field(ui, t, words.hex, "RRGGBB", &mut s.hex);
    if typed.changed()
        && let Some(v) = parse_hex(&s.hex)
    {
        s.hsv = Hsv::of(v);
        (s.rgb, *value) = (v, v);
    } else if s.hsv != old {
        s.rgb = s.hsv.rgb();
        *value = s.rgb;
        s.hex = hex(s.rgb);
    }
    ui.data_mut(|d| d.insert_temp(id, s));
}

// Menus: egui's own menu behaviour, with our look.

pub fn menu_style(t: Theme) -> impl Fn(&mut egui::Style) + Send + Sync + 'static {
    move |s| {
        s.spacing.item_spacing = vec2(0.0, 1.0);
        s.spacing.button_padding = vec2(8.0, 5.0);
        s.spacing.menu_margin = Margin::same(6);
        s.visuals.window_fill = c(t.panel);
        s.visuals.window_stroke = Stroke::new(1.0, c(t.line));
        s.visuals.menu_corner_radius = CornerRadius::same(9);
        let w = &mut s.visuals.widgets;
        for v in [&mut w.hovered, &mut w.active, &mut w.open] {
            v.weak_bg_fill = c(t.accent_soft);
            v.bg_fill = c(t.accent_soft);
        }
        for v in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            v.corner_radius = CornerRadius::same(5);
        }
    }
}
fn entry<'a>(t: &Theme, glyph: char, text: &'a str, ink: Color32) -> (RichText, RichText) {
    let tint = if ink == c(t.ink) { c(t.soft) } else { ink };
    (RichText::new(glyph).font(font(W::Icon, 13.0)).color(tint), RichText::new(text).font(font(W::Regular, 12.5)).color(ink))
}
pub fn item(ui: &mut Ui, t: &Theme, glyph: char, text: &str, keys: &str, ink: Color32) -> bool {
    let keys = RichText::new(keys).font(font(W::Regular, 12.0)).color(c(t.faint));
    let r = ui.add(egui::Button::new(entry(t, glyph, text, ink)).gap(9.0).shortcut_text(keys).min_size(vec2(190.0, 26.0)));
    ui.ctx().accesskit_node_builder(r.id, |n| {
        n.set_role(accesskit::Role::MenuItem);
        n.set_label(text);
    });
    if r.clicked() {
        // egui closes a menu for a click of the pointer, not for Enter or a screen reader's press.
        ui.close();
    }
    r.clicked()
}
pub fn submenu(ui: &mut Ui, t: &Theme, glyph: char, text: &str, content: impl FnOnce(&mut Ui)) {
    let arrow = RichText::new(icon::RIGHT).font(font(W::Icon, 12.0)).color(c(t.faint));
    let b = egui::Button::new(entry(t, glyph, text, c(t.ink))).gap(9.0).right_text(arrow).min_size(vec2(190.0, 26.0));
    let (r, inner) = egui::containers::menu::SubMenuButton::from_button(b).ui(ui, content);
    ui.ctx().accesskit_node_builder(r.id, |n| {
        n.set_role(accesskit::Role::MenuItem);
        n.set_label(text);
        n.set_has_popup(accesskit::HasPopup::Menu);
        n.set_expanded(inner.is_some());
    });
}
pub fn line(ui: &mut Ui, t: &Theme) {
    // The room a menu offers is far wider than the menu, so the line goes by the items above it.
    let (rect, _) = ui.allocate_exact_size(vec2(ui.min_rect().width(), 9.0), Sense::hover());
    ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0, c(t.line)));
}
/// Right click, or the keyboard's own way in: Shift+F10. egui opens context menus with the pointer only.
/// `at` is where the menu opens for the keyboard. `asked` opens it for a right click on a part of `r`.
/// Returns whether the menu is open.
pub fn context(r: &Response, t: &Theme, at: Pos2, asked: bool, content: impl FnOnce(&mut Ui)) -> bool {
    let by_key = r.has_focus() && r.ctx.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, Key::F10));
    let mut menu = Popup::context_menu(r).style(menu_style(*t));
    let id = menu.get_id();
    let mark = id.with("by key");
    if by_key {
        r.ctx.data_mut(|d| d.insert_temp(mark, true));
        menu = menu.open_memory(Some(egui::SetOpenCommand::Bool(true)));
    } else if r.secondary_clicked() || asked {
        r.ctx.data_mut(|d| d.insert_temp(mark, false));
        menu = menu.open_memory(Some(egui::SetOpenCommand::Bool(true)));
    }
    if r.ctx.data(|d| d.get_temp(mark)).unwrap_or(false) {
        menu = menu.at_position(at);
    }
    let open = menu.show(content).is_some();
    let was = r.ctx.data(|d| d.get_temp(id.with("open"))).unwrap_or(false);
    r.ctx.data_mut(|d| d.insert_temp(id.with("open"), open));
    if open && !was {
        // Otherwise a widget that keeps the arrows for itself never lets them into the menu.
        r.ctx.memory_mut(|m| m.set_focus_lock_filter(r.id, EventFilter::default()));
    }
    // egui closes the menu with Escape, but leaves the focus on nothing.
    if was && !open && r.ctx.memory(|m| m.focused().is_none_or(|f| f != r.id)) {
        r.request_focus();
    }
    open
}

/// Brings what just took the focus into view. egui does not: Tab goes to controls that cannot be seen.
/// Called last inside a scroll area.
pub fn follow_focus(ui: &Ui) {
    let mark = ui.scope_id().with("followed");
    let now = ui.memory(|m| m.focused());
    let last: Option<Id> = ui.data(|d| d.get_temp(mark)).flatten();
    if now == last {
        return;
    }
    ui.data_mut(|d| d.insert_temp(mark, now));
    if let Some((layer, rect)) = focused_place(ui.ctx())
        && layer == ui.layer_id()
        && ui.min_rect().contains(rect.center())
        && !ui.clip_rect().contains_rect(rect)
    {
        ui.scroll_to_rect(rect.expand(8.0), None);
    }
}

// Dialogs.

/// Shows `content` over everything else. Returns false once it should close: Escape or a click outside.
pub fn dialog(ctx: &egui::Context, t: &Theme, id: Id, title: &str, width: f32, content: impl FnOnce(&mut Ui)) -> bool {
    let out = Modal::new(id)
        .area(Modal::default_area(id).accessible_name(title))
        .backdrop_color(Color32::from_black_alpha(if t.dark { 130 } else { 70 }))
        .frame(popup_frame(t, 20).corner_radius(12))
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new(title).font(font(W::Semi, 15.0)));
            ui.add_space(14.0);
            content(ui);
        });
    !out.should_close()
}
/// Buttons at the right end, the main one last, as macOS has them, and reached last with Tab as well.
/// `focus` puts the focus on Cancel. Returns (main, cancel).
pub fn dialog_buttons(ui: &mut Ui, t: &Theme, kind: Kind, main: &str, cancel: &str, focus: bool) -> (bool, bool) {
    ui.add_space(18.0);
    let wide = |s: &str| ui.painter().layout_no_wrap(s.into(), font(W::Medium, 12.5), Color32::WHITE).size().x + 24.0;
    let used = wide(main) + wide(cancel) + 8.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.add_space(ui.available_width() - used);
        let no = button(ui, t, Kind::Plain, cancel, None);
        if focus {
            no.request_focus();
        }
        (button(ui, t, kind, main, None).clicked(), no.clicked())
    })
    .inner
}

/// Text colours per widget state instead of one for everything, which would also override the add-ons'.
pub fn style(ctx: &egui::Context, t: &Theme) {
    crate::kit::style(ctx, t);
    let ink = c(t.ink);
    ctx.all_styles_mut(move |s| {
        s.visuals.override_text_color = None;
        let w = &mut s.visuals.widgets;
        for v in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            v.fg_stroke = Stroke::new(1.0, ink);
        }
    });
}
