//! The panels, held by one of the two docking add-ons.
use crate::kit::{W, a, c, font};
use crate::{App, Docking, Tree as ListKind};
use crate::{controls as ctl, icons, props};
use std::collections::HashMap;
use eframe::egui::{self, Color32, CornerRadius, Id, Margin, RichText, Pos2, Stroke, Ui, Vec2, WidgetText, vec2};
use egui_dock::{DockArea, DockState, Node, NodeIndex, Split, TabInsert, TabViewer};
use egui_tiles::{Behavior, SimplificationOptions, TabState, TileId, Tiles, UiResponse};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tab {
    Elements,
    Canvas,
    Properties,
    Timeline,
    Stock,
    Log,
}
impl Tab {
    pub fn name(self) -> &'static str {
        match self {
            Tab::Elements => "Elements",
            Tab::Canvas => "Canvas",
            Tab::Properties => "Properties",
            Tab::Timeline => "Timeline",
            Tab::Stock => "Stock controls",
            Tab::Log => "Event log",
        }
    }
    /// The least room this panel works in, without its tab.
    fn least(self) -> Vec2 {
        match self {
            Tab::Elements => vec2(160.0, 120.0),
            Tab::Canvas => vec2(240.0, 160.0),
            Tab::Properties | Tab::Stock => vec2(props::LEAST, 160.0),
            Tab::Timeline => vec2(480.0, 160.0),
            Tab::Log => vec2(200.0, 80.0),
        }
    }
}

const TAB_BAR: f32 = 34.0;

/// The least room for a node and all it holds. A group needs as much as its largest tab, so that changing tabs
/// moves nothing.
fn least(tree: &egui_dock::Tree<Tab>, at: NodeIndex) -> Vec2 {
    match &tree[at] {
        Node::Empty => Vec2::ZERO,
        Node::Leaf(leaf) => leaf.tabs().iter().fold(Vec2::ZERO, |m, t| m.max(t.least())) + vec2(0.0, TAB_BAR),
        Node::Horizontal(_) => {
            let (a, b) = (least(tree, at.left()), least(tree, at.right()));
            vec2(a.x + b.x, a.y.max(b.y))
        }
        Node::Vertical(_) => {
            let (a, b) = (least(tree, at.left()), least(tree, at.right()));
            vec2(a.x.max(b.x), a.y + b.y)
        }
    }
}
/// egui_dock has one least size for all panels and both directions, and only while an edge is dragged. This runs
/// before the panels are drawn, so it also holds when the window shrinks, a panel is docked, or an edge is
/// double-clicked. Without room for both sides, they share what there is.
fn hold(tree: &mut egui_dock::Tree<Tab>, at: NodeIndex, room: Vec2) {
    let wide = matches!(tree[at], Node::Horizontal(_));
    let (a, b) = match &tree[at] {
        Node::Horizontal(_) => (least(tree, at.left()).x, least(tree, at.right()).x),
        Node::Vertical(_) => (least(tree, at.left()).y, least(tree, at.right()).y),
        _ => return,
    };
    let all = if wide { room.x } else { room.y }.max(1.0);
    let (Node::Horizontal(split) | Node::Vertical(split)) = &mut tree[at] else { return };
    split.fraction = if a + b <= all { split.fraction.clamp(a / all, 1.0 - b / all) } else { a / (a + b) };
    let f = split.fraction;
    let part = |f: f32| if wide { vec2(room.x * f, room.y) } else { vec2(room.x, room.y * f) };
    hold(tree, at.left(), part(f));
    hold(tree, at.right(), part(1.0 - f));
}

