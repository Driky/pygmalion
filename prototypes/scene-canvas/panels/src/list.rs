//! The list of Elements, twice: our own rows, and `egui_ltreeview`.
use crate::kit::{W, a, c, font};
use crate::{App, Do, controls as ctl, glyph};
use eframe::egui::{self, Align2, EventFilter, Id, Key, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, accesskit, pos2, vec2};
use egui_ltreeview::{Action, NodeBuilder, TreeView, TreeViewState};
use scene::Kind;
use scene::theme::icon;

const ROW: f32 = 28.0;

impl App {
    fn order(&self) -> Vec<usize> {
        let mut order = self.model.children()[&None].clone();
        order.sort_by_key(|i| (self.model.elements[*i].kind == Kind::Node, *i));
        order
    }
    fn kids(&self, i: usize) -> Vec<usize> {
        self.model.children().get(&Some(i)).cloned().unwrap_or_default()
    }

    /// One thing takes the focus: the list. The arrows move the selection inside it.
    pub fn our_list(&mut self, ui: &mut Ui) {
        let (t, lang) = (self.theme, self.lang);
        let mut rows: Vec<(usize, usize)> = vec![];
        for i in self.order() {
            rows.push((i, 0));
            if !self.closed.contains(&i) {
                rows.extend(self.kids(i).into_iter().map(|k| (k, 1)));
            }
        }
        let area = ui.max_rect();
        let list = ui.interact(area, Id::unique("element list"), Sense::click());
        let at = rows.iter().position(|r| Some(r.0) == self.selected);
        let mut to = None;
        let menu = ui.data(|d| d.get_temp::<bool>(list.id.with("menu"))).unwrap_or(false);
        if list.has_focus() && !menu {
            let all = EventFilter { vertical_arrows: true, horizontal_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(list.id, all));
            let hit = |k| ui.input(|i| i.num_presses(k));
            let (down, up) = (hit(Key::ArrowDown), hit(Key::ArrowUp));
            if down + up > 0 {
                to = Some(at.map_or(0, |a| (a + down).saturating_sub(up).min(rows.len() - 1)));
            }
            if hit(Key::Home) > 0 {
                to = Some(0);
            }
            if hit(Key::End) > 0 {
                to = Some(rows.len() - 1);
            }
            if let Some(i) = self.selected {
                let (holds, closed) = (!self.kids(i).is_empty(), self.closed.contains(&i));
                if hit(Key::ArrowRight) > 0 && holds {
                    if closed { self.closed.retain(|k| *k != i) } else { to = at.map(|a| a + 1) }
                }
                if hit(Key::ArrowLeft) > 0 {
                    match self.model.elements[i].parent {
                        Some(p) => to = rows.iter().position(|r| r.0 == p),
                        None if holds && !closed => self.closed.push(i),
                        None => {}
                    }
                }
                if hit(Key::F2) > 0 || hit(Key::Enter) > 0 {
                    self.todo.push(Do::Rename(i));
                }
                if hit(Key::Delete) + hit(Key::Backspace) > 0 {
                    self.todo.push(Do::Delete(i));
                }
            }
        }
        if let Some(k) = to {
            self.selected = Some(rows[k].0);
        }
        list.widget_info(|| WidgetInfo::labeled(Role::Tree, true, lang.tr("Elements")));

        let world = self.model.at(self.t);
        let mut scroll = egui::ScrollArea::vertical().auto_shrink(false);
        if let Some(k) = to {
            let seen: f32 = ui.data(|d| d.get_temp(list.id)).unwrap_or(0.0);
            let y = k as f32 * ROW;
            scroll = scroll.vertical_scroll_offset(seen.clamp((y + ROW - area.height()).max(0.0), y.max(0.0)));
        }
        let mut active: Option<egui::Response> = None;
        let mut asked = false;
        let out = scroll.show_rows(ui, ROW, rows.len(), |ui, range| {
            for (i, depth) in rows[range].iter().copied() {
                let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
                let r = ui.interact(row, list.id.with(i), Sense::CLICK);
                let e = &self.model.elements[i];
                let on = self.selected == Some(i);
                r.widget_info(|| WidgetInfo::selected(Role::TreeItem, true, on, &e.label));
                let holds = e.kind == Kind::Container;
                ui.ctx().accesskit_node_builder(r.id, |n| {
                    n.set_level(depth + 1);
                    if holds {
                        n.set_expanded(!self.closed.contains(&i));
                    }
                });
                let pill = row.shrink2(vec2(8.0, 1.0));
                if on || r.hovered() {
                    ui.painter().rect_filled(pill, 6.0, if on { c(t.accent_soft) } else { a(t.hover, 0.6) });
                }
                if on {
                    active = Some(r.clone());
                    if list.has_focus() {
                        ui.painter().rect_stroke(pill, 6.0, Stroke::new(1.5, c(t.accent)), StrokeKind::Inside);
                    }
                }
                let (x, y) = (pill.left() + 8.0 + depth as f32 * 16.0, row.center().y);
                let dim = if world.elements[i].present { 1.0 } else { 0.4 };
                let mut toggled = false;
                if holds {
                    let hit = Rect::from_center_size(pos2(x + 6.0, y), vec2(18.0, 24.0));
                    toggled = ui.interact(hit, r.id.with("open"), Sense::CLICK).clicked();
                    let g = if self.closed.contains(&i) { icon::RIGHT } else { icon::DOWN };
                    ui.painter().text(pos2(x + 6.0, y), Align2::CENTER_CENTER, g, font(W::Icon, 12.0), c(t.faint));
                }
                let tint = if matches!(e.kind, Kind::Node | Kind::Container) { a(e.style.hue, dim) } else { a(t.faint, dim) };
                ui.painter().text(pos2(x + 24.0, y), Align2::CENTER_CENTER, glyph(e.kind), font(W::Icon, 13.0), tint);
                let ink = if on { c(t.ink) } else { a(t.soft, dim) };
                ui.painter().with_clip_rect(pill.intersect(ui.clip_rect())).text(pos2(x + 40.0, y), Align2::LEFT_CENTER, &e.label, font(W::Regular, 12.5), ink);
                if toggled {
                    match self.closed.iter().position(|k| *k == i) {
                        Some(k) => drop(self.closed.remove(k)),
                        None => self.closed.push(i),
                    }
                } else if r.clicked() || r.secondary_clicked() {
                    self.selected = Some(i);
                    list.request_focus();
                    asked = r.secondary_clicked();
                }
            }
        });
        ui.data_mut(|d| d.insert_temp(list.id, out.state.clamped_offset().y));
        if let Some(row) = &active {
            ui.ctx().accesskit_node_builder(list.id, |n| n.set_active_descendant(accesskit::NodeId::from(row.id.accesskit_id())));
        }
        if let Some(i) = self.selected {
            let at = active.map_or(area.center(), |r| r.rect.left_bottom() + vec2(48.0, 0.0));
            let todo = &mut self.todo;
            // The menu belongs to the list, which holds the focus, so the arrows find their way into it.
            let menu = ctl::context(&list, &t, at, asked, |ui| Self::element_menu(ui, &t, lang, i, todo));
            ui.data_mut(|d| d.insert_temp(list.id.with("menu"), menu));
        }
    }

