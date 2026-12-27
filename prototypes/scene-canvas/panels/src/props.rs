//! The property panel, once per way of laying it out. The controls are the same in all three.
//!   Plain   egui alone. The labels are measured first, so the panel is right in the same frame.
//!   Taffy   a CSS grid, from `egui_taffy`.
//!   Flex    flexbox rows, from `egui_flex`.
use crate::controls::{self as ctl, ColourWords, H, Number, Words};
use crate::kit::{W, c, font};
use crate::lang::Lang;
use eframe::egui::{self, FontId, Label, RichText, Stroke, TextWrapMode, Ui, UiBuilder, pos2, vec2};
use egui_taffy::taffy::{self, prelude::*};
use egui_taffy::{TuiBuilderLogic, tid, tui};
use scene::Kind;
use scene::model::Style as Look;
use scene::theme::{Rgb, Theme};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    Plain,
    Taffy,
    Flex,
}

/// What happens to a label that is wider than its column.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Long {
    /// One line, cut with an ellipsis, whole in a tooltip.
    Ellipsis,
    /// Wraps between words. A row whose label still does not fit puts it above the control.
    Above,
}

/// The least width of this panel. A narrower one, such as a small floating window, scrolls sideways.
pub const LEAST: f32 = 240.0;
const EDGE: f32 = 16.0;
const GAP: f32 = 10.0;
/// Labels take the width of the longest one, up to this share of the panel. Then they wrap.
const SHARE: f32 = 0.42;

pub const PRESETS: [(Rgb, &str); 6] = [
    ([92, 168, 255], "Blue"),
    ([146, 140, 255], "Violet"),
    ([64, 200, 164], "Green"),
    ([244, 166, 62], "Orange"),
    ([230, 122, 178], "Pink"),
    ([150, 160, 184], "Grey"),
];

/// Everything the panel edits, apart from what egui remembers by itself.
pub struct Subject<'a> {
    pub key: usize,
    pub label: &'a mut String,
    pub kind: Kind,
    pub style: &'a mut Look,
    pub at: scene::kurbo::Point,
    pub notes: &'a mut String,
    pub font: &'a mut usize,
    pub fonts: &'a [String],
}

pub struct Panel<'a> {
    pub long: Long,
    pub t: Theme,
    pub lang: Lang,
    pub s: Subject<'a>,
}

#[derive(Clone, Copy, PartialEq)]
enum Row {
    Name,
    Presets,
    Colour,
    Font,
    Opacity,
    Corners,
    Radius,
    Strength,
    Flow,
}
impl Row {
    fn label(self) -> &'static str {
        match self {
            Row::Name => "Name",
            Row::Presets => "Presets",
            Row::Colour => "Colour",
            Row::Font => "Font",
            Row::Opacity => "Opacity",
            Row::Corners => "Corners",
            Row::Radius => "Radius",
            Row::Strength => "Strength",
            Row::Flow => "Flow",
        }
    }
}
const STYLE: [Row; 5] = [Row::Presets, Row::Colour, Row::Font, Row::Opacity, Row::Corners];
const GLOW: [Row; 3] = [Row::Radius, Row::Strength, Row::Flow];

fn label_font() -> FontId {
    font(W::Regular, 12.0)
}
fn text(s: &str, w: W, size: f32) -> RichText {
    RichText::new(s).font(font(w, size))
}