pub struct Docks {
    dock: Option<DockState<Tab>>,
    tiles: Option<egui_tiles::Tree<Tab>>,
    /// The tab that was pressed last, and where.
    pressed: Option<(Tab, Pos2)>,
    /// The size each panel had when last drawn, and whether it was floating.
    sizes: HashMap<Tab, (Vec2, bool)>,
    /// Lets the tab bar of a lone canvas be hidden.
    canvas: TileId,
}
impl Docks {
    pub fn new() -> Self {
        let mut dock = DockState::new(vec![Tab::Canvas]);
        let main = dock.main_surface_mut();
        let [top, _] = main.split_below(NodeIndex::root(), 0.66, vec![Tab::Timeline]);
        let [middle, _] = main.split_left(top, 0.14, vec![Tab::Elements]);
        let [canvas, _] = main.split_right(middle, 0.78, vec![Tab::Properties, Tab::Stock, Tab::Log]);
        main.leaf_mut(canvas).expect("the canvas").tab_bar_hidden = true;

        let mut tiles = Tiles::default();
        let mut single = |t: Tab| {
            let id = tiles.insert_pane(t);
            tiles.insert_tab_tile(vec![id])
        };
        let (elements, canvas, lane) = (single(Tab::Elements), single(Tab::Canvas), single(Tab::Timeline));
        let pane = tiles.find_pane(&Tab::Canvas).expect("the canvas");
        let side = [Tab::Properties, Tab::Stock, Tab::Log].map(|t| tiles.insert_pane(t));
        let side = tiles.insert_tab_tile(side.into());
        let mut row = egui_tiles::Linear::new(egui_tiles::LinearDir::Horizontal, vec![elements, canvas, side]);
        for (id, share) in [(elements, 0.14), (canvas, 0.67), (side, 0.19)] {
            row.shares.set_share(id, share);
        }
        let row = tiles.insert_container(row);
        let mut all = egui_tiles::Linear::new(egui_tiles::LinearDir::Vertical, vec![row, lane]);
        all.shares.set_share(row, 0.66);
        all.shares.set_share(lane, 0.34);
        let root = tiles.insert_container(all);
        Self { dock: Some(dock), pressed: None, sizes: HashMap::new(), tiles: Some(egui_tiles::Tree::new(Id::unique("tiles"), root, tiles)), canvas: pane }
    }
}

#[cfg(feature = "check")]
impl Docks {
    /// Where a panel is: whether it floats, which panels share its group, and whether that group has a tab bar.
    pub fn find(&self, tab: Tab) -> Option<(bool, Vec<Tab>, bool)> {
        let dock = self.dock.as_ref()?;
        dock.iter_surfaces_indexed().find_map(|(at, surface)| {
            surface.iter_nodes().filter_map(|n| n.get_leaf()).find(|l| l.tabs().contains(&tab)).map(|l| (!at.is_main(), l.tabs().to_vec(), !l.tab_bar_hidden))
        })
    }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    match app.docking {
        Docking::EguiDock => {
            let mut dock = app.docks.dock.take().expect("the docks");
            let style = dock_style(app, ui);
            // A floating panel looks as it does when docked, with no margin around it.
            ui.spacing_mut().window_margin = Margin::ZERO;
            hold(dock.main_surface_mut(), NodeIndex::root(), ui.available_size());
            // The canvas needs no tab while it is alone. With company, no tab bar means no way back to it.
            for (_, node) in dock.iter_all_nodes_mut() {
                if let Node::Leaf(leaf) = node {
                    leaf.tab_bar_hidden = leaf.tabs() == [Tab::Canvas];
                }
            }
            for at in dock.iter_surfaces_indexed().filter(|(at, s)| !at.is_main() && s.iter_nodes().count() > 0).map(|(at, _)| at).collect::<Vec<_>>() {
                let least = least(&dock[at], NodeIndex::root()) + Vec2::splat(2.0 * ui.visuals().window_stroke.width);
                let now = ui.ctx().memory(|m| m.area_rect(Id::unique(format!("window {at:?}")))).map(|r| r.size());
                hold(&mut dock[at], NodeIndex::root(), now.unwrap_or(least));
                // While the pointer pulls at an edge, a set size would end the pull.
                if let (Some(now), false, Some(window)) = (now, ui.input(|i| i.pointer.any_down()), dock.get_window_state_mut(at))
                    && (now.x < least.x || now.y < least.y)
                {
                    window.set_size(now.max(least));
                    ui.ctx().request_repaint();
                }
            }
            // Forgotten before the tabs are drawn, or the next drag of anything else would carry this panel.
            if ui.input(|i| i.pointer.primary_pressed() || !i.pointer.primary_down()) {
                app.docks.pressed = None;
            }
            let carried = carried(app, ui);
            let mut host = Host { app, carried, floating: dock.iter_surfaces_indexed().filter(|(at, _)| !at.is_main()).flat_map(|(_, s)| s.iter_nodes().filter_map(|n| n.get_leaf()).flat_map(|l| l.tabs().to_vec()).collect::<Vec<_>>()).collect(), switch: None };
            DockArea::new(&mut dock)
                .style(style)
                .show_close_buttons(false)
                .show_leaf_close_all_buttons(false)
                .show_leaf_collapse_buttons(false)
                .hidable_tab_bars(true)
                .tab_context_menus(false)
                .show_inside(ui, &mut host);
            let (app, switch) = (host.app, host.switch);
            if let Some((tab, at)) = switch {
                float_or_dock(&mut dock, tab, at, app.docks.sizes.get(&tab).map_or(vec2(300.0, 400.0), |s| s.0));
            }
            app.docks.dock = Some(dock);
            if let Some(tab) = carried {
                carry(app, ui, tab);
            }
        }
        Docking::EguiTiles => {
            let mut tiles = app.docks.tiles.take().expect("the tiles");
            tiles.ui(&mut Host { app, carried: None, floating: vec![], switch: None }, ui);
            app.docks.tiles = Some(tiles);
        }
    }
}

