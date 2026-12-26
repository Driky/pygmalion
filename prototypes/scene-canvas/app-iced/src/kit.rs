//! Iced's own widgets, styled to the shared design. Layout is Iced's too: nothing here has a position.
use crate::Message;
use iced::advanced::text::{Paragraph as _, Text as Shaped};
use iced::font::Weight;
use iced::widget::canvas::{self, Frame};
use iced::widget::{Element, Text, Widget, button, container, row, rule, slider, space, text, text_input, toggler, tooltip};
use iced::{Background, Border, Center, Color, Fill, Font, Point, Rectangle, Shadow, Size, Vector, alignment, border, mouse};
use scene::theme::{Rgb, Theme};
use std::time::Duration;

pub type El<'a> = Element<'a, Message>;

pub fn c(v: Rgb) -> Color {
    Color::from_rgb8(v[0], v[1], v[2])
}
pub fn a(v: Rgb, alpha: f32) -> Color {
    Color { a: alpha, ..c(v) }
}
pub fn mix(x: Rgb, y: Rgb, k: f32) -> Rgb {
    std::array::from_fn(|i| (x[i] as f32 + (y[i] as f32 - x[i] as f32) * k) as u8)
}

pub const REGULAR: Font = Font::new("Inter");
pub const MEDIUM: Font = Font::new("Inter").weight(Weight::Medium);
pub const SEMI: Font = Font::new("Inter").weight(Weight::Semibold);
pub const ICON: Font = Font::new("lucide");

pub fn label<'a>(s: impl text::IntoFragment<'a>, font: Font, size: f32, color: Color) -> Text<'a> {
    text(s).font(font).size(size).color(color).wrapping(text::Wrapping::None)
}
pub fn icon<'a>(g: char, size: f32, color: Color) -> Text<'a> {
    label(g.to_string(), ICON, size, color).line_height(1.0)
}

/// Digits in cells of equal width: Iced cannot switch on Inter's tabular figures either.
pub fn digits<'a>(s: &str, size: f32, color: Color) -> El<'a> {
    row(s.chars().map(|ch| {
        let w = if ch.is_ascii_digit() { size * 0.64 } else { size * 0.30 };
        container(label(ch.to_string(), MEDIUM, size, color)).center_x(w).boxed()
    }))
    .boxed()
}

pub fn fill(color: Color) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| color.into()
}
pub fn hline<'a>(t: &Theme) -> El<'a> {
    line(rule::horizontal(1), t)
}
pub fn vline<'a>(t: &Theme) -> El<'a> {
    line(rule::vertical(1), t)
}
fn line<'a>(r: iced::widget::Rule<'a>, t: &Theme) -> El<'a> {
    let color = c(t.line);
    r.style(move |_| rule::Style { color, radius: 0.0.into(), fill_mode: rule::FillMode::Full, snap: true }).boxed()
}

pub fn flat(bg: Option<Color>, radius: f32) -> button::Style {
    button::Style { background: bg.map(Background::Color), border: border::rounded(radius), ..Default::default() }
}

pub fn icon_button<'a>(t: &Theme, g: char, on: bool, name: &'a str, side: f32, message: Message) -> El<'a> {
    let t = *t;
    let ink = if on { if t.dark { Color::WHITE } else { c(t.accent) } } else { c(t.soft) };
    let b = button(container(icon(g, 16.0, ink)).center(Fill)).width(side).height(side).padding(0).on_press(message).style(move |_, s| {
        let hot = matches!(s, button::Status::Hovered | button::Status::Pressed);
        flat(if on { Some(c(t.accent_soft)) } else { hot.then(|| c(t.hover)) }, 6.0)
    });
    let tip = container(label(name, REGULAR, 12.0, c(t.ink))).padding([5, 9]).style(move |_| {
        container::Style::default().background(c(t.panel)).border(border::rounded(7).color(c(t.line)).width(1)).shadow(Shadow {
            color: Color { a: if t.dark { 0.35 } else { 0.13 }, ..Color::BLACK },
            offset: Vector::new(0.0, 4.0),
            blur_radius: 14.0,
        })
    });
    tooltip(b, tip).gap(6).delay(Duration::from_millis(350)).position(tooltip::Position::Bottom).boxed()
}

pub fn primary<'a>(t: &Theme, g: char, name: &'a str) -> El<'a> {
    let t = *t;
    let content = row![icon(g, 14.0, c(t.on_accent)), label(name, MEDIUM, 12.5, c(t.on_accent))].spacing(7).align_y(Center);
    button(container(content).center(Fill))
        .width(88)
        .height(30)
        .padding(0)
        .on_press(Message::Nothing)
        .style(move |_, s| {
            let k = if s == button::Status::Hovered { 0.10 } else { 0.0 };
            flat(Some(c(mix(t.accent, [255; 3], k))), 7.0)
        })
        .boxed()
}

