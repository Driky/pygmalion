//! How the picture reaches Iced: a `shader` widget whose primitive runs the shared compositor on
//! Iced's own wgpu device, then copies its texture into Iced's render pass. No pixels leave the GPU.
use iced::mouse::Cursor;
use iced::widget::shader::{self, Viewport};
use iced::{Rectangle, wgpu};
use scene::kurbo::{Affine, Vec2};
use scene::{Compositor, Model, World};
use std::cell::{Cell, RefCell};
use std::sync::Arc;

thread_local! {
    /// Iced wants its pipelines Send and Sync, and vello_gpu's Scene is neither. Iced draws on the
    /// main thread only, so the compositor can live there, outside of Iced's storage.
    static COMPOSITOR: RefCell<Option<Compositor>> = const { RefCell::new(None) };
    /// What the last frame cost, its size in pixels, and pixels per point.
    static LAST: Cell<(f64, (u32, u32), f64)> = const { Cell::new((0.0, (64, 64), 2.0)) };
}
pub fn last() -> (f64, (u32, u32), f64) {
    LAST.get()
}

/// One frame of the Scene. Iced keeps it until the frame is drawn, so it owns what it needs.
pub struct Picture {
    pub model: Arc<Model>,
    pub world: Arc<World>,
    /// Scene coordinates to points of the canvas.
    pub camera: Affine,
    pub mark: Option<usize>,
}
impl std::fmt::Debug for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Picture at {} s", self.world.t)
    }
}

/// Makes a `Picture` once the canvas has a size.
pub struct Source<F>(pub F);
impl<M, F: Fn(Rectangle) -> Picture> shader::Program<M> for Source<F> {
    type State = ();
    type Primitive = Picture;
    fn draw(&self, _: &(), _: Cursor, bounds: Rectangle) -> Picture {
        (self.0)(bounds)
    }
}

pub struct Blit {
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    bind: Option<wgpu::BindGroup>,
    /// Whole pixels, or the picture would be resampled and lose its sharpness.
    place: [f32; 4],
}

impl shader::Pipeline for Blit {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        println!("surface {format:?}");
        COMPOSITOR.set(Some(Compositor::new(device, queue)));
        // The texture holds sRGB values. An sRGB target would encode them a second time.
        let out = if format.is_srgb() { "vec4(pow(c.rgb, vec3(2.2)), c.a)" } else { "c" };
        let code = format!(
            "@group(0) @binding(0) var tex: texture_2d<f32>;
             @group(0) @binding(1) var near: sampler;
             struct V {{ @builtin(position) at: vec4f, @location(0) uv: vec2f }}
             @vertex fn vs(@builtin(vertex_index) i: u32) -> V {{
                 let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
                 return V(vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), uv);
             }}
             @fragment fn fs(v: V) -> @location(0) vec4f {{ let c = textureSample(tex, near, v.uv); return {out}; }}"
        );
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("blit"), source: wgpu::ShaderSource::Wgsl(code.into()) });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("blit"),
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: None, compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        Self { pipeline, sampler: device.create_sampler(&Default::default()), bind: None, place: [0.0; 4] }
    }
}

impl shader::Primitive for Picture {
    type Pipeline = Blit;

    fn prepare(&self, blit: &mut Blit, device: &wgpu::Device, _: &wgpu::Queue, bounds: &Rectangle, viewport: &Viewport) {
        let k = viewport.scale_factor();
        let (x, y) = ((bounds.x * k).round(), (bounds.y * k).round());
        let (w, h) = (((bounds.x + bounds.width) * k).round() - x, ((bounds.y + bounds.height) * k).round() - y);
        blit.place = [x, y, w, h];
        let nudge = Vec2::new((bounds.x * k - x) as f64, (bounds.y * k - y) as f64);
        let camera = Affine::translate(nudge) * Affine::scale(k as f64) * self.camera;
        COMPOSITOR.with_borrow_mut(|c| {
            let c = c.as_mut().expect("made with the pipeline");
            c.mark(self.mark);
            let size = (w as u32, h as u32);
            if c.render(&self.model, &self.world, camera, size) || blit.bind.is_none() {
                blit.bind = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &blit.pipeline.get_bind_group_layout(0),
                    entries: &[
                        wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(c.view()) },
                        wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&blit.sampler) },
                    ],
                }));
            }
            LAST.set((c.cost.total, size, k as f64));
        });
    }

    fn draw(&self, blit: &Blit, pass: &mut wgpu::RenderPass<'_>) -> bool {
        let [x, y, w, h] = blit.place;
        pass.set_viewport(x, y, w, h, 0.0, 1.0);
        pass.set_pipeline(&blit.pipeline);
        pass.set_bind_group(0, &blit.bind, &[]);
        pass.draw(0..3, 0..1);
        true
    }
}