/// The panel that is on its way with the pointer. egui_dock keeps this to itself.
fn carried(app: &App, ui: &Ui) -> Option<Tab> {
    let (tab, from) = app.docks.pressed?;
    // Within the row of tabs, a pull only changes their order.
    ui.input(|i| i.pointer.primary_down() && i.pointer.latest_pos().is_some_and(|p| (p.y - from.y).abs() > TAB_BAR * 0.7 || (p.x - from.x).abs() > 160.0)).then_some(tab)
}
/// egui_dock moves a thin outline and leaves the panel where it was. This shows the panel itself under the
/// pointer, where and as large as it would float if let go there. The drop targets are drawn above it.
fn carry(app: &mut App, ui: &Ui, tab: Tab) {
    let Some(at) = ui.input(|i| i.pointer.latest_pos()) else { return };
    let (size, floating) = app.docks.sizes.get(&tab).copied().unwrap_or((vec2(300.0, 400.0), true));
    // As egui_dock does with a panel that starts to float.
    let size = if floating { size } else { (size * 0.8).max(tab.least()) };
    let t = app.theme;
    egui::Area::new(Id::unique("carried panel")).order(egui::Order::Middle).fixed_pos(at).constrain(false).interactable(false).show(ui.ctx(), |ui| {
        ui.ctx().move_to_top(ui.layer_id());
        ui.set_opacity(0.8);
        let rect = egui::Rect::from_min_size(at, size);
        ui.set_clip_rect(rect.expand(24.0));
        ui.painter().add(ui.visuals().window_shadow.as_shape(rect, 8));
        ui.painter().rect_filled(rect, 8.0, c(t.panel));
        ui.painter().text(rect.min + vec2(16.0, TAB_BAR / 2.0), egui::Align2::LEFT_CENTER, app.tr(tab.name()), font(W::Medium, 12.0), c(t.ink));
        let body = egui::Rect::from_min_max(rect.min + vec2(0.0, TAB_BAR), rect.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
            ui.set_clip_rect(body);
            // Nothing in it reacts, but it is not greyed out.
            ui.visuals_mut().disabled_alpha = 1.0;
            ui.disable();
            Host { app, carried: None, floating: vec![], switch: None }.body(ui, tab);
        });
        ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.5, c(t.accent)), egui::StrokeKind::Inside);
    });
    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
}
/// Makes a docked panel float, or docks a floating one with the other panels, away from the canvas.
fn float_or_dock(dock: &mut DockState<Tab>, tab: Tab, at: Pos2, size: Vec2) {
    let Some(from) = dock.find_tab(&tab) else { return };
    if from.surface.is_main() {
        dock.detach_tab(from, egui::Rect::from_min_size(at, size));
        return;
    }
    let home = [Tab::Properties, Tab::Stock, Tab::Log, Tab::Elements, Tab::Timeline, Tab::Canvas].iter().filter(|t| **t != tab).find_map(|t| dock.find_tab(t).filter(|p| p.surface.is_main()));
    if let Some(home) = home {
        let to = if dock[home.node_path()].tabs().is_some_and(|t| t.contains(&Tab::Canvas)) { TabInsert::Split(Split::Right) } else { TabInsert::Append };
        dock.move_tab(from, (home.node_path(), to));
    }
}