pub fn slide<'a>(t: &Theme, value: f32, max: f32, message: impl Fn(f32) -> Message + 'a) -> El<'a> {
    let t = *t;
    slider(0.0..=max, value, message)
        .step(max / 200.0)
        .height(20)
        .style(move |_, s| slider::Style {
            rail: slider::Rail { backgrounds: (c(t.accent).into(), c(t.hover).into()), width: 4.0, border: border::rounded(2) },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle { radius: if s == slider::Status::Active { 6.0 } else { 7.0 } },
                background: Color::WHITE.into(),
                // No shadow on Iced's handle, so an outline sets it off in the light interface.
                border_width: if t.dark { 0.0 } else { 1.0 },
                border_color: Color { a: 0.18, ..Color::BLACK },
            },
        })
        .boxed()
}

pub fn switch<'a>(t: &Theme, on: bool, message: impl Fn(bool) -> Message + 'a) -> El<'a> {
    let t = *t;
    toggler(on)
        .size(18)
        .on_toggle(message)
        .style(move |_, _| toggler::Style {
            background: c(if on { t.accent } else { t.hover }).into(),
            background_border_width: 0.0,
            background_border_color: Color::TRANSPARENT,
            foreground: Color::WHITE.into(),
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
            text_color: None,
            border_radius: None,
            padding_ratio: 0.14,
        })
        .boxed()
}

/// A number that can be typed, with a tag that changes it when dragged. Iced has no such control.
pub fn number<'a>(t: &Theme, tag: &'static str, value: String, input: impl Fn(String) -> Message + 'a, done: Message, drag: impl Fn(f64) -> Message + 'a) -> El<'a> {
    let t = *t;
    let field = text_input("", value)
        .on_input(input)
        .on_submit(done)
        .font(REGULAR)
        .size(12.5)
        .align_x(Center)
        .padding([6, 4])
        .style(move |_, s| text_input::Style {
            background: Color::TRANSPARENT.into(),
            border: match s {
                text_input::Status::Focused { .. } => border::rounded(6).color(c(t.accent)).width(1.5),
                _ => Border::default(),
            },
            placeholder: c(t.faint),
            value: c(t.ink),
            selection: a(t.accent, 0.45),
        });
    let grip = iced::widget::canvas(Tag { tag, color: c(t.faint), drag }).width(24).height(Fill);
    container(row![grip, field].align_y(Center))
        .width(Fill)
        .height(28)
        .style(move |_| container::Style::from(c(t.field)).border(border::rounded(6)))
        .boxed()
}

struct Tag<F> {
    tag: &'static str,
    color: Color,
    drag: F,
}
impl<F: Fn(f64) -> Message> canvas::Program<Message> for Tag<F> {
    type State = Option<f32>;
    fn update(&self, held: &mut Option<f32>, event: &canvas::Event, bounds: Rectangle, cursor: mouse::Cursor) -> Option<iced::widget::Action<Message>> {
        use iced::widget::Action;
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if cursor.is_over(bounds) => {
                *held = cursor.position().map(|p| p.x);
                Some(Action::capture())
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                *held = None;
                None
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let last = (*held)?;
                let by = (position.x - last).round();
                *held = Some(last + by);
                (by != 0.0).then(|| Action::publish((self.drag)(by as f64)).and_capture())
            }
            _ => None,
        }
    }
    fn draw(&self, _: &Option<f32>, renderer: &iced::Renderer, _: &iced::Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut f = Frame::new(renderer, bounds.size());
        put(&mut f, Point::new(9.0, bounds.height / 2.0), alignment::Horizontal::Left, self.tag, REGULAR, 12.0, self.color);
        vec![f.into_geometry()]
    }
    fn mouse_interaction(&self, held: &Option<f32>, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        if held.is_some() || cursor.is_over(bounds) { mouse::Interaction::ResizingHorizontally } else { Default::default() }
    }
}

/// Text on a `canvas`, centred vertically on `at`.
pub fn put(f: &mut Frame, at: Point, align: alignment::Horizontal, s: impl Into<String>, font: Font, size: f32, color: Color) {
    f.fill_text(canvas::Text {
        content: s.into(),
        position: at,
        align_x: align.into(),
        align_y: alignment::Vertical::Center,
        font,
        size: size.into(),
        color,
        wrapping: text::Wrapping::None,
        ..Default::default()
    });
}
pub fn width(s: &str, font: Font, size: f32) -> f32 {
    <iced::Renderer as iced::advanced::text::Renderer>::Paragraph::with_text(Shaped {
        content: s,
        bounds: Size::INFINITE,
        size: size.into(),
        line_height: Default::default(),
        font,
        align_x: Default::default(),
        align_y: alignment::Vertical::Center,
        shaping: Default::default(),
        wrapping: text::Wrapping::None,
        ellipsis: Default::default(),
        hint_factor: None,
    })
    .min_width()
}
pub fn gap<'a>() -> El<'a> {
    space::horizontal().boxed()
}