impl Panel<'_> {
    pub fn show(&mut self, ui: &mut Ui, way: Way) {
        scroll(ui, |ui| {
            ui.push_id((way as u8, self.s.key), |ui| match way {
                Way::Plain => self.plain(ui),
                Way::Taffy => self.taffy(ui),
                Way::Flex => self.flex(ui),
            });
            ctl::follow_focus(ui);
        });
    }
    fn tr(&self, en: &'static str) -> &'static str {
        self.lang.tr(en)
    }
    fn label_width(&self, ui: &Ui, panel: f32) -> f32 {
        let widest = [Row::Name].iter().chain(&STYLE).chain(&GLOW).map(|r| {
            let s = self.tr(r.label()).to_owned();
            ui.painter().layout_no_wrap(s, label_font(), c(self.t.soft)).size().x
        });
        widest.fold(0.0, f32::max).ceil().min((panel * SHARE).floor())
    }
    fn kind(&self) -> &'static str {
        self.tr(match self.s.kind {
            Kind::Node => "Node",
            Kind::Container => "Container",
            Kind::Image(_) => "Image",
            Kind::Text => "Text",
        })
    }
    fn soft(&self, s: &str) -> Label {
        Label::new(text(s, W::Regular, 12.0).color(c(self.t.soft)))
    }

    /// The control of one row. It fills the width it gets.
    fn control(&mut self, ui: &mut Ui, row: Row) {
        let (t, name) = (self.t, self.tr(row.label()));
        let words = Words { search: self.tr("Search"), nothing: self.tr("Nothing found") };
        let colours = ColourWords {
            pad: self.tr("Saturation and brightness"),
            hue: self.tr("Hue"),
            saturation: self.tr("Saturation"),
            brightness: self.tr("Brightness"),
            hex: self.tr("Hex"),
        };
        let s = &mut *self.s.style;
        match row {
            Row::Name => drop(ctl::text_field(ui, &t, name, "", self.s.label)),
            Row::Presets => {
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing = vec2(3.0, 0.0);
                    ui.spacing_mut().interact_size.y = H;
                    ui.horizontal_wrapped(|ui| {
                        for (rgb, name) in PRESETS {
                            if ctl::swatch(ui, &t, rgb, name, s.hue == rgb) {
                                s.hue = rgb;
                            }
                        }
                    });
                });
            }
            Row::Colour => drop(ctl::colour(ui, &t, name, &colours, &mut s.hue)),
            Row::Font => drop(ctl::dropdown(ui, &t, name, &words, self.s.fonts, self.s.font)),
            Row::Opacity => amount(ui, &t, name, &mut s.opacity, 1.0, 100.0, "%"),
            Row::Corners => amount(ui, &t, name, &mut s.corner, 40.0, 1.0, ""),
            Row::Radius => amount(ui, &t, name, &mut s.glow.radius, 60.0, 1.0, ""),
            Row::Strength => amount(ui, &t, name, &mut s.glow.strength, 2.0, 100.0, "%"),
            Row::Flow => amount(ui, &t, name, &mut s.glow.speed, 2.0, 100.0, "%"),
        }
    }

    fn place(&mut self, ui: &mut Ui, k: usize, width: f32) {
        let far = -9999.0..=9999.0;
        let (t, at) = (self.t, self.s.at);
        let name = self.tr(["X position", "Y position", "Rotation", "Scale"][k]);
        let s = &mut *self.s.style;
        let mut v = [at.x, at.y, s.rotation.to_degrees(), s.scale * 100.0][k];
        let (tag, suffix, range) = [("X", "", far.clone()), ("Y", "", far), ("R", "°", -3600.0..=3600.0), ("S", "%", 10.0..=2000.0)][k].clone();
        let r = ctl::number(ui, &t, width, &mut v, Number { name, tag, speed: 1.0, suffix, range });
        if r.changed() {
            match k {
                0 => s.offset.x += v - at.x,
                1 => s.offset.y += v - at.y,
                2 => s.rotation = v.to_radians(),
                _ => s.scale = v / 100.0,
            }
        }
        r.on_hover_text(name);
    }

    fn notes(&mut self, ui: &mut Ui) {
        let (name, hint) = (self.tr("Notes"), self.tr("What this Element is for"));
        ctl::text_area(ui, &self.t, name, hint, self.s.notes);
    }

    // egui alone.

    fn plain(&mut self, ui: &mut Ui) {
        let t = self.t;
        let w = ui.available_width() - 2.0 * EDGE;
        // All labels are known before anything is placed, so there is nothing to correct afterwards.
        let label = self.label_width(ui, w);

        section(ui, &t, false, |ui| {
            let kind = self.kind();
            split(ui, |ui| ui.add(Label::new(text(self.s.label, W::Semi, 13.5)).truncate()), |ui| ui.add(self.soft(kind)));
            ui.add_space(10.0);
            self.plain_row(ui, label, Row::Name);
        });
        section(ui, &t, true, |ui| {
            ui.add(Label::new(text(self.tr("Place"), W::Semi, 12.0)).wrap());
            ui.add_space(8.0);
            let columns = if w < 190.0 { 1 } else { 2 };
            let each = (w - 8.0 * (columns - 1) as f32) / columns as f32;
            for line in [0, 1, 2, 3].chunks(columns) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for k in line {
                        self.place(ui, *k, each);
                    }
                });
                ui.add_space(6.0);
            }
        });
        section(ui, &t, true, |ui| {
            ui.add(Label::new(text(self.tr("Style"), W::Semi, 12.0)).wrap());
            ui.add_space(8.0);
            let coloured = matches!(self.s.kind, Kind::Node | Kind::Container);
            for row in STYLE.into_iter().filter(|r| coloured || !matches!(r, Row::Presets | Row::Colour)) {
                self.plain_row(ui, label, row);
            }
        });
        section(ui, &t, true, |ui| {
            let name = self.tr("Glow");
            split(ui, |ui| ui.add(Label::new(text(name, W::Semi, 12.0)).wrap()), |ui| ctl::toggle(ui, &t, name, &mut self.s.style.glow.on));
            ui.add_space(8.0);
            ui.add_enabled_ui(self.s.style.glow.on, |ui| {
                for row in GLOW {
                    self.plain_row(ui, label, row);
                }
            });
        });
        section(ui, &t, true, |ui| {
            ui.add(Label::new(text(self.tr("Notes"), W::Semi, 12.0)).wrap());
            ui.add_space(8.0);
            self.notes(ui);
        });
    }

    /// A label and a control beside it. A control taller than a line keeps the label at its top.
    fn plain_row(&mut self, ui: &mut Ui, column: f32, row: Row) {
        let at = ui.cursor().min;
        let w = ui.available_width();
        let name = self.tr(row.label());
        let wide = |s: &str| ui.painter().layout_no_wrap(s.into(), label_font(), c(self.t.soft)).size().x;
        let g = ui.painter().layout(name.into(), label_font(), c(self.t.soft), column);
        let cut = self.long == Long::Ellipsis && wide(name) > column;
        // Goes by the width alone, so a row cannot flicker between the two while the panel is resized.
        let above = self.long == Long::Above && (g.rows.len() > 2 || name.split(' ').any(|word| wide(word) > column));
        let high = if cut || above { label_font().size + 3.0 } else { g.size().y };
        let first = if above { high } else { high.max(H) };
        let label = if above { w } else { column };
        let left = egui::Rect::from_min_size(at + vec2(0.0, (first - high) / 2.0), vec2(label, high));
        let words = self.soft(name);
        let words = if cut { words.truncate() } else { words.wrap() };
        ui.scope_builder(UiBuilder::new().max_rect(left), |ui| ui.add(words));
        let right = if above {
            egui::Rect::from_min_size(pos2(at.x, at.y + first + 4.0), vec2(w, f32::INFINITY))
        } else {
            egui::Rect::from_min_size(pos2(at.x + label + GAP, at.y + (first - H) / 2.0), vec2(w - label - GAP, f32::INFINITY))
        };
        let used = ui.scope_builder(UiBuilder::new().max_rect(right).id_salt(row as u8), |ui| self.control(ui, row)).response.rect;
        // egui shows the whole text of a cut label to the pointer. This does the same for the keyboard.
        let focused = ctl::focused_place(ui.ctx());
        if cut && focused.is_some_and(|(layer, rect)| layer == ui.layer_id() && used.contains(rect.center())) {
            egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), ui.scope_id().with(("whole", row as u8)), left).show(|ui| ui.label(name));
        }
        let bottom = (at.y + first).max(used.bottom()) + if above { 8.0 } else { 4.0 };
        ui.advance_cursor_after_rect(egui::Rect::from_min_max(at, pos2(at.x + w, bottom)));
    }

    // A grid.

    fn taffy(&mut self, ui: &mut Ui) {
        let t = self.t;
        let column = |gap: f32| taffy::Style { flex_direction: taffy::FlexDirection::Column, align_items: taffy::AlignItems::STRETCH, gap: length(gap), ..Default::default() };
        let between = taffy::Style { justify_content: taffy::JustifyContent::SPACE_BETWEEN, align_items: taffy::AlignItems::CENTER, gap: length(8.0), ..Default::default() };
        // `fit-content` cannot work for wrapping labels: a label's smallest width is one letter, and its height
        // is only known once it has a width. So the label column is measured here, as without the add-on.
        let w = ui.available_width() - 2.0 * EDGE;
        let label = self.label_width(ui, w);
        let grid = taffy::Style {
            display: taffy::Display::Grid,
            grid_template_columns: vec![length(label), minmax(length(0.0), fr(1.0))],
            align_items: taffy::AlignItems::CENTER,
            gap: taffy::Size { width: length(GAP), height: length(4.0) },
            ..Default::default()
        };
        let cell = |w: f32| taffy::Style { min_size: taffy::Size { width: length(w), height: auto() }, flex_grow: 1.0, flex_basis: length(w), ..Default::default() };
        let title = |s: &str| Label::new(text(s, W::Semi, 12.0)).wrap();
        ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
        // An "infinite" control asks for the whole panel on top of its label, so the root must be held to the panel.
        let full = ui.available_width();
        let mut root = column(0.0);
        root.size.width = length(full);
        root.max_size.width = length(full);
        tui(ui, ui.scope_id().with("taffy")).reserve_available_width().style(root).show(|tui| {
            for part in 0..5 {
                let mut style = column(8.0);
                style.max_size.width = length(full);
                style.padding = taffy::Rect { left: length(EDGE), right: length(EDGE), top: length(12.0), bottom: length(12.0) };
                tui.id(tid(part)).style(style).add_with_background_ui(
                    |ui, container| {
                        if part > 0 {
                            ui.painter().hline(container.full_container().x_range(), container.full_container().top(), Stroke::new(1.0, c(t.line)));
                        }
                    },
                    |tui, ()| {
                        let mut rows: &[Row] = &[];
                        match part {
                            0 => {
                                tui.style(between.clone()).add(|tui| {
                                    tui.wrap_mode(TextWrapMode::Truncate).style(taffy::Style { flex_shrink: 1.0, min_size: length(0.0), ..Default::default() }).ui_add(Label::new(text(self.s.label, W::Semi, 13.5)).extend());
                                    tui.style(taffy::Style { flex_shrink: 0.0, ..Default::default() }).wrap_mode(TextWrapMode::Extend).ui_add(self.soft(self.kind()));
                                });
                                rows = &[Row::Name];
                            }
                            1 => {
                                tui.ui_add(title(self.tr("Place")));
                                let wrap = taffy::Style { flex_wrap: taffy::FlexWrap::Wrap, gap: length(8.0), ..Default::default() };
                                tui.style(wrap).add(|tui| {
                                    for k in 0..4 {
                                        tui.id(tid(k)).style(cell(88.0)).ui_manual(|ui, _| {
                                            let w = ui.available_width();
                                            self.place(ui, k, w);
                                            stretchy(ui)
                                        });
                                    }
                                });
                            }
                            2 => {
                                tui.ui_add(title(self.tr("Style")));
                                rows = if matches!(self.s.kind, Kind::Node | Kind::Container) { &STYLE } else { &STYLE[2..] };
                            }
                            3 => {
                                let name = self.tr("Glow");
                                tui.style(between.clone()).add(|tui| {
                                    tui.style(taffy::Style { flex_shrink: 1.0, ..Default::default() }).ui_add(title(name).extend());
                                    tui.style(taffy::Style { flex_shrink: 0.0, ..Default::default() }).ui(|ui| ctl::toggle(ui, &t, name, &mut self.s.style.glow.on));
                                });
                                rows = &GLOW;
                            }
                            _ => {
                                tui.ui_add(title(self.tr("Notes")));
                                tui.ui_manual(|ui, _| {
                                    self.notes(ui);
                                    stretchy(ui)
                                });
                            }
                        }
                        if rows.is_empty() {
                            return;
                        }
                        tui.style(grid.clone()).enabled_ui(part != 3 || self.s.style.glow.on).add(|tui| {
                            for row in rows {
                                tui.id(tid((*row as u8, 0))).ui_add(self.soft(self.tr(row.label())).wrap());
                                tui.id(tid((*row as u8, 1))).ui_manual(|ui, _| {
                                    self.control(ui, *row);
                                    stretchy(ui)
                                });
                            }
                        });
                    },
                );
            }
        });
    }

    // Flexbox rows.

    fn flex(&mut self, ui: &mut Ui) {
        use egui_flex::{Flex, FlexAlign, item};
        let t = self.t;
        let w = ui.available_width() - 2.0 * EDGE;
        // Rows are separate, so lining up their labels takes the same measuring as without the add-on.
        let label = self.label_width(ui, w);
        let line = |this: &mut Self, ui: &mut Ui, row: Row| {
            Flex::horizontal().id_salt(row as u8).w_full().align_items(FlexAlign::Center).gap(vec2(GAP, 0.0)).show(ui, |flex| {
                let words = this.soft(this.tr(row.label())).wrap();
                flex.add_ui(item().basis(label), |ui| {
                    ui.set_width(label);
                    ui.add(words)
                });
                flex.add_ui(item().grow(1.0).basis(60.0), |ui| this.control(ui, row));
            });
            ui.add_space(4.0);
        };
        section(ui, &t, false, |ui| {
            Flex::horizontal().w_full().show(ui, |flex| {
                flex.add_ui(item().grow(1.0).shrink().align_self_content(egui::Align2::LEFT_CENTER), |ui| ui.add(Label::new(text(self.s.label, W::Semi, 13.5)).truncate()));
                flex.add(item(), self.soft(self.kind()));
            });
            ui.add_space(10.0);
            line(self, ui, Row::Name);
        });
        section(ui, &t, true, |ui| {
            ui.add(Label::new(text(self.tr("Place"), W::Semi, 12.0)).wrap());
            ui.add_space(8.0);
            Flex::horizontal().id_salt("place").w_full().wrap(true).gap(vec2(8.0, 6.0)).show(ui, |flex| {
                for k in 0..4 {
                    flex.add_ui(item().grow(1.0).basis(88.0), |ui| {
                        let w = ui.available_width();
                        self.place(ui, k, w);
                    });
                }
            });
        });
        section(ui, &t, true, |ui| {
            ui.add(Label::new(text(self.tr("Style"), W::Semi, 12.0)).wrap());
            ui.add_space(8.0);
            let coloured = matches!(self.s.kind, Kind::Node | Kind::Container);
            for row in STYLE.into_iter().filter(|r| coloured || !matches!(r, Row::Presets | Row::Colour)) {
                line(self, ui, row);
            }
        });
        section(ui, &t, true, |ui| {
            let name = self.tr("Glow");
            Flex::horizontal().id_salt("glow").w_full().align_items(FlexAlign::Center).show(ui, |flex| {
                flex.add_ui(item().grow(1.0).align_self_content(egui::Align2::LEFT_CENTER), |ui| ui.label(text(name, W::Semi, 12.0)));
                flex.add_ui(item(), |ui| ctl::toggle(ui, &t, name, &mut self.s.style.glow.on));
            });
            ui.add_space(8.0);
            ui.add_enabled_ui(self.s.style.glow.on, |ui| {
                for row in GLOW {
                    line(self, ui, row);
                }
            });
        });
        section(ui, &t, true, |ui| {
            ui.add(Label::new(text(self.tr("Notes"), W::Semi, 12.0)).wrap());
            ui.add_space(8.0);
            self.notes(ui);
        });
    }
}

