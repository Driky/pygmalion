//! The look of the editor, shared so that egui and Iced are compared on the same design.
//!
//! Neutral graphite, so the Scene is the only thing with strong colour. The one place where the
//! chrome uses colour is the Timeline: a bar's colour says what kind of Action it is.
use crate::model::Track;

pub type Rgb = [u8; 3];

#[derive(Clone, Copy, PartialEq)]
pub struct Theme {
    pub dark: bool,
    /// Behind the Scene's frame.
    pub desk: Rgb,
    pub panel: Rgb,
    pub field: Rgb,
    pub hover: Rgb,
    pub line: Rgb,
    pub ink: Rgb,
    pub soft: Rgb,
    pub faint: Rgb,
    pub accent: Rgb,
    pub on_accent: Rgb,
    pub accent_soft: Rgb,
}

pub const DARK: Theme = Theme {
    dark: true,
    desk: [29, 30, 33],
    panel: [38, 39, 43],
    field: [48, 50, 55],
    hover: [57, 59, 65],
    line: [52, 54, 60],
    ink: [235, 236, 239],
    soft: [170, 173, 182],
    faint: [118, 121, 131],
    accent: [94, 124, 250],
    on_accent: [255, 255, 255],
    accent_soft: [52, 61, 102],
};
pub const LIGHT: Theme = Theme {
    dark: false,
    desk: [226, 228, 232],
    panel: [252, 252, 253],
    field: [241, 242, 245],
    hover: [232, 234, 239],
    line: [226, 228, 233],
    ink: [29, 31, 36],
    soft: [91, 95, 106],
    faint: [140, 145, 157],
    accent: [66, 98, 232],
    on_accent: [255, 255, 255],
    accent_soft: [223, 229, 253],
};

pub fn track(t: Track) -> Rgb {
    match t {
        Track::Structure => [118, 132, 250],
        Track::Motion => [54, 172, 156],
        Track::Emphasis => [222, 146, 52],
        Track::Effect => [212, 94, 156],
        Track::Flow => [72, 154, 222],
    }
}

/// Code points in lucide.ttf.
pub mod icon {
    pub const PLAY: char = '\u{e13c}';
    pub const PAUSE: char = '\u{e12e}';
    pub const START: char = '\u{e15f}';
    pub const END: char = '\u{e160}';
    pub const SELECT: char = '\u{e1c3}';
    pub const HAND: char = '\u{e1d7}';
    pub const SHAPE: char = '\u{e167}';
    pub const TEXT: char = '\u{e198}';
    pub const IMAGE: char = '\u{e0f6}';
    pub const EDGE: char = '\u{e38b}';
    pub const DIAGRAM: char = '\u{e425}';
    pub const CAMERA: char = '\u{e064}';
    pub const EFFECT: char = '\u{e412}';
    pub const EXPORT: char = '\u{e0b2}';
    pub const UNDO: char = '\u{e2a1}';
    pub const REDO: char = '\u{e2a0}';
    pub const DOWN: char = '\u{e06d}';
    pub const RIGHT: char = '\u{e06f}';
    pub const PLUS: char = '\u{e13d}';
    pub const MINUS: char = '\u{e11c}';
    pub const GROUP: char = '\u{e061}';
    pub const SUN: char = '\u{e178}';
    pub const MOON: char = '\u{e11e}';
    pub const SNAP: char = '\u{e2b5}';
    pub const LOOP: char = '\u{e146}';
    pub const FLAG: char = '\u{e0d1}';
    pub const FIT: char = '\u{e113}';
}
pub const INTER: &[u8] = include_bytes!("../../assets/Inter-Regular.ttf");
pub const INTER_MEDIUM: &[u8] = include_bytes!("../../assets/Inter-Medium.ttf");
pub const INTER_SEMIBOLD: &[u8] = include_bytes!("../../assets/Inter-SemiBold.ttf");
pub const LUCIDE: &[u8] = include_bytes!("../../assets/lucide.ttf");
