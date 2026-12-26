//! Draws one moment of the Scene into a texture on whatever wgpu device it is given.
//!
//! vello_gpu draws the vectors and puts everything together. Other renderers only have to hand it a
//! texture: images come in as mip-like copies, and an Effect draws its Element into a texture first.
//! A video frame or a 3D object would come in the same way.
use crate::fx::{self, Glow, Slot};
use crate::kurbo::{Affine, BezPath, Circle, Point, Rect, RoundedRect, Shape, Stroke, Vec2};
use crate::model::{Drawn, DrawnEdge, FRAME, Kind, Model, World};
use crate::text::Texts;
use std::collections::{BTreeMap, HashMap};
use std::time::Instant;
use vello_gpu::color::{AlphaColor, Srgb};
use vello_gpu::peniko::{Gradient, ImageQuality, ImageSampler};
use vello_gpu::{
    Image, ImageSource, RenderOptions, RenderSize, RenderTarget, RenderTargetConfig, Renderer, Resources, Scene,
    TextureBindings, TextureId, TextureRegion,
};

type C = AlphaColor<Srgb>;
pub fn rgb(c: [u8; 3]) -> C {
    C::from_rgb8(c[0], c[1], c[2])
}
fn mix(a: [u8; 3], b: [u8; 3], k: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * k) as u8)
}

pub const PAPER: [u8; 3] = [20, 23, 31];
const NODE: [u8; 3] = [35, 40, 54];
const INK: [u8; 3] = [234, 237, 246];
const LINE: [u8; 3] = [116, 127, 152];

/// CPU milliseconds of one frame, by stage.
#[derive(Default, Clone, Copy, Debug)]
pub struct Cost {
    pub animate: f64,
    pub record: f64,
    pub effects: f64,
    pub encode: f64,
    pub total: f64,
}

struct Picture {
    size: (f64, f64),
    /// Full size, then halves. vello_gpu reads only the first mip level, so each is its own texture.
    levels: Vec<(TextureId, (f64, f64))>,
}

pub struct Compositor {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
    resources: Resources,
    scene: Scene,
    fx_renderer: Renderer,
    fx_resources: Resources,
    fx_scene: Scene,
    glow: Glow,
    slots: HashMap<usize, Slot>,
    pictures: Vec<Picture>,
    bindings: TextureBindings,
    texts: Texts,
    target: wgpu::Texture,
    view: wgpu::TextureView,
    depth: wgpu::TextureView,
    size: (u32, u32),
    pub cost: Cost,
    marked: Option<usize>,
}

const FX_IDS: u64 = 1000;

