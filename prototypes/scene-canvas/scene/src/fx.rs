//! One shader-based Effect: a glow whose colours flow around the Element. It works on the Element's
//! own pixels, so it follows any shape, text or image, at the resolution it is seen at.
use bytemuck::{Pod, Zeroable};
use wgpu::*;

const SHADER: &str = r#"
struct U { uv: vec2f, dir: vec2f, size: vec2f, center: vec2f, sigma: f32, time: f32, strength: f32, _p: f32, a: vec4f, b: vec4f }
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var sam: sampler;
@group(0) @binding(3) var blurred: texture_2d<f32>;
struct V { @builtin(position) p: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> V {
  let q = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return V(vec4f(q.x * 2.0 - 1.0, 1.0 - q.y * 2.0, 0.0, 1.0), q);
}
// Gaussian blur of the alpha, one direction at a time. dir is in uv units per standard deviation.
@fragment fn blur(v: V) -> @location(0) vec4f {
  var sum = 0.0; var w = 0.0;
  for (var i = -10; i <= 10; i++) {
    let x = f32(i) * 0.3;
    let g = exp(-0.5 * x * x);
    sum += textureSampleLevel(src, sam, v.uv * u.uv + u.dir * x, 0.0).a * g; w += g;
  }
  let a = sum / w;
  return vec4f(a, a, a, a);
}
@fragment fn composite(v: V) -> @location(0) vec4f {
  let s = textureLoad(src, vec2i(v.p.xy), 0);
  let g = textureSampleLevel(blurred, sam, v.uv * u.uv, 0.0).a;
  let d = v.p.xy - u.center;
  let turn = atan2(d.y, d.x) / 6.2831853 + u.time;
  let wave = 0.5 + 0.5 * cos(turn * 6.2831853);
  let color = mix(u.a.rgb, u.b.rgb, wave);
  let flicker = 0.82 + 0.18 * cos(turn * 12.566 + 1.0);
  // Dithered, or a wide glow shows bands on 8 bits.
  let noise = (fract(52.9829189 * fract(dot(v.p.xy, vec2f(0.06711056, 0.00583715)))) - 0.5) / 255.0;
  let glow = clamp(pow(g, 0.75) * u.strength * flicker + noise, 0.0, 1.0);
  return s + vec4f(color, 1.0) * glow * (1.0 - s.a);
}
"#;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    uv: [f32; 2],
    dir: [f32; 2],
    size: [f32; 2],
    center: [f32; 2],
    sigma: f32,
    time: f32,
    strength: f32,
    _p: f32,
    a: [f32; 4],
    b: [f32; 4],
}

pub struct Params {
    pub sigma: f32,
    pub time: f32,
    pub strength: f32,
    pub center: [f32; 2],
    pub from: [f32; 3],
    pub to: [f32; 3],
}

pub struct Glow {
    blur: RenderPipeline,
    composite: RenderPipeline,
    layout: BindGroupLayout,
    sampler: Sampler,
}

/// Textures for one Element. Sizes are rounded up, so zooming does not reallocate every frame.
pub struct Slot {
    pub size: (u32, u32),
    pub source: TextureView,
    half: [TextureView; 2],
    pub output: TextureView,
    uniforms: [Buffer; 3],
}

const FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

pub fn target(device: &Device, label: &str, w: u32, h: u32) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some(label),
        size: Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC | TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

impl Slot {
    pub fn new(device: &Device, size: (u32, u32)) -> Self {
        let v = |l, w, h| target(device, l, w, h).create_view(&Default::default());
        let ub = || {
            device.create_buffer(&BufferDescriptor {
                label: Some("effect uniforms"),
                size: size_of::<Uniforms>() as u64,
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let (hw, hh) = (size.0.div_ceil(2), size.1.div_ceil(2));
        Self {
            size,
            source: v("effect source", size.0, size.1),
            half: [v("effect blur x", hw, hh), v("effect blur y", hw, hh)],
            output: v("effect output", size.0, size.1),
            uniforms: [ub(), ub(), ub()],
        }
    }
}

impl Glow {
    pub fn new(device: &Device) -> Self {
        let module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("glow"),
            source: ShaderSource::Wgsl(SHADER.into()),
        });
        let tex = |binding| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("glow"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                    count: None,
                },
                tex(1),
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
                tex(3),
            ],
        });
        let pl = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("glow"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipe = |entry| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(entry),
                layout: Some(&pl),
                vertex: VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(FragmentState {
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &[Some(FORMAT.into())],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            blur: pipe("blur"),
            composite: pipe("composite"),
            sampler: device.create_sampler(&SamplerDescriptor {
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                ..Default::default()
            }),
            layout,
        }
    }

    pub fn encode(&self, device: &Device, queue: &Queue, enc: &mut CommandEncoder, slot: &Slot, p: &Params) {
        let (w, h) = (slot.size.0 as f32, slot.size.1 as f32);
        // A wide blur runs on a smaller part of the half-size textures, so its cost stays flat.
        let shrink = (p.sigma / 8.0).max(1.0).log2().floor().exp2();
        let (hw, hh) = (slot.size.0.div_ceil(2), slot.size.1.div_ceil(2));
        let (bw, bh) = ((hw as f32 / shrink).ceil().max(1.0), (hh as f32 / shrink).ceil().max(1.0));
        let uv = [bw / hw as f32, bh / hh as f32];
        let base = Uniforms {
            uv: [1.0; 2],
            dir: [0.0; 2],
            size: [w, h],
            center: p.center,
            sigma: p.sigma,
            time: p.time,
            strength: p.strength,
            _p: 0.0,
            a: [p.from[0], p.from[1], p.from[2], 1.0],
            b: [p.to[0], p.to[1], p.to[2], 1.0],
        };
        let us = [
            Uniforms { dir: [p.sigma / w, 0.0], ..base },
            Uniforms { uv, dir: [0.0, p.sigma / h * uv[1]], ..base },
            Uniforms { uv, ..base },
        ];
        for (b, u) in slot.uniforms.iter().zip(&us) {
            queue.write_buffer(b, 0, bytemuck::bytes_of(u));
        }
        let mut pass = |pipe: &RenderPipeline, i: usize, src: &TextureView, blurred: &TextureView, out: &TextureView, vp: Option<(f32, f32)>| {
            let bind = device.create_bind_group(&BindGroupDescriptor {
                label: Some("glow"),
                layout: &self.layout,
                entries: &[
                    BindGroupEntry { binding: 0, resource: slot.uniforms[i].as_entire_binding() },
                    BindGroupEntry { binding: 1, resource: BindingResource::TextureView(src) },
                    BindGroupEntry { binding: 2, resource: BindingResource::Sampler(&self.sampler) },
                    BindGroupEntry { binding: 3, resource: BindingResource::TextureView(blurred) },
                ],
            });
            let mut rp = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("glow"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: out,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations { load: LoadOp::Clear(Color::TRANSPARENT), store: StoreOp::Store },
                })],
                ..Default::default()
            });
            if let Some((w, h)) = vp {
                rp.set_viewport(0.0, 0.0, w, h, 0.0, 1.0);
            }
            rp.set_pipeline(pipe);
            rp.set_bind_group(0, &bind, &[]);
            rp.draw(0..3, 0..1);
        };
        pass(&self.blur, 0, &slot.source, &slot.source, &slot.half[0], Some((bw, bh)));
        pass(&self.blur, 1, &slot.half[0], &slot.half[0], &slot.half[1], Some((bw, bh)));
        pass(&self.composite, 2, &slot.source, &slot.half[1], &slot.output, None);
    }
}