struct Host<'a> {
    app: &'a mut App,
    /// Left out where it was, since it is drawn under the pointer.
    carried: Option<Tab>,
    floating: Vec<Tab>,
    /// The tab whose menu asked for it to float or dock, and where.
    switch: Option<(Tab, Pos2)>,
}

impl Host<'_> {
    fn title(&self, tab: Tab) -> RichText {
        RichText::new(self.app.tr(tab.name())).font(font(W::Medium, 12.0))
    }
    fn body(&mut self, ui: &mut Ui, tab: Tab) {
        if tab != Tab::Canvas {
            ui.painter().rect_filled(ui.max_rect(), 0.0, c(self.app.theme.panel));
        }
        match tab {
            Tab::Canvas => self.app.canvas(ui),
            Tab::Elements if self.app.tree == ListKind::Ours => self.app.our_list(ui),
            Tab::Elements => self.app.ltreeview(ui),
            Tab::Properties => self.app.properties(ui),
            Tab::Timeline => {
                let rect = ui.max_rect();
                ui.set_clip_rect(rect.intersect(ui.clip_rect()));
                self.app.timeline(ui, rect);
            }
            Tab::Stock => self.app.stock_panel(ui),
            Tab::Log => self.app.log_panel(ui),
        }
    }
}

impl TabViewer for Host<'_> {
    type Tab = Tab;
    fn id(&mut self, tab: &mut Tab) -> Id {
        Id::unique(tab.name())
    }
    fn title(&mut self, tab: &mut Tab) -> WidgetText {
        Host::title(self, *tab).into()
    }
    fn ui(&mut self, ui: &mut Ui, tab: &mut Tab) {
        self.app.docks.sizes.insert(*tab, (ui.max_rect().size() + vec2(0.0, TAB_BAR), self.floating.contains(tab)));
        if self.carried != Some(*tab) {
            self.body(ui, *tab);
        }
    }
    fn on_tab_button(&mut self, tab: &mut Tab, r: &egui::Response) {
        // The response of a tab that is being dragged is another one, so the press is what tells.
        if r.is_pointer_button_down_on() && r.ctx.input(|i| i.pointer.primary_pressed()) {
            self.app.docks.pressed = r.interact_pointer_pos().map(|p| (*tab, p));
        }
        let (t, at) = (self.app.theme, r.rect.left_bottom());
        let (glyph, words) = if self.floating.contains(tab) { (icons::BACK, "Dock") } else { (icons::FRONT, "Float") };
        ctl::context(r, &t, at, false, |ui| {
            if ctl::item(ui, &t, glyph, self.app.tr(words), "", c(t.ink)) {
                self.switch = Some((*tab, at + vec2(-260.0, 24.0)));
            }
        });
    }
    fn is_closeable(&self, _: &Tab) -> bool {
        false
    }
    fn scroll_bars(&self, _: &Tab) -> [bool; 2] {
        [false, false]
    }
    fn allowed_in_windows(&self, tab: &mut Tab) -> bool {
        *tab != Tab::Canvas
    }
}