/// Tells taffy that a control may be any width. Otherwise the width it got becomes the least it can have, and
/// the panel can grow but never shrink.
fn stretchy(ui: &Ui) -> egui_taffy::TuiContainerResponse<()> {
    let size = vec2(40.0, ui.min_size().y);
    egui_taffy::TuiContainerResponse { inner: (), min_size: size, intrinsic_size: None, max_size: size, infinite: egui::Vec2b::new(true, false) }
}

/// A slider and its number, which can be typed.
fn amount(ui: &mut Ui, t: &Theme, name: &str, value: &mut f32, max: f32, shown: f32, unit: &str) {
    let field = 50.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let bar = (ui.available_width() - field - 6.0).max(40.0);
        ui.scope_builder(UiBuilder::new().max_rect(egui::Rect::from_min_size(ui.cursor().min, vec2(bar, H))), |ui| {
            let r = ctl::slider(ui, t, name, value, max, 1.0 / shown);
            // Spoken as it is shown: 100%, and not 1.
            ui.ctx().accesskit_node_builder(r.id, |n| n.set_value(format!("{:.0}{unit}", *value * shown)));
        });
        let mut v = (*value * shown) as f64;
        if ctl::number(ui, t, field, &mut v, Number { name, tag: "", speed: 0.5, suffix: unit, range: 0.0..=(max * shown) as f64 }).changed() {
            *value = v as f32 / shown;
        }
    });
}

