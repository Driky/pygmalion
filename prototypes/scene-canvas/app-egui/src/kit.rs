//! The editor's own widgets. egui supplies layout-free areas, input and text; the look is painted here.
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Id, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind,
    Ui, UiBuilder, Vec2, pos2, vec2,
};
use scene::theme::{Rgb, Theme};

pub fn c(v: Rgb) -> Color32 {
    Color32::from_rgb(v[0], v[1], v[2])
}
pub fn a(v: Rgb, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(v[0], v[1], v[2], (alpha * 255.0) as u8)
}

#[derive(Clone, Copy)]
pub enum W {
    Regular,
    Medium,
    Semi,
    Icon,
}
pub fn font(w: W, size: f32) -> FontId {
    let family = match w {
        W::Regular => FontFamily::Proportional,
        W::Medium => FontFamily::Name("medium".into()),
        W::Semi => FontFamily::Name("semi".into()),
        W::Icon => FontFamily::Name("icon".into()),
    };
    FontId::new(size, family)
}

pub fn fonts() -> egui::FontDefinitions {
    use scene::theme as t;
    let mut f = egui::FontDefinitions::empty();
    for (name, bytes) in [("inter", t::INTER), ("medium", t::INTER_MEDIUM), ("semi", t::INTER_SEMIBOLD), ("icon", t::LUCIDE)] {
        f.font_data.insert(name.into(), egui::FontData::from_static(bytes).into());
        f.families.insert(FontFamily::Name(name.into()), vec![name.into(), "inter".into()]);
    }
    f.families.insert(FontFamily::Proportional, vec!["inter".into()]);
    f.families.insert(FontFamily::Monospace, vec!["inter".into()]);
    f
}

/// Colours of the few stock widgets in use: text editing in number fields, tooltips, scroll bars.
pub fn style(ctx: &egui::Context, t: &Theme) {
    ctx.all_styles_mut(|s| {
        s.visuals = if t.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        let v = &mut s.visuals;
        v.panel_fill = c(t.panel);
        v.window_fill = c(t.panel);
        v.window_stroke = Stroke::new(1.0, c(t.line));
        v.menu_corner_radius = CornerRadius::same(7);
        v.popup_shadow = egui::Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(if t.dark { 90 } else { 34 }) };
        v.extreme_bg_color = c(t.field);
        v.selection.bg_fill = a(t.accent, 0.45);
        v.selection.stroke = Stroke::new(1.0, c(t.accent));
        v.override_text_color = Some(c(t.ink));
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
            w.bg_fill = Color32::TRANSPARENT;
            w.weak_bg_fill = Color32::TRANSPARENT;
            w.bg_stroke = Stroke::NONE;
            w.expansion = 0.0;
        }
        for (style, size) in [(egui::TextStyle::Body, 12.5), (egui::TextStyle::Button, 12.5), (egui::TextStyle::Small, 11.0)] {
            s.text_styles.insert(style, font(W::Regular, size));
        }
        s.spacing.item_spacing = Vec2::ZERO;
        s.spacing.button_padding = vec2(0.0, 0.0);
        s.spacing.scroll = egui::style::ScrollStyle::floating();
        s.interaction.selectable_labels = false;
        s.interaction.tooltip_delay = 0.35;
    });
}

pub fn text(p: &Painter, at: Pos2, align: Align2, s: &str, f: FontId, color: Color32) -> Rect {
    p.text(at, align, s, f, color)
}

/// Digits in cells of equal width. egui cannot switch on Inter's tabular figures, and without them a
/// running time readout jitters.
pub fn digits(p: &Painter, at: Pos2, s: &str, size: f32, color: Color32) {
    let mut x = at.x;
    for ch in s.chars() {
        let w = if ch.is_ascii_digit() { size * 0.64 } else { size * 0.30 };
        p.text(pos2(x + w / 2.0, at.y), Align2::CENTER_CENTER, ch, font(W::Medium, size), color);
        x += w;
    }
}

pub fn icon_button(ui: &Ui, t: &Theme, rect: Rect, icon: char, on: bool, name: &str) -> Response {
    let r = ui.interact(rect, ui.scope_id().with(("icon", name)), Sense::click());
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
    let hover = ui.ctx().animate_bool_with_time(r.id, r.hovered() || r.has_focus(), 0.08);
    let bg = if on { c(t.accent_soft) } else { a(t.hover, hover) };
    ui.painter().rect_filled(rect, 6.0, bg);
    if r.has_focus() {
        ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.5, c(t.accent)), StrokeKind::Inside);
    }
    let ink = if on { if t.dark { Color32::WHITE } else { c(t.accent) } } else { c(t.soft).lerp_to_gamma(c(t.ink), hover) };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, font(W::Icon, 16.0), ink);
    r.on_hover_ui(|ui| {
        egui::Frame::new().inner_margin(egui::Margin::symmetric(3, 1)).show(ui, |ui| ui.label(name));
    })
}

