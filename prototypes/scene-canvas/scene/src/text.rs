//! One-line labels, shaped once by Parley and then drawn as glyph runs.
use parley::{FontContext, FontWeight, Layout, LayoutContext, PositionedLayoutItem, StyleProperty};
use std::collections::HashMap;
use std::sync::Arc;
use vello_gpu::peniko::{Blob, FontData};

pub struct Shaped {
    pub font: Option<FontData>,
    pub size: f32,
    pub glyphs: Vec<(u32, f32, f32)>,
    pub width: f32,
    pub cap: f32,
}

pub struct Texts {
    fonts: FontContext,
    layouts: LayoutContext<()>,
    /// By style, then by text, so that looking a label up needs no new String.
    cache: HashMap<(u32, u32), HashMap<String, Arc<Shaped>>>,
}

impl Default for Texts {
    fn default() -> Self {
        let mut fonts = FontContext::new();
        for f in [
            &include_bytes!("../../assets/Inter-Regular.ttf")[..],
            &include_bytes!("../../assets/Inter-Medium.ttf")[..],
            &include_bytes!("../../assets/Inter-SemiBold.ttf")[..],
        ] {
            fonts.collection.register_fonts(Blob::new(Arc::new(f)), None);
        }
        Self { fonts, layouts: LayoutContext::new(), cache: HashMap::new() }
    }
}

impl Texts {
    pub fn get(&mut self, text: &str, size: f32, weight: u32) -> Arc<Shaped> {
        let style = (size.to_bits(), weight);
        if let Some(s) = self.cache.get(&style).and_then(|c| c.get(text)) {
            return s.clone();
        }
        let mut b = self.layouts.ranged_builder(&mut self.fonts, text, 1.0, false);
        b.push_default(StyleProperty::FontSize(size));
        b.push_default(StyleProperty::FontWeight(FontWeight::new(weight as f32)));
        b.push_default(parley::FontFamily::named("Inter"));
        let mut layout: Layout<()> = b.build(text);
        layout.break_all_lines(None);
        let (mut glyphs, mut font) = (Vec::new(), None);
        for line in layout.lines() {
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(run) = item {
                    font = Some(run.run().font().clone());
                    glyphs.extend(run.positioned_glyphs().map(|g| (g.id, g.x, 0.0)));
                }
            }
        }
        // Counters make a new string every frame, so do not let the cache grow for ever.
        let cache = self.cache.entry(style).or_default();
        if cache.len() > 2000 {
            cache.clear();
        }
        let s = Arc::new(Shaped { font, size, glyphs, width: layout.width(), cap: size * 0.727 });
        cache.insert(text.to_owned(), s.clone());
        s
    }
}