fn dock_style(app: &App, ui: &Ui) -> egui_dock::Style {
    let t = &app.theme;
    let mut s = egui_dock::Style::from_egui(ui.style());
    s.main_surface_border_stroke = Stroke::NONE;
    s.separator.width = 1.0;
    s.separator.extra_interact_width = 6.0;
    s.separator.color_idle = c(t.line);
    s.separator.color_hovered = c(t.accent);
    s.separator.color_dragged = c(t.accent);
    s.buttons.show_tab_bar_size = 0.0;
    s.tab_bar.bg_fill = c(t.panel);
    s.separator.extra = 40.0;
    s.tab_bar.height = TAB_BAR;
    s.tab_bar.show_scroll_bar_on_overflow = false;
    s.tab_bar.hline_color = c(t.line);
    s.tab_bar.corner_radius = CornerRadius::ZERO;
    s.tab_bar.inner_margin = Margin::symmetric(6, 0);
    s.tab.hline_below_active_tab_name = true;
    s.tab.tab_body.inner_margin = Margin::ZERO;
    s.tab.tab_body.stroke = Stroke::NONE;
    s.tab.tab_body.corner_radius = CornerRadius::ZERO;
    s.tab.tab_body.bg_fill = c(t.panel);
    let plain = |ink: Color32| egui_dock::TabInteractionStyle { outline_color: Color32::TRANSPARENT, corner_radius: CornerRadius::ZERO, bg_fill: Color32::TRANSPARENT, text_color: ink };
    let ringed = |ink: Color32| egui_dock::TabInteractionStyle { outline_color: c(t.accent), corner_radius: CornerRadius::same(5), ..plain(ink) };
    s.tab.active = plain(c(t.ink));
    s.tab.focused = plain(c(t.ink));
    s.tab.inactive = plain(c(t.faint));
    s.tab.hovered = plain(c(t.ink));
    s.tab.active_with_kb_focus = ringed(c(t.ink));
    s.tab.focused_with_kb_focus = ringed(c(t.ink));
    s.tab.inactive_with_kb_focus = ringed(c(t.soft));
    s.overlay.selection_color = a(t.accent, 0.35);
    s
}

impl Behavior<Tab> for Host<'_> {
    fn pane_ui(&mut self, ui: &mut Ui, _: TileId, tab: &mut Tab) -> UiResponse {
        self.body(ui, *tab);
        UiResponse::None
    }
    fn tab_title_for_pane(&mut self, tab: &Tab) -> WidgetText {
        Host::title(self, *tab).into()
    }
    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions { all_panes_must_have_tabs: true, ..Default::default() }
    }
    fn is_tab_bar_visible(&self, _: TileId, tabs: &egui_tiles::Tabs) -> bool {
        tabs.children != [self.app.docks.canvas]
    }
    fn tab_bar_height(&self, _: &egui::Style) -> f32 {
        34.0
    }
    fn gap_width(&self, _: &egui::Style) -> f32 {
        1.0
    }
    fn min_size(&self) -> f32 {
        120.0
    }
    fn tab_bar_color(&self, _: &egui::Visuals) -> Color32 {
        c(self.app.theme.panel)
    }
    fn tab_bg_color(&self, _: &egui::Visuals, _: &Tiles<Tab>, _: TileId, _: &TabState) -> Color32 {
        c(self.app.theme.panel)
    }
    fn tab_outline_stroke(&self, _: &egui::Visuals, _: &Tiles<Tab>, _: TileId, _: &TabState) -> Stroke {
        Stroke::NONE
    }
    fn tab_bar_hline_stroke(&self, _: &egui::Visuals) -> Stroke {
        Stroke::new(1.0, c(self.app.theme.line))
    }
    fn tab_text_color(&self, _: &egui::Visuals, _: &Tiles<Tab>, _: TileId, s: &TabState) -> Color32 {
        if s.active { c(self.app.theme.ink) } else { c(self.app.theme.faint) }
    }
    fn tab_title_spacing(&self, _: &egui::Visuals) -> f32 {
        12.0
    }
    fn resize_stroke(&self, _: &Ui, _: Id, s: egui::HighlightState) -> Stroke {
        let idle = matches!(s, egui::HighlightState::Idle);
        Stroke::new(if idle { 1.0 } else { 2.0 }, if idle { c(self.app.theme.line) } else { c(self.app.theme.accent) })
    }
    fn drag_preview_stroke(&self, _: &egui::Visuals) -> Stroke {
        Stroke::new(1.0, c(self.app.theme.accent))
    }
    fn drag_preview_color(&self, _: &egui::Visuals) -> Color32 {
        a(self.app.theme.accent, 0.35)
    }
}
