//! PROTOTYPE. No window: what a frame really costs, without waiting for the display.
//!   bench                       every situation at 4K, one full run of the Timeline each
//!   bench shot <seconds> <w> <h> <out.png> [zoom]   one frame as a picture
use scene::kurbo::{Affine, Rect, Vec2};
use scene::model::{FRAME, LENGTH};
use scene::stats::Series;
use scene::{Compositor, Model};
use std::time::Instant;

fn camera(size: (u32, u32), zoom: f64, center: (f64, f64)) -> Affine {
    let fit = (size.0 as f64 / FRAME.width()).min(size.1 as f64 / FRAME.height()) * 0.96;
    Affine::translate(Vec2::new(size.0 as f64 / 2.0, size.1 as f64 / 2.0)) * Affine::scale(fit * zoom) * Affine::translate(-Vec2::new(center.0, center.1))
}

fn main() {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))
    .expect("a GPU");
    let limits = wgpu::Limits { max_texture_dimension_2d: 8192, ..Default::default() };
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { required_limits: limits, ..Default::default() })).expect("a device");
    let wait = || device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
    let mut comp = Compositor::new(&device, &queue);
    let mut model = Model::new();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "shot") {
        let n = |i: usize, d: f64| args.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
        let size = (n(2, 1920.0) as u32, n(3, 1080.0) as u32);
        let c = (n(6, FRAME.center().x), n(7, FRAME.center().y));
        comp.render(&model, &model.at(n(1, 0.0)), camera(size, n(5, 1.0), c), size);
        save(&device, &queue, comp.texture(), &args[4]);
        return;
    }
    let info = adapter.get_info();
    println!("{} ({:?}), release build: {}", info.name, info.backend, !cfg!(debug_assertions));
    println!("Each frame is drawn and waited for, so 'frame' is CPU and GPU one after the other. In a window they overlap.\n");
    let all: Vec<usize> = (0..model.elements.len()).collect();
    let run = |name: &str, comp: &mut Compositor, model: &Model, size: (u32, u32), cam: &dyn Fn(f64) -> Affine| {
        for i in 0..30 {
            comp.render(model, &model.at(i as f64 / 60.0), cam(0.0), size);
            wait();
        }
        let (mut frame, mut cpu, mut parts) = (Series::default(), Series::default(), [0.0; 3]);
        let n = (LENGTH * 60.0) as usize;
        for i in 0..n {
            let t = i as f64 / 60.0;
            let s = Instant::now();
            let w = model.at(t);
            comp.render(model, &w, cam(t), size);
            cpu.push(s.elapsed().as_secs_f64() * 1e3);
            wait();
            frame.push(s.elapsed().as_secs_f64() * 1e3);
            for (p, v) in parts.iter_mut().zip([comp.cost.effects, comp.cost.record, comp.cost.encode]) {
                *p += v / n as f64;
            }
        }
        println!("{name}  {}x{}", size.0, size.1);
        println!("  frame  {}   over 16.7 ms: {} of {n}", frame.row(), frame.over(16.7));
        println!("  cpu    {}   effects {:.2}, record {:.2}, encode {:.2}", cpu.row(), parts[0], parts[1], parts[2]);
    };
    let hd4 = (3840, 2160);
    let mid = (FRAME.center().x, FRAME.center().y);
    run("Whole Scene, playing", &mut comp, &model, hd4, &|_| camera(hd4, 1.0, mid));
    let big = (3840, 2560);
    run("Whole Scene, playing, the full test display", &mut comp, &model, big, &|_| camera(big, 1.0, mid));
    run("Zooming and panning while playing", &mut comp, &model, hd4, &|t| {
        camera(hd4, 1.0 + 2.5 * (0.5 - 0.5 * (t * 1.7).cos()), (700.0 + 400.0 * (t * 1.1).sin(), 540.0 + 250.0 * (t * 1.3).cos()))
    });
    run("Zoomed in 8 times on the glow", &mut comp, &model, hd4, &|t| {
        let w = &model.at(t).elements[model.find("worker")];
        let c = w.rect.center();
        camera(hd4, 8.0, (c.x, c.y))
    });
    for n in [0, 10, 30] {
        for &i in &all {
            model.elements[i].style.glow.on = false;
        }
        for &i in all.iter().filter(|i| matches!(model_kind(&Model::new(), **i), scene::Kind::Node)).take(n).collect::<Vec<_>>() {
            model.elements[i].style.glow.on = true;
        }
        let count = model.elements.iter().filter(|e| e.style.glow.on).count();
        run(&format!("Whole Scene, {count} glowing Elements"), &mut comp, &model, hd4, &|_| camera(hd4, 1.0, mid));
    }
    let _ = Rect::ZERO;
}

fn model_kind(m: &Model, i: usize) -> scene::Kind {
    m.elements[i].kind
}

fn save(device: &wgpu::Device, queue: &wgpu::Queue, tex: &wgpu::Texture, path: &str) {
    let (w, h) = (tex.width(), tex.height());
    let row = (w * 4).next_multiple_of(256);
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        tex.as_image_copy(),
        wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } },
        tex.size(),
    );
    queue.submit([enc.finish()]);
    buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
    let data = buf.slice(..).get_mapped_range().expect("range");
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for r in data.chunks_exact(row as usize) {
        for p in r[..(w * 4) as usize].chunks_exact(4) {
            out.extend([p[0], p[1], p[2], 255]);
        }
    }
    image::save_buffer(path, &out, w, h, image::ColorType::Rgba8).expect("png");
}