fn section(ui: &mut Ui, t: &Theme, rule: bool, content: impl FnOnce(&mut Ui)) {
    if rule {
        ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), Stroke::new(1.0, c(t.line)));
    }
    egui::Frame::new().inner_margin(egui::Margin::symmetric(EDGE as i8, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        content(ui);
    });
}

fn scroll(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let room = ui.available_width();
    egui::ScrollArea::new([room < LEAST - 0.5, true]).auto_shrink(false).show(ui, |ui| {
        ui.set_width(room.max(LEAST));
        content(ui);
    });
}

/// Something at the left that gives way to something at the right.
fn split<A, B>(ui: &mut Ui, left: impl FnOnce(&mut Ui) -> A, right: impl FnOnce(&mut Ui) -> B) {
    egui::Sides::new().shrink_left().spacing(8.0).show(ui, left, right);
}

/// Stock egui, for comparison: what one gets by only restyling.
pub fn stock(ui: &mut Ui, t: &Theme, fonts: &[String], state: &mut Stock) {
    scroll(ui, |ui| {
        egui::Frame::new().inner_margin(EDGE).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            ui.spacing_mut().button_padding = vec2(8.0, 5.0);
            ui.spacing_mut().interact_size = vec2(40.0, 24.0);
            let w = &mut ui.visuals_mut().widgets;
            for (v, fill) in [(&mut w.inactive, t.field), (&mut w.open, t.field), (&mut w.hovered, t.hover), (&mut w.active, t.hover)] {
                v.weak_bg_fill = c(fill);
                v.bg_fill = c(fill);
            }
            let head = |ui: &mut Ui, s: &str| {
                ui.add_space(6.0);
                ui.label(text(s, W::Semi, 12.0))
            };
            head(ui, "ComboBox, no search");
            egui::ComboBox::from_id_salt("stock font").selected_text(&fonts[state.font]).width(ui.available_width()).show_ui(ui, |ui| {
                for (i, f) in fonts.iter().enumerate() {
                    ui.selectable_value(&mut state.font, i, f);
                }
            });
            head(ui, "CompletionPopup, a text field with suggestions");
            let id = ui.make_persistent_id("complete");
            egui::CompletionPopup::new(id).word_boundary(|_| false).align(egui::RectAlign::BOTTOM_START).show(
                ui,
                egui::TextEdit::singleline(&mut state.typed).hint_text("Type a font name").desired_width(f32::INFINITY),
                |q| {
                    let word = q.word.to_lowercase();
                    let hits = fonts.iter().filter(|f| f.to_lowercase().contains(&word) && **f != q.word);
                    hits.take(50).map(egui::Suggestion::new).collect()
                },
            );
            head(ui, "Colour picker");
            ui.color_edit_button_srgb(&mut state.colour);
            head(ui, "Slider, check box, buttons");
            ui.add(egui::Slider::new(&mut state.amount, 0.0..=100.0).trailing_fill(true).text("Amount"));
            ui.checkbox(&mut state.on, "Loop forever");
            ui.horizontal(|ui| {
                let _ = ui.button("Button");
                ui.menu_button("Menu", |ui| {
                    ui.menu_button("Nested", |ui| ui.button("Inside").clicked());
                    let _ = ui.button("Item");
                });
            });
            head(ui, "Text");
            ui.add(egui::TextEdit::multiline(&mut state.text).desired_width(f32::INFINITY));
        });
        ctl::follow_focus(ui);
    });
}
#[derive(Default)]
pub struct Stock {
    font: usize,
    typed: String,
    colour: Rgb,
    amount: f32,
    on: bool,
    text: String,
}