impl Compositor {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let config = RenderTargetConfig { format: wgpu::TextureFormat::Rgba8Unorm, width: 64, height: 64 };
        let (renderer, resources) = Renderer::new(device, queue, &config);
        let (fx_renderer, fx_resources) = Renderer::new(device, queue, &config);
        let mut bindings = TextureBindings::new();
        let mut pictures = vec![];
        for bytes in [&include_bytes!("../../assets/earth.jpg")[..], &include_bytes!("../../assets/dashboard.png")[..]] {
            let mut img = image::load_from_memory(bytes).expect("bundled image").to_rgba8();
            let size = (img.width() as f64, img.height() as f64);
            let mut levels = vec![];
            loop {
                let (w, h) = img.dimensions();
                let tex = fx::target(device, "image", w, h);
                queue.write_texture(
                    tex.as_image_copy(),
                    &img,
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None },
                    tex.size(),
                );
                let id = TextureId((pictures.len() * 32 + levels.len()) as u64);
                bindings.insert(id, tex.create_view(&Default::default()));
                levels.push((id, (w as f64, h as f64)));
                if w.min(h) < 32 {
                    break;
                }
                img = image::imageops::resize(&img, w / 2, h / 2, image::imageops::FilterType::Triangle);
            }
            pictures.push(Picture { size, levels });
        }
        let target = fx::target(device, "scene", 64, 64);
        Self {
            view: target.create_view(&Default::default()),
            depth: renderer.create_depth_texture_view(&RenderSize { width: 64, height: 64 }),
            target,
            size: (64, 64),
            device: device.clone(),
            queue: queue.clone(),
            renderer,
            resources,
            scene: Scene::new(64, 64),
            fx_renderer,
            fx_resources,
            fx_scene: Scene::new(64, 64),
            glow: Glow::new(device),
            slots: HashMap::new(),
            pictures,
            bindings,
            texts: Texts::default(),
            cost: Cost::default(),
            marked: None,
        }
    }

    pub fn texture(&self) -> &wgpu::Texture {
        &self.target
    }
    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Paints one Element flat magenta, to check that toolkit outlines sit exactly on the picture.
    pub fn mark(&mut self, element: Option<usize>) {
        self.marked = element;
    }

    /// Draws `world` as seen through `camera` (Scene coordinates to pixels). Returns true when the
    /// texture was replaced because the size changed.
    pub fn render(&mut self, model: &Model, world: &World, camera: Affine, size: (u32, u32)) -> bool {
        let start = Instant::now();
        let size = (size.0.clamp(1, 8192), size.1.clamp(1, 8192));
        let resized = size != self.size;
        if resized {
            self.size = size;
            self.target = fx::target(&self.device, "scene", size.0, size.1);
            self.view = self.target.create_view(&Default::default());
            self.depth = self.renderer.create_depth_texture_view(&RenderSize { width: size.0 as u16, height: size.1 as u16 });
            self.scene = Scene::new(size.0 as u16, size.1 as u16);
        }

        // 1. Every Element with an Effect is drawn on its own, then run through the shader.
        let mut baked: HashMap<usize, (Point, (u32, u32))> = HashMap::new();
        let zoom = camera.determinant().abs().sqrt();
        for d in world.elements.iter().filter(|d| d.present && d.glow > 0.003 && d.opacity > 0.003) {
            let style = &model.elements[d.index].style;
            let scale = zoom * d.affine.determinant().abs().sqrt();
            let sigma = (style.glow.radius as f64 * scale * 0.5).clamp(0.5, 160.0);
            let pad = sigma * 3.0;
            let seen = (camera * d.affine).transform_rect_bbox(d.rect).inflate(pad, pad);
            let vis = seen.intersect(Rect::new(-pad, -pad, size.0 as f64 + pad, size.1 as f64 + pad));
            if vis.width() < 1.0 || vis.height() < 1.0 {
                continue;
            }
            let at = Point::new(vis.x0.floor(), vis.y0.floor());
            let need = |v: f64| ((v / 64.0).ceil() as u32 + 1) * 64;
            let need = (need(vis.width()).min(8192), need(vis.height()).min(8192));
            let slot = self.slots.entry(d.index).or_insert_with(|| Slot::new(&self.device, need));
            // Grow at once, shrink only when far too big.
            if need.0 > slot.size.0 || need.1 > slot.size.1 || need.0 * need.1 * 6 < slot.size.0 * slot.size.1 {
                *slot = Slot::new(&self.device, need);
            }
            let (w, h) = (slot.size.0 as u16, slot.size.1 as u16);
            if (self.fx_scene.width(), self.fx_scene.height()) != (w, h) {
                self.fx_scene = Scene::new(w, h);
            }
            self.fx_scene.reset();
            let mut p = Painter {
                s: &mut self.fx_scene,
                r: &mut self.fx_resources,
                texts: &mut self.texts,
                pictures: &self.pictures,
                model,
                world,
                camera: Affine::translate(-at.to_vec2()) * camera,
                size: (w as f64, h as f64),
            };
            p.body(d);
            let mut enc = self.device.create_command_encoder(&Default::default());
            self.fx_renderer
                .render(
                    &self.fx_scene,
                    &mut self.fx_resources,
                    &mut enc,
                    RenderTarget { view: &slot.source, depth_view: None },
                    &self.bindings,
                    RenderOptions::default(),
                )
                .expect("vello_gpu, effect source");
            let c = seen.center() - at.to_vec2();
            let f = |c: [u8; 3]| c.map(|v| v as f32 / 255.0);
            self.glow.encode(
                &self.device,
                &self.queue,
                &mut enc,
                slot,
                &fx::Params {
                    sigma: sigma as f32,
                    time: world.t as f32 * style.glow.speed,
                    strength: d.glow,
                    center: [c.x as f32, c.y as f32],
                    from: f(style.hue),
                    to: f([255, 92, 138]),
                },
            );
            // vello_gpu reuses its upload buffers, so each of its renders needs its own submission.
            self.queue.submit([enc.finish()]);
            self.bindings.insert(TextureId(FX_IDS + d.index as u64), slot.output.clone());
            baked.insert(d.index, (at, slot.size));
        }
        let effects = start.elapsed().as_secs_f64() * 1e3;

        // 2. The Scene itself.
        self.scene.reset();
        let kids = model.children();
        let mut edges: BTreeMap<Option<usize>, Vec<&DrawnEdge>> = BTreeMap::new();
        for e in &world.edges {
            edges.entry(e.parent).or_default().push(e);
        }
        let mut p = Painter {
            s: &mut self.scene,
            r: &mut self.resources,
            texts: &mut self.texts,
            pictures: &self.pictures,
            model,
            world,
            camera,
            size: (size.0 as f64, size.1 as f64),
        };
        p.frame();
        p.tree(None, &kids, &edges, &baked);
        if let Some(d) = self.marked.map(|i| &world.elements[i]) {
            p.s.set_transform(camera * d.affine);
            p.s.set_paint(rgb([255, 0, 255]));
            p.s.fill_rect(&d.rect);
        }
        let record = start.elapsed().as_secs_f64() * 1e3;

        // 3. To the GPU.
        let mut enc = self.device.create_command_encoder(&Default::default());
        self.renderer
            .render(
                &self.scene,
                &mut self.resources,
                &mut enc,
                RenderTarget { view: &self.view, depth_view: Some(&self.depth) },
                &self.bindings,
                RenderOptions::default(),
            )
            .expect("vello_gpu, scene");
        self.queue.submit([enc.finish()]);
        let total = start.elapsed().as_secs_f64() * 1e3;
        self.cost = Cost { animate: 0.0, effects, record: record - effects, encode: total - record, total };
        resized
    }
}

