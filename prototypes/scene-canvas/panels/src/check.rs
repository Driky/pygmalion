//! Drives the editor without a window, through the accessibility tree a screen reader would use.
use crate::{App, Dialog, Docking, Tree, lang, props::{Long, Way}};
use eframe::egui::{Event, ImeEvent, Key, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use std::collections::BTreeMap;

type Run = Harness<'static, App>;
const WAYS: [Way; 3] = [Way::Plain, Way::Taffy, Way::Flex];

fn start() -> Run {
    let mut h = Harness::builder().with_size(vec2(1600.0, 1000.0)).with_pixels_per_point(2.0).with_max_steps(40).with_accessibility_check(false).wgpu().build_eframe(|cc| {
        cc.egui_ctx.add_font_provider(std::sync::Arc::new(egui_system_font_provider::SystemFontProvider::new()));
        App::new(cc)
    });
    h.run_steps(6);
    h
}
struct Out(String);
impl Out {
    fn shot(&self, h: &mut Run, name: &str) {
        h.run_steps(20);
        let img = h.render().expect("a picture");
        img.save(format!("{}/{name}.png", self.0)).expect("saved");
    }
}
fn click(h: &mut Run, at: Pos2, button: PointerButton) {
    for pressed in [true, false] {
        h.event(Event::PointerMoved(at));
        h.event(Event::PointerButton { pos: at, button, pressed, modifiers: Modifiers::NONE });
        h.step();
    }
    h.run_steps(8);
}
fn press(h: &mut Run, m: Modifiers, k: Key) {
    h.key_press_modifiers(m, k);
    h.run_steps(4);
}

/// Every described widget by role and name, with its place.
fn places(h: &Run) -> BTreeMap<String, Rect> {
    let mut all = BTreeMap::new();
    for n in h.root().children_recursive() {
        let a = n.accesskit_node();
        let name = a.label().or(a.value()).unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let mut key = format!("{:?} {name}", a.role());
        while all.contains_key(&key) {
            key.push('+');
        }
        all.insert(key, n.rect());
    }
    all
}
/// How far anything still moves after the first frame that shows a change.
fn settle(h: &mut Run) -> (usize, f32) {
    let mut before = places(h);
    let (mut frames, mut far) = (0, 0.0f32);
    for k in 1..=10 {
        h.step();
        let now = places(h);
        let moved = now.iter().map(|(n, r)| before.get(n).map_or(0.0, |b| (b.min - r.min).abs().max_elem().max((b.max - r.max).abs().max_elem()))).fold(0.0, f32::max);
        let count = now.len() != before.len();
        if std::env::var("WHO").is_ok() {
            for (n, r) in &now {
                match before.get(n) {
                    Some(b) if (b.min - r.min).abs().max_elem() > 0.6 || (b.max - r.max).abs().max_elem() > 0.6 => println!("    late {k}: {n} {b:?} -> {r:?}"),
                    None => println!("    late {k}: new {n}"),
                    _ => {}
                }
            }
        }
        if moved > 0.6 || count {
            frames = k;
            far = far.max(moved);
        }
        before = now;
    }
    (frames, far)
}

/// `PART` picks one part, so that they can run side by side: pictures, timing, access, or fit with a language.
pub fn run(folder: &str) {
    std::fs::create_dir_all(folder).expect("a folder");
    let out = Out(folder.to_owned());
    let part = std::env::var("PART").unwrap_or_default();
    let on = |p: &str| part.is_empty() || part == p;
    for l in [lang::Lang::En, lang::Lang::De, lang::Lang::Fr, lang::Lang::Ja] {
        if on(&format!("fit-{l:?}")) {
            fit(&out, l);
        }
    }
    if on("pictures") {
        pictures(&out);
    }
    if on("drag") {
        drag(&out);
    }
    if on("floating") {
        floating(&out);
    }
    if on("clicks") {
        clicks();
    }
    if on("spoken") {
        spoken();
    }
    if on("timing") {
        timing();
    }
    if on("access") {
        access(&out);
    }
}

fn pictures(out: &Out) {
    let mut h = start();
    out.shot(&mut h, "editor");
    for way in WAYS {
        for l in [lang::Lang::De, lang::Lang::Ja] {
            h.state_mut().way = way;
            h.state_mut().lang = l;
            out.shot(&mut h, &format!("{way:?}-{l:?}").to_lowercase());
        }
    }
    h.state_mut().lang = lang::Lang::De;
    h.state_mut().way = Way::Plain;
    for long in [Long::Above, Long::Ellipsis] {
        h.state_mut().long = long;
        h.run_steps(4);
        h.get_by_role_and_label(eframe::egui::Role::Slider, "Fließgeschwindigkeit").focus();
        out.shot(&mut h, &format!("long-{long:?}").to_lowercase());
    }
    h.state_mut().long = Long::Above;
    h.state_mut().lang = lang::Lang::En;
    h.state_mut().docking = Docking::EguiTiles;
    h.state_mut().tree = Tree::Ltreeview;
    out.shot(&mut h, "tiles");
    h.state_mut().docking = Docking::EguiDock;
    h.state_mut().tree = Tree::Ours;
    h.run_steps(3);

    let font = h.query_all_by_role(eframe::egui::Role::ComboBox).next().expect("the font").rect().center();
    click(&mut h, font, PointerButton::Primary);
    out.shot(&mut h, "dropdown");
    h.event(Event::Text("ecl".into()));
    out.shot(&mut h, "dropdown-search");
    press(&mut h, Modifiers::NONE, Key::Enter);
    let colour = h.query_all_by_role(eframe::egui::Role::ColorWell).next().expect("the colour").rect().center();
    click(&mut h, colour, PointerButton::Primary);
    out.shot(&mut h, "colour");
    press(&mut h, Modifiers::NONE, Key::Escape);

    click(&mut h, pos2(90.0, 330.0), PointerButton::Secondary);
    for k in [Key::ArrowDown, Key::ArrowDown, Key::ArrowDown, Key::ArrowRight, Key::ArrowRight] {
        press(&mut h, Modifiers::NONE, k);
    }
    out.shot(&mut h, "menu");
    for _ in 0..3 {
        press(&mut h, Modifiers::NONE, Key::Escape);
    }
    h.state_mut().dialog = Some(Dialog::Export { name: "Order flow".into(), format: 0, quality: 0.8, looping: true });
    out.shot(&mut h, "dialog");
    h.state_mut().dialog = Some(Dialog::Delete(3));
    h.state_mut().lang = lang::Lang::De;
    out.shot(&mut h, "dialog-delete");
    h.state_mut().dialog = None;
    h.state_mut().lang = lang::Lang::En;
    let ctx = h.ctx.clone();
    h.state_mut().switch_theme(&ctx);
    out.shot(&mut h, "light");
}

/// The panel's own parts, measured from the panel's left edge, so that a panel that moves as a whole counts as still.
fn panel(h: &Run) -> (f32, BTreeMap<String, Rect>) {
    let left = h.get_by_label("Eigenschaften").rect().left();
    let own = places(h).into_iter().filter(|(k, r)| r.left() > left - 4.0 && r.top() > 100.0 && r.bottom() < 640.0 && !k.starts_with("TextRun")).map(|(k, r)| (k, r.translate(vec2(-left, 0.0))));
    (left, own.collect())
}

/// Controls of the right-hand panel that stick out of it, by how much at worst.
fn cut_off(h: &Run, right: f32) -> (f32, f32, String) {
    use eframe::egui::Role;
    let left = h.query_all_by_role(Role::Tab).map(|n| n.rect()).filter(|r| r.top() < 100.0).map(|r| r.left()).fold(0.0, f32::max);
    let first = h.query_all_by_role(Role::Tab).map(|n| n.rect()).filter(|r| r.top() < 100.0 && r.left() > 100.0).map(|r| r.left()).fold(left, f32::min);
    let mut worst = (right - first, 0.0f32, String::new());
    for role in [Role::Slider, Role::SpinButton, Role::ComboBox, Role::TextInput, Role::MultilineTextInput, Role::ColorWell, Role::RadioButton, Role::Switch, Role::CheckBox, Role::Button] {
        for n in h.query_all_by_role(role) {
            let r = n.rect();
            // Only the panel: under the top bar, above the Timeline.
            if r.left() > first - 14.0 && r.top() > 82.0 && r.top() < 620.0 && r.right() - right > worst.1 && r.width() > 0.0 {
                worst.1 = r.right() - right;
                worst.2 = format!("{role:?} {}", n.accesskit_node().label().unwrap_or_default());
            }
        }
    }
    worst
}
/// Drags the panel's edge as far as it goes, then shrinks the window, and looks for controls that are cut off.
fn fit(out: &Out, l: lang::Lang) {
    let mut bad = 0;
    for (tab, name) in [("Properties", "props"), ("Stock controls", "stock")] {
        {
            for long in [Long::Above, Long::Ellipsis] {
                let mut h = start();
                h.state_mut().lang = l;
                h.state_mut().long = long;
                h.run_steps(4);
                let title = l.tr(tab);
                let at = h.get_by_role_and_label(eframe::egui::Role::Tab, title).rect().center();
                click(&mut h, at, PointerButton::Primary);
                let edge = h.get_by_role_and_label(eframe::egui::Role::Tab, l.tr("Properties")).rect().left() - 7.0;
                let mut p = pos2(edge, 300.0);
                h.event(Event::PointerMoved(p));
                h.step();
                h.event(Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
                h.step();
                let mut worst = (0.0, 0.0f32, String::new());
                let mut least = f32::MAX;
                let mut look = |h: &Run, right: f32| {
                    let now = cut_off(h, right);
                    least = least.min(now.0);
                    if now.1 > worst.1 {
                        worst = now;
                    }
                };
                while p.x < 1590.0 {
                    p.x += 10.0;
                    h.event(Event::PointerMoved(p));
                    h.run_steps(2);
                    look(&h, 1600.0);
                }
                h.event(Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
                h.run_steps(4);
                if l == lang::Lang::De {
                    out.shot(&mut h, &format!("narrow-{name}-{long:?}").to_lowercase());
                }
                for w in [1400.0, 1200.0, 1000.0, 900.0] {
                    h.set_size(vec2(w, 1000.0));
                    h.run_steps(4);
                    look(&h, w);
                }
                if worst.1 > 0.5 {
                    bad += 1;
                    println!("{name} {l:?} {long:?}: {} is cut by {:.0} pt when the panel is {:.0} pt", worst.2, worst.1, worst.0);
                }
                if l == lang::Lang::De {
                    println!("{name} {l:?} {long:?}: narrowest {least:.0} pt");
                }
            }
        }
    }
    println!("{l:?}: {bad} of 4 cases cut something off");
}

fn carry(h: &mut Run, from: Pos2, to: Pos2, out: Option<(&Out, &str)>) {
    h.event(Event::PointerMoved(from));
    h.step();
    h.event(Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    for k in 1..=12 {
        h.event(Event::PointerMoved(from + (to - from) * (k as f32 / 12.0)));
        h.step();
    }
    if let Some((out, name)) = out {
        out.shot(h, name);
    }
    h.event(Event::PointerButton { pos: to, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(20);
}
/// What each control of the property panel hands to a screen reader, at rest and with the focus.
fn spoken() {
    let mut h = start();
    h.get_by_role_and_label(eframe::egui::Role::TextInput, "Name").focus();
    h.run_steps(3);
    for _ in 0..24 {
        if let Some(n) = h.root().children_recursive().find(|n| n.accesskit_node().is_focused()) {
            let a = n.accesskit_node();
            println!("{:?} | name {:?} | value {:?} | number {:?} ({:?} to {:?}) | toggled {:?} | selected {:?}", a.role(), a.label(), a.value(), a.numeric_value(), a.min_numeric_value(), a.max_numeric_value(), a.toggled(), a.is_selected());
        }
        press(&mut h, Modifiers::NONE, Key::Tab);
    }
}

/// Mouse first, then keys, as people work. Every control must listen to the keys after a click.
fn clicks() {
    use eframe::egui::Role;
    let name = |h: &Run| h.state().selected.map(|i| h.state().model.elements[i].label.clone()).unwrap_or_default();
    let egui_focus = |h: &Run| h.ctx.memory(|m| m.focused()).is_some();
    let mut h = start();
    let at = h.get_by_role_and_label(Role::TreeItem, "orders").rect().center();
    click(&mut h, at, PointerButton::Primary);
    print!("list: click {} (focus {} {})", name(&h), egui_focus(&h), focus(&h));
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    print!(", Down {}", name(&h));
    press(&mut h, Modifiers::NONE, Key::ArrowUp);
    println!(", Up {}", name(&h));
    press(&mut h, Modifiers::SHIFT, Key::F10);
    let playing = h.state().playing;
    press(&mut h, Modifiers::NONE, Key::Escape);
    press(&mut h, Modifiers::NONE, Key::Space);
    println!("Space after a click on the list: played {}", playing != h.state().playing);
    h.state_mut().playing = false;
    click(&mut h, at, PointerButton::Primary);
    press(&mut h, Modifiers::SHIFT, Key::F10);
    println!("list: Shift+F10 opens {} items", h.query_all_by_role(Role::MenuItem).count());
    press(&mut h, Modifiers::NONE, Key::Escape);
    click(&mut h, at, PointerButton::Primary);
    press(&mut h, Modifiers::NONE, Key::F2);
    println!("list: F2 opens a dialog {}", h.state().dialog.is_some());
    for role in [Role::Slider, Role::SpinButton] {
        let mut h = start();
        let at = h.get_by_role_and_label(role, "Radius").rect().center();
        click(&mut h, at, PointerButton::Primary);
        let was = number(&h, Role::Slider, "Radius");
        press(&mut h, Modifiers::NONE, Key::ArrowRight);
        press(&mut h, Modifiers::NONE, Key::ArrowUp);
        println!("{role:?}: click {was}, Right and Up {} (focus {})", number(&h, Role::Slider, "Radius"), focus(&h));
    }
    let mut h = start();
    let at = h.get_by_role_and_label(Role::ColorWell, "Colour").rect().center();
    click(&mut h, at, PointerButton::Primary);
    let at = h.get_by_role_and_label(Role::Slider, "Hue").rect().center();
    click(&mut h, at, PointerButton::Primary);
    let was = number(&h, Role::Slider, "Hue");
    press(&mut h, Modifiers::SHIFT, Key::ArrowRight);
    println!("Hue: click {was}, Shift+Right {} (focus {})", number(&h, Role::Slider, "Hue"), focus(&h));
    for (role, label) in [(Role::Switch, "Glow"), (Role::RadioButton, "Blue"), (Role::Button, "Loop"), (Role::Tab, "Stock controls"), (Role::ComboBox, "Font"), (Role::ColorWell, "Colour"), (Role::TextInput, "Name")] {
        let mut h = start();
        let at = h.get_by_role_and_label(role, label).rect().center();
        click(&mut h, at, PointerButton::Primary);
        println!("{role:?} {label}: click, focus {}", focus(&h));
    }
}

/// The setting for long labels, in a floating panel: where a long label and its control are.
fn floating(out: &Out) {
    use eframe::egui::Role;
    for l in [lang::Lang::En, lang::Lang::De] {
        let mut h = start();
        h.state_mut().lang = l;
        h.run_steps(4);
        let from = h.get_by_role_and_label(Role::Tab, l.tr("Properties")).rect().center();
        carry(&mut h, from, pos2(500.0, 100.0), None);
        for long in [Long::Above, Long::Ellipsis] {
            // Through the bar, as a person does it.
            let name = if long == Long::Above { "above" } else { "ellipsis" };
            let at = h.get_by_role_and_label(Role::Button, name).rect().center();
            click(&mut h, at, PointerButton::Primary);
            let row = l.tr("Corners");
            let label = h.query_all_by_role(Role::Label).find(|n| n.accesskit_node().label().or(n.accesskit_node().value()).as_deref() == Some(row)).map(|n| n.rect());
            println!("{l:?} {long:?}, set {:?}, floating {}: label {label:?}, slider {:?}", h.state().long, h.state().docks.find(crate::docks::Tab::Properties).is_some_and(|p| p.0), h.get_by_role_and_label(Role::Slider, row).rect());
            out.shot(&mut h, &format!("float-{l:?}-{long:?}").to_lowercase());
        }
    }
}

/// Panels dropped all over the window. Each must land somewhere with a tab to pick it up again.
fn drag(out: &Out) {
    use crate::docks::Tab;
    use eframe::egui::Role;
    let tab = |h: &Run, name: &str| h.query_all_by_role_and_label(Role::Tab, name).next().map(|n| n.rect());
    let (mut floats, mut docked, mut lost) = (0, 0, 0);
    let mut h = start();
    for (t, name) in [(Tab::Properties, "Properties"), (Tab::Elements, "Elements"), (Tab::Timeline, "Timeline"), (Tab::Log, "Event log")] {
        for x in 0..7 {
            for y in 0..5 {
                h.state_mut().docks = crate::docks::Docks::new();
                h.run_steps(3);
                // 760, 349 is the middle of the canvas, on the square for the same group.
                let to = pos2(100.0 + 220.0 * x as f32, 65.0 + 142.0 * y as f32);
                let from = tab(&h, name).expect("a tab").center();
                carry(&mut h, from, to, None);
                let places: Vec<_> = [t, Tab::Canvas].iter().map(|t| h.state().docks.find(*t)).collect();
                let stuck = places.iter().any(|p| p.as_ref().is_none_or(|(_, with, bar)| with.len() > 1 && !bar)) || tab(&h, name).is_none();
                if stuck {
                    lost += 1;
                    println!("{name} dropped at {to:?} is stuck: {places:?}");
                } else if places[0].as_ref().is_some_and(|p| p.0) {
                    floats += 1;
                } else {
                    docked += 1;
                }
            }
        }
    }
    println!("140 drops: {floats} float, {docked} docked, {lost} stuck");

    for (name, to) in [("middle", pos2(760.0, 349.0)), ("free", pos2(500.0, 150.0))] {
        let mut h = start();
        let from = tab(&h, "Properties").expect("the tab").center();
        carry(&mut h, from, to, Some((out, &format!("drag-{name}"))));
        out.shot(&mut h, &format!("drop-{name}"));
        if name == "free" {
            // Back into its group, then floating again and made small.
            let from = tab(&h, "Properties").expect("floating").center();
            let home = tab(&h, "Event log").expect("the group").center();
            carry(&mut h, from, home, None);
            println!("back home: {:?}", h.state().docks.find(Tab::Properties));
            let from = tab(&h, "Properties").expect("the tab").center();
            carry(&mut h, from, to, None);
            let corner = h.ctx.memory(|m| m.area_rect(eframe::egui::Id::unique(format!("window {:?}", egui_dock::SurfaceIndex(1))))).map(|r| r.max);
            println!("corner of the floating panel: {corner:?}");
            if let Some(corner) = corner {
                carry(&mut h, corner - vec2(1.0, 1.0), corner - vec2(150.0, 300.0), None);
                out.shot(&mut h, "small-float");
                println!("floating Properties, made as small as it goes: {:?}", h.ctx.memory(|m| m.area_rect(eframe::egui::Id::unique(format!("window {:?}", egui_dock::SurfaceIndex(1))))).map(|r| r.size()));
            }
            // The same without the pointer.
            for _ in 0..2 {
                h.get_by_role_and_label(Role::Tab, "Properties").focus();
                h.run_steps(3);
                press(&mut h, Modifiers::SHIFT, Key::F10);
                press(&mut h, Modifiers::NONE, Key::ArrowDown);
                let item = focus(&h);
                press(&mut h, Modifiers::NONE, Key::Enter);
                h.run_steps(5);
                println!("Shift+F10 on the tab, {item}, Enter: {:?}", h.state().docks.find(Tab::Properties));
            }
        } else {
            // The way back to the canvas, and the panel out again.
            let canvas = tab(&h, "Canvas").expect("the canvas has a tab").center();
            click(&mut h, canvas, PointerButton::Primary);
            out.shot(&mut h, "middle-canvas");
            let from = tab(&h, "Properties").expect("the tab").center();
            carry(&mut h, from, pos2(500.0, 150.0), None);
            println!("out of the canvas again: {:?}, canvas {:?}", h.state().docks.find(Tab::Properties), h.state().docks.find(Tab::Canvas));
        }
    }
}

fn timing() {
    println!("frames until nothing moves any more, and the largest late move in points");
    for (way, passes) in [(Way::Plain, 2), (Way::Taffy, 2), (Way::Taffy, 3), (Way::Flex, 2)] {
        for docking in [Docking::EguiDock, Docking::EguiTiles] {
            let mut h = start();
            h.ctx.options_mut(|o| o.max_passes = passes.try_into().expect("not zero"));
            h.state_mut().docking = docking;
            h.run_steps(5);
            let who = format!("{way:?}, {passes} passes at most, {}", if docking == Docking::EguiDock { "egui_dock" } else { "egui_tiles" });
            h.state_mut().way = way;
            h.step();
            println!("{who}: first shown {:?}", settle(&mut h));
            h.state_mut().lang = lang::Lang::De;
            h.step();
            println!("{who}: language changed {:?}", settle(&mut h));
            let other = h.state().model.find("dashboard");
            h.state_mut().selected = Some(other);
            h.step();
            println!("{who}: other Element {:?}", settle(&mut h));
            // The edge of the panel, dragged 8 points a frame.
            let (start_left, _) = panel(&h);
            let tab = h.get_by_label("Eigenschaften").rect();
            let mut at = pos2(tab.left() - 7.0, 300.0);
            // Finds the edge as a person does: by the cursor.
            for off in 0..40 {
                at.x = tab.left() + 6.0 - off as f32;
                h.event(Event::PointerMoved(at));
                h.run_steps(2);
                if h.output().platform_output.cursor_icon == eframe::egui::CursorIcon::ResizeHorizontal || h.output().platform_output.cursor_icon == eframe::egui::CursorIcon::ResizeColumn {
                    break;
                }
            }
            h.event(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
            h.step();
            let (mut edge_late, mut late, mut far, mut went) = (0, 0, 0.0f32, 0.0f32);
            for k in 0..14 {
                // Out and back in, since growing and shrinking are different work.
                at.x += if k < 7 { -8.0 } else { 8.0 };
                let was = panel(&h).0;
                h.event(Event::PointerMoved(at));
                h.step();
                let mut lag = 0;
                while (panel(&h).0 - was).abs() < 0.5 && lag < 4 {
                    h.step();
                    lag += 1;
                }
                edge_late = edge_late.max(lag);
                went = went.max((panel(&h).0 - start_left).abs());
                let mut before = panel(&h).1;
                for f in 1..=4 {
                    h.step();
                    let now = panel(&h).1;
                    let moved = now.iter().filter_map(|(n, r)| before.get(n).map(|b| (b.min - r.min).abs().max_elem().max((b.max - r.max).abs().max_elem()))).fold(0.0, f32::max);
                    if moved > 0.6 {
                        late = late.max(f);
                        far = far.max(moved);
                    }
                    before = now;
                }
            }
            println!("{who}: edge dragged by up to {went:.0} pt, edge follows {edge_late} frames late, contents then settle {late} frames late by {far:.0} pt");
        }
    }
}

fn focus(h: &Run) -> String {
    match h.root().children_recursive().find(|n| n.accesskit_node().is_focused()) {
        Some(n) => {
            let a = n.accesskit_node();
            format!("{:?} \"{}\"", a.role(), a.label().or(a.value()).unwrap_or_default())
        }
        None => "nothing".into(),
    }
}
fn number(h: &Run, role: eframe::egui::Role, name: &str) -> f64 {
    let n = h.get_by_role_and_label(role, name);
    n.accesskit_node().numeric_value().unwrap_or(f64::NAN)
}
/// Every kind of thing a screen reader would meet, how often, and those without a name.
fn audit(h: &Run, what: &str) {
    let mut by: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for n in h.root().children_recursive() {
        let a = n.accesskit_node();
        let e = by.entry(format!("{:?}", a.role())).or_default();
        e.0 += 1;
        if a.label().or(a.value()).unwrap_or_default().is_empty() {
            e.1 += 1;
        }
    }
    let line: Vec<_> = by.iter().filter(|(r, _)| !matches!(r.as_str(), "GenericContainer" | "TextRun" | "Label")).map(|(r, (all, bare))| if *bare > 0 { format!("{r} {all} ({bare} without a name)") } else { format!("{r} {all}") }).collect();
    println!("{what}: {}", line.join(", "));
}

fn access(out: &Out) {
    use eframe::egui::Role;
    println!("\n== What a screen reader meets");
    let mut h = start();
    audit(&h, "egui_dock and our list");
    h.state_mut().tree = Tree::Ltreeview;
    h.run_steps(4);
    audit(&h, "egui_dock and egui_ltreeview");
    h.state_mut().docking = Docking::EguiTiles;
    h.state_mut().tree = Tree::Ours;
    h.run_steps(4);
    audit(&h, "egui_tiles and our list");

    println!("\n== Tab, from the start");
    for docking in [Docking::EguiDock, Docking::EguiTiles] {
        let mut h = start();
        h.state_mut().docking = docking;
        h.run_steps(4);
        let mut stops = vec![];
        for _ in 0..70 {
            press(&mut h, Modifiers::NONE, Key::Tab);
            stops.push(focus(&h));
        }
        println!("{}: {}", if docking == Docking::EguiDock { "egui_dock" } else { "egui_tiles" }, stops.join(" > "));
    }

    println!("\n== Keys");
    let mut h = start();
    h.get_by_role_and_label(Role::Slider, "Radius").focus();
    h.run_steps(3);
    let was = number(&h, Role::Slider, "Radius");
    press(&mut h, Modifiers::NONE, Key::ArrowRight);
    press(&mut h, Modifiers::NONE, Key::ArrowRight);
    let two = number(&h, Role::Slider, "Radius");
    press(&mut h, Modifiers::NONE, Key::Home);
    println!("slider: {was} > two steps {two} > Home {} (focus {})", number(&h, Role::Slider, "Radius"), focus(&h));
    let n = h.get_by_role_and_label(Role::Slider, "Radius");
    n.click_accesskit();
    h.run_steps(2);

    h.get_by_role(Role::Tree).focus();
    h.run_steps(3);
    let name = |h: &Run| h.state().selected.map(|i| h.state().model.elements[i].label.clone()).unwrap_or_default();
    let a = name(&h);
    press(&mut h, Modifiers::NONE, Key::ArrowUp);
    println!("list: {a} > up {}", name(&h));
    press(&mut h, Modifiers::SHIFT, Key::F10);
    audit(&h, "list, Shift+F10");
    for k in [Key::ArrowDown, Key::ArrowDown, Key::ArrowDown, Key::ArrowRight, Key::ArrowRight] {
        press(&mut h, Modifiers::NONE, k);
        print!(" {k:?}: {};", focus(&h));
    }
    println!();
    out.shot(&mut h, "menu-by-key");
    press(&mut h, Modifiers::NONE, Key::Enter);
    println!("Enter: log says \"{}\", focus {}, still selected {}", h.state().log.iter().find(|l| !l.starts_with("key")).cloned().unwrap_or_default(), focus(&h), name(&h));
    press(&mut h, Modifiers::SHIFT, Key::F10);
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::Escape);
    println!("menu, Escape: focus {}, menu items left {}", focus(&h), h.query_all_by_role(Role::MenuItem).count());

    press(&mut h, Modifiers::NONE, Key::Delete);
    print!("dialog: focus {}", focus(&h));
    for _ in 0..4 {
        press(&mut h, Modifiers::NONE, Key::Tab);
        print!(" > {}", focus(&h));
    }
    press(&mut h, Modifiers::NONE, Key::Escape);
    println!("; Escape: open {}, focus {}", h.state().dialog.is_some(), focus(&h));

    // A dropdown inside a dialog, closed with Escape: only the dropdown should go.
    h.state_mut().dialog = Some(Dialog::Export { name: "Order flow".into(), format: 0, quality: 0.8, looping: true });
    h.run_steps(4);
    h.get_by_role_and_label(Role::ComboBox, "Format").focus();
    h.run_steps(2);
    press(&mut h, Modifiers::NONE, Key::Enter);
    out.shot(&mut h, "dialog-dropdown");
    let open = h.query_all_by_role(Role::ListBoxOption).count();
    print!("dropdown in the dialog: {open} options, focus {}", focus(&h));
    press(&mut h, Modifiers::NONE, Key::Escape);
    print!("; Escape: options {}, dialog open {}, focus {}", h.query_all_by_role(Role::ListBoxOption).count(), h.state().dialog.is_some(), focus(&h));
    press(&mut h, Modifiers::NONE, Key::Escape);
    println!("; Escape again: dialog open {}", h.state().dialog.is_some());

    let mut h = start();
    h.get_by_role_and_label(Role::ComboBox, "Font").focus();
    h.run_steps(2);
    press(&mut h, Modifiers::NONE, Key::Space);
    print!("searchable dropdown: focus {}", focus(&h));
    h.event(Event::Text("ecl".into()));
    h.run_steps(3);
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    press(&mut h, Modifiers::NONE, Key::Enter);
    println!("; typed ecl, Down, Enter: {:?}, focus {}", h.get_by_role_and_label(Role::ComboBox, "Font").accesskit_node().value(), focus(&h));

    h.get_by_role_and_label(Role::ColorWell, "Colour").focus();
    h.run_steps(2);
    press(&mut h, Modifiers::NONE, Key::Enter);
    print!("colour: focus {}", focus(&h));
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    for _ in 0..8 {
        press(&mut h, Modifiers::NONE, Key::Tab);
        print!(" > {}", focus(&h));
    }
    press(&mut h, Modifiers::NONE, Key::Escape);
    println!("; Escape: focus {}", focus(&h));

    let mut h = start();
    h.get_by_role_and_label(Role::Slider, "Flow").focus();
    h.run_steps(3);
    for _ in 0..2 {
        press(&mut h, Modifiers::NONE, Key::Tab);
    }
    h.run_steps(30);
    println!("Tab to Notes, below the edge: focus {}, at {:?}", focus(&h), h.get_by_role(Role::MultilineTextInput).rect());
    out.shot(&mut h, "tab-notes");

    println!("\n== Accents and input methods, as egui receives them");
    let notes = |h: &Run| h.get_by_role(Role::MultilineTextInput).accesskit_node().value().unwrap_or_default();
    h.get_by_role(Role::MultilineTextInput).focus();
    h.run_steps(3);
    press(&mut h, Modifiers::COMMAND, Key::A);
    let pre = |s: &str| Event::Ime(ImeEvent::Preedit { text: s.into(), active_range_chars: None });
    for s in ["に", "にほ", "にほんご", "日本語"] {
        h.event(pre(s));
        h.run_steps(2);
    }
    println!("composing: {:?}", notes(&h));
    out.shot(&mut h, "ime");
    h.event(pre(""));
    h.event(Event::Ime(ImeEvent::Commit("日本語".into())));
    h.run_steps(2);
    println!("committed: {:?}", notes(&h));
    h.event(pre("´"));
    h.run_steps(2);
    h.event(pre(""));
    h.event(Event::Ime(ImeEvent::Commit("é".into())));
    h.event(Event::Text(" e\u{301} 👩‍💻".into()));
    h.run_steps(2);
    println!("dead key, combining accent, emoji: {:?}", notes(&h));
    out.shot(&mut h, "accents");
    press(&mut h, Modifiers::NONE, Key::Backspace);
    println!("Backspace over the joined emoji: {:?}", notes(&h));
    press(&mut h, Modifiers::COMMAND, Key::Z);
    println!("undo: {:?}", notes(&h));
}