pub fn primary(ui: &Ui, t: &Theme, rect: Rect, icon: char, name: &str) -> Response {
    let r = ui.interact(rect, ui.scope_id().with(name), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let hover = ui.ctx().animate_bool_with_time(r.id, r.hovered(), 0.08);
    ui.painter().rect_filled(rect, 7.0, c(t.accent).lerp_to_gamma(Color32::WHITE, 0.10 * hover));
    let g = ui.painter().layout_no_wrap(name.into(), font(W::Medium, 12.5), c(t.on_accent));
    let w = g.size().x + 21.0;
    let x = rect.center().x - w / 2.0;
    ui.painter().text(pos2(x, rect.center().y), Align2::LEFT_CENTER, icon, font(W::Icon, 14.0), c(t.on_accent));
    ui.painter().galley(pos2(x + 21.0, rect.center().y - g.size().y / 2.0), g, Color32::WHITE);
    r
}

/// A number that can be dragged or typed into, with its short name inside the field.
pub struct Number<'a> {
    pub name: &'a str,
    pub tag: &'a str,
    pub speed: f64,
    pub decimals: usize,
    pub suffix: &'a str,
    pub range: std::ops::RangeInclusive<f64>,
}

pub fn number(ui: &mut Ui, t: &Theme, rect: Rect, value: &mut f64, n: Number) -> bool {
    let bg = ui.interact(rect, ui.scope_id().with((n.name, "bg")), Sense::hover());
    let hover = ui.ctx().animate_bool_with_time(bg.id, bg.contains_pointer(), 0.08);
    ui.painter().rect_filled(rect, 6.0, c(t.field).lerp_to_gamma(c(t.hover), hover));
    ui.painter().text(pos2(rect.left() + 9.0, rect.center().y), Align2::LEFT_CENTER, n.tag, font(W::Regular, 12.0), c(t.faint));
    let inner = Rect::from_min_max(pos2(rect.left() + 24.0, rect.top()), rect.max - vec2(4.0, 0.0));
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).id_salt(n.name));
    child.spacing_mut().interact_size = inner.size();
    let r = child.add_sized(
        inner.size(),
        egui::DragValue::new(value).speed(n.speed).fixed_decimals(n.decimals).suffix(n.suffix).range(n.range),
    );
    if r.has_focus() {
        ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.5, c(t.accent)), StrokeKind::Inside);
    }
    let changed = r.changed();
    r.on_hover_text(n.name);
    changed
}

pub fn slider(ui: &Ui, t: &Theme, rect: Rect, name: &str, value: &mut f32, max: f32) -> bool {
    let r = ui.interact(rect, ui.scope_id().with((name, "slider")), Sense::click_and_drag());
    r.widget_info(|| egui::WidgetInfo::slider(true, *value as f64, name));
    let track = Rect::from_center_size(rect.center(), vec2(rect.width() - 12.0, 4.0));
    let mut changed = false;
    if let (true, Some(p)) = (r.dragged() || r.clicked(), r.interact_pointer_pos()) {
        *value = ((p.x - track.left()) / track.width()).clamp(0.0, 1.0) * max;
        changed = true;
    }
    let hover = ui.ctx().animate_bool_with_time(r.id, r.hovered() || r.dragged(), 0.08);
    let x = track.left() + track.width() * (*value / max).clamp(0.0, 1.0);
    let p = ui.painter();
    p.rect_filled(track, 2.0, c(t.hover));
    p.rect_filled(Rect::from_min_max(track.min, pos2(x, track.max.y)), 2.0, c(t.accent));
    p.circle_filled(pos2(x, track.center().y + 0.8), 6.4 + hover, Color32::from_black_alpha(50));
    p.circle_filled(pos2(x, track.center().y), 6.0 + hover, Color32::WHITE);
    changed
}

pub fn toggle(ui: &Ui, t: &Theme, center: Pos2, name: &str, on: &mut bool) -> bool {
    let rect = Rect::from_center_size(center, vec2(30.0, 18.0));
    let r = ui.interact(rect, ui.scope_id().with((name, "toggle")), Sense::click());
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, *on, name));
    if r.clicked() {
        *on = !*on;
    }
    let k = ui.ctx().animate_bool_with_time(r.id, *on, 0.12);
    ui.painter().rect_filled(rect, 9.0, c(t.hover).lerp_to_gamma(c(t.accent), k));
    ui.painter().circle_filled(pos2(rect.left() + 9.0 + 12.0 * k, center.y), 6.5, Color32::WHITE);
    r.clicked()
}

pub fn swatch(ui: &Ui, t: &Theme, rect: Rect, i: usize, color: Rgb, on: bool) -> bool {
    let r = ui.interact(rect, ui.scope_id().with(("swatch", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    ui.painter().rect_filled(rect.shrink(if on { 3.5 } else { 1.0 }), if on { 3.5 } else { 6.0 }, c(color));
    if on {
        ui.painter().rect_stroke(rect, 6.5, Stroke::new(1.75, c(t.accent)), StrokeKind::Inside);
    }
    r.clicked()
}

pub fn id(s: &str) -> Id {
    Id::unique(s)
}