    pub fn ltreeview(&mut self, ui: &mut Ui) {
        let (t, lang) = (self.theme, self.lang);
        let id = Id::unique("ltreeview");
        let mut state = TreeViewState::<usize>::load(ui, id).unwrap_or_default();
        if let Some(i) = self.selected
            && !state.selected().contains(&i)
        {
            state.set_one_selected(i);
        }
        let order: Vec<(usize, Vec<usize>)> = self.order().into_iter().map(|i| (i, self.kids(i))).collect();
        let mut todo = vec![];
        let more = std::cell::RefCell::new(&mut todo);
        let node = |i: usize, dir: bool| {
            let e = &self.model.elements[i];
            let tint = if matches!(e.kind, Kind::Node | Kind::Container) { c(e.style.hue) } else { c(t.faint) };
            let base = if dir { NodeBuilder::dir(i) } else { NodeBuilder::leaf(i) };
            let more = &more;
            base.label(egui::RichText::new(&e.label).font(font(W::Regular, 12.5)))
                .icon(move |ui| {
                    ui.painter().text(ui.max_rect().center(), Align2::CENTER_CENTER, glyph(e.kind), font(W::Icon, 13.0), tint);
                })
                .context_menu(move |ui| {
                    ctl::menu_style(t)(ui.style_mut());
                    Self::element_menu(ui, &t, lang, i, &mut more.borrow_mut());
                })
        };
        let out = egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.visuals_mut().selection.bg_fill = c(t.accent_soft);
            ui.visuals_mut().widgets.inactive.weak_bg_fill = c(t.accent_soft);
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            let tree = TreeView::new(id).allow_multi_selection(true).allow_drag_and_drop(true).default_node_height(Some(ROW));
            tree.show_state(ui, &mut state, |b| {
                for (i, kids) in &order {
                    if self.model.elements[*i].kind == Kind::Container {
                        b.node(node(*i, true));
                        for k in kids {
                            b.node(node(*k, false));
                        }
                        b.close_dir();
                    } else {
                        b.node(node(*i, false));
                    }
                }
            })
        });
        for act in out.inner.1 {
            match act {
                Action::SetSelected(s) => self.selected = s.last().copied(),
                Action::Activate(s) => self.todo.extend(s.selected.first().map(|i| Do::Rename(*i))),
                Action::Move(m) => self.say(format!("command: move {:?} into {:?}", m.source, m.target)),
                _ => {}
            }
        }
        self.todo.extend(todo);
        state.store(ui, id);
    }
}