struct Painter<'a> {
    s: &'a mut Scene,
    r: &'a mut Resources,
    texts: &'a mut Texts,
    pictures: &'a [Picture],
    model: &'a Model,
    world: &'a World,
    camera: Affine,
    size: (f64, f64),
}

impl Painter<'_> {
    fn frame(&mut self) {
        self.s.set_transform(self.camera);
        self.s.set_paint(C::from_rgba8(0, 0, 0, 120));
        self.s.fill_blurred_rounded_rect(&(FRAME + Vec2::new(0.0, 6.0)), 4.0, 14.0);
        self.s.set_paint(rgb(PAPER));
        self.s.fill_rect(&FRAME);
    }

    fn tree(
        &mut self,
        parent: Option<usize>,
        kids: &BTreeMap<Option<usize>, Vec<usize>>,
        edges: &BTreeMap<Option<usize>, Vec<&DrawnEdge>>,
        baked: &HashMap<usize, (Point, (u32, u32))>,
    ) {
        for e in edges.get(&parent).into_iter().flatten() {
            self.edge(e);
        }
        let world = self.world;
        for &i in kids.get(&parent).into_iter().flatten() {
            let d = &world.elements[i];
            if !d.present || d.opacity <= 0.003 {
                continue;
            }
            // One layer for the Element and all it contains: this is the group fade.
            let fade = d.opacity < 0.999;
            if fade {
                self.s.push_opacity_layer(d.opacity);
            }
            if let Some(&(at, size)) = baked.get(&i) {
                let r = Rect::from_origin_size(at, (size.0 as f64, size.1 as f64));
                self.s.set_transform(Affine::IDENTITY);
                self.s.set_paint_transform(Affine::translate(at.to_vec2()));
                self.s.set_paint(sample(TextureId(FX_IDS + i as u64), ImageQuality::Low, true));
                self.s.fill_rect(&r);
                self.s.reset_paint_transform();
            } else {
                self.body(d);
            }
            self.tree(Some(i), kids, edges, baked);
            if fade {
                self.s.pop_layer();
            }
        }
    }

    /// An Element without its contents and without its Effects.
    fn body(&mut self, d: &Drawn) {
        let e = &self.model.elements[d.index];
        let tf = self.camera * d.affine;
        let b = tf.transform_rect_bbox(d.rect).inflate(40.0, 40.0);
        if b.x1 < 0.0 || b.y1 < 0.0 || b.x0 > self.size.0 || b.y0 > self.size.1 {
            return;
        }
        self.s.set_transform(tf);
        let r = d.rect;
        let shape = RoundedRect::from_rect(r, (e.style.corner as f64).min(r.width().min(r.height()) / 2.0));
        let hue = e.style.hue;
        match e.kind {
            Kind::Container => {
                self.s.set_paint(rgb(hue).multiply_alpha(0.06));
                self.s.fill_path(&shape.to_path(0.05));
                self.s.set_paint(rgb(hue).multiply_alpha(0.34));
                self.s.set_stroke(Stroke::new(1.2));
                self.s.stroke_path(&shape.to_path(0.05));
                self.text(tf, &e.label, 13.0, 600, rgb(mix(hue, INK, 0.25)), r.x0 + 14.0, r.y0 + 24.0, 0.0);
            }
            Kind::Node => {
                self.s.set_paint(C::from_rgba8(0, 0, 0, 110));
                self.s.fill_blurred_rounded_rect(&(r + Vec2::new(0.0, 3.0)), e.style.corner, 5.0);
                let (a, b) = (rgb(mix(NODE, hue, 0.20)), rgb(mix(NODE, hue, 0.05)));
                self.s.set_paint(Gradient::new_linear((r.x0, r.y0), (r.x0, r.y1)).with_stops([a, b]));
                self.s.fill_path(&shape.to_path(0.05));
                self.s.set_paint(rgb(hue).multiply_alpha(0.75));
                self.s.set_stroke(Stroke::new(1.4));
                self.s.stroke_path(&shape.to_path(0.05));
                let size = 14.0;
                self.text(tf, &e.label, size, 500, rgb(INK), r.center().x, r.center().y + size as f64 * 0.727 / 2.0, 0.5);
            }
            Kind::Image(n) => {
                let pic = &self.pictures[n];
                let scale = tf.determinant().abs().sqrt() * r.width() / pic.size.0;
                let level = (1.0 / scale).log2().floor().clamp(0.0, pic.levels.len() as f64 - 1.0) as usize;
                let (id, px) = pic.levels[level];
                // Fill the rect, keep the picture's shape.
                let k = (r.width() / px.0).max(r.height() / px.1) * if n == 0 { 1.15 } else { 1.0 };
                let o = r.center().to_vec2() - Vec2::new(px.0, px.1) * k / 2.0;
                self.s.set_paint_transform(Affine::translate(o) * Affine::scale(k));
                self.s.set_paint(sample(id, ImageQuality::Medium, false));
                self.s.fill_path(&shape.to_path(0.05));
                self.s.reset_paint_transform();
                self.s.set_paint(rgb(INK).multiply_alpha(0.16));
                self.s.set_stroke(Stroke::new(1.0));
                self.s.stroke_path(&shape.to_path(0.05));
            }
            Kind::Text if e.id == "counter" => {
                let n = self.world.counter.clone();
                self.text(tf, &n, 48.0, 600, rgb([64, 200, 164]), r.x0, r.y0 + 38.0, 0.0);
                self.text(tf, "jobs handled by the worker", 15.0, 400, rgb(LINE), r.x0, r.y0 + 66.0, 0.0);
            }
            Kind::Text => self.text(tf, &e.label, 38.0, 600, rgb(INK), r.x0, r.y0 + 36.0, 0.0),
        }
    }

    fn edge(&mut self, e: &DrawnEdge) {
        let tf = self.camera * e.affine;
        self.s.set_transform(tf);
        let n = e.points.len();
        if n < 2 {
            return;
        }
        let tip = e.points[n - 1];
        // The head points along the last stretch, not along the very last sample.
        let mut i = n - 1;
        while i > 0 && (tip - e.points[i]).hypot() < 7.0 {
            i -= 1;
        }
        let dir = (tip - e.points[i]).normalize();
        let mut path = BezPath::new();
        path.move_to(e.points[0]);
        for p in &e.points[1..n - 1] {
            path.line_to(*p);
        }
        path.line_to(tip - if e.arrow { dir * 6.0 } else { Vec2::ZERO });
        self.s.set_stroke(Stroke::new(1.6).with_join(crate::kurbo::Join::Round));
        self.s.set_paint(rgb(LINE));
        self.s.stroke_path(&path);
        if e.arrow && dir.is_finite() {
            let side = Vec2::new(-dir.y, dir.x) * 4.2;
            let mut head = BezPath::new();
            head.move_to(tip);
            head.line_to(tip - dir * 9.0 + side);
            head.line_to(tip - dir * 9.0 - side);
            head.close_path();
            self.s.fill_path(&head);
        }
        if let Some((text, at, opacity)) = &e.label {
            let w = self.texts.get(text, 11.0, 500).width as f64;
            let pill = RoundedRect::from_rect(Rect::from_center_size(*at, (w + 10.0, 17.0)), 5.0);
            self.s.set_paint(rgb([30, 34, 46]).multiply_alpha(0.94 * opacity));
            self.s.fill_path(&pill.to_path(0.05));
            self.text(tf, text, 11.0, 500, rgb([172, 181, 204]).multiply_alpha(*opacity), at.x, at.y + 4.0, 0.5);
        }
        for (p, r) in &e.flow {
            self.s.set_paint(rgb([255, 196, 92]).multiply_alpha(0.25));
            self.s.fill_path(&Circle::new(*p, r * 2.2).to_path(0.05));
            self.s.set_paint(rgb([255, 214, 130]));
            self.s.fill_path(&Circle::new(*p, *r).to_path(0.05));
        }
    }

    #[expect(clippy::too_many_arguments, reason = "prototype")]
    fn text(&mut self, tf: Affine, text: &str, size: f32, weight: u32, color: C, x: f64, y: f64, align: f64) {
        let t = self.texts.get(text, size, weight);
        let Some(font) = &t.font else { return };
        self.s.set_transform(tf * Affine::translate((x - t.width as f64 * align, y)));
        self.s.set_paint(color);
        self.s
            .glyph_run(self.r, font)
            .font_size(t.size)
            .hint(false)
            .fill_glyphs(t.glyphs.iter().map(|g| glifo::Glyph { id: g.0, x: g.1, y: g.2 }))
            .expect("glyphs");
        self.s.set_transform(tf);
    }
}

fn sample(id: TextureId, quality: ImageQuality, transparent: bool) -> Image {
    Image {
        image: ImageSource::external_texture(id, TextureRegion::Full, transparent),
        sampler: ImageSampler { quality, ..Default::default() },
    }
}

pub fn save_png(path: &str, rgba: &[u8], w: u32, h: u32) {
    image::save_buffer(path, rgba, w, h, image::ColorType::Rgba8).expect("png");
}
