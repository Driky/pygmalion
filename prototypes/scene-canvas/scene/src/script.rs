//! The measuring run: the same situations, in the same order, in both editors.
use crate::kurbo::Size;
use crate::model::LENGTH;
use crate::stats::Series;
use crate::view::View;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Play,
    Shake,
    Scrub,
    Resize,
}

pub struct Case {
    pub name: &'static str,
    pub act: Act,
    /// Panels visible, or only the canvas.
    pub panels: bool,
    pub seconds: f64,
}

pub const CASES: [Case; 6] = [
    Case { name: "Editor: playing", act: Act::Play, panels: true, seconds: 15.0 },
    Case { name: "Editor: playing, fast zoom and pan", act: Act::Shake, panels: true, seconds: 15.0 },
    Case { name: "Editor: scrubbing", act: Act::Scrub, panels: true, seconds: 10.0 },
    Case { name: "Canvas only: playing", act: Act::Play, panels: false, seconds: 15.0 },
    Case { name: "Canvas only: playing, fast zoom and pan", act: Act::Shake, panels: false, seconds: 15.0 },
    Case { name: "Editor: canvas changing size every frame", act: Act::Resize, panels: true, seconds: 8.0 },
];

pub struct Script {
    case: usize,
    begun: Instant,
    last: Option<Instant>,
    gaps: Series,
    app: Series,
    draw: Series,
    /// Main thread only, waiting left out. Measured the same way in both editors.
    thread: Series,
    cpu: f64,
    size: (u32, u32),
    pub report: String,
}

/// What the editor should show this frame.
pub struct Cue {
    pub t: f64,
    pub view: Option<View>,
    pub panels: bool,
    /// Extra pixels taken off the canvas width.
    pub squeeze: f64,
}

const WARM_UP: f64 = 1.5;

impl Script {
    pub fn new(toolkit: &str) -> Self {
        Self {
            case: 0,
            begun: Instant::now(),
            last: None,
            gaps: Series::default(),
            app: Series::default(),
            draw: Series::default(),
            thread: Series::default(),
            cpu: 0.0,
            size: (0, 0),
            report: format!("{toolkit}, release build: {}\n", !cfg!(debug_assertions)),
        }
    }

    /// Call at the start of each frame. None when all cases are done.
    pub fn frame(&mut self, canvas: Size) -> Option<Cue> {
        let now = Instant::now();
        let cpu = thread_ms();
        let quick = std::env::var("QUICK").is_ok();
        if quick && self.case > 0 {
            return None;
        }
        let case = CASES.get(self.case)?;
        let t = (now - self.begun).as_secs_f64() - WARM_UP;
        if t >= 0.0
            && let Some(last) = self.last
        {
            self.gaps.push((now - last).as_secs_f64() * 1e3);
            self.thread.push(cpu - self.cpu);
        }
        self.cpu = cpu;
        self.last = Some(now);
        if t > if quick { 4.0 } else { case.seconds } {
            use std::fmt::Write;
            let n = self.gaps.0.len();
            let mean = self.gaps.mean();
            writeln!(self.report, "\n{}  canvas {}x{} px, {n} frames, {:.1} fps", case.name, self.size.0, self.size.1, 1000.0 / mean).unwrap();
            writeln!(self.report, "  gap between frames  {}   longer than 1.5 refreshes: {}", self.gaps.row(), self.gaps.over(25.0)).unwrap();
            writeln!(self.report, "  CPU, main thread    {}", self.thread.row()).unwrap();
            if !self.app.0.is_empty() {
                writeln!(self.report, "  CPU, whole frame    {}", self.app.row()).unwrap();
            }
            writeln!(self.report, "  CPU, canvas only    {}", self.draw.row()).unwrap();
            (self.gaps, self.app, self.draw, self.thread) = Default::default();
            self.case += 1;
            self.begun = now;
            self.last = None;
            return self.frame(canvas);
        }
        let t = t.max(0.0);
        Some(Cue {
            t: if case.act == Act::Scrub { LENGTH * (0.5 - 0.5 * (t * 2.6).cos()) } else { t % LENGTH },
            view: Some(if case.act == Act::Shake { View::shake(canvas, t) } else { View::fit(canvas) }),
            panels: case.panels,
            squeeze: if case.act == Act::Resize { 300.0 - 300.0 * (t * 2.0).cos() } else { 0.0 },
        })
    }

    pub fn costs(&mut self, app_ms: Option<f64>, canvas_ms: f64, size: (u32, u32)) {
        if self.begun.elapsed().as_secs_f64() > WARM_UP {
            self.app.0.extend(app_ms.map(|v| v as f32));
            self.draw.push(canvas_ms);
        }
        self.size = size;
    }
}

/// CPU time this thread has used so far.
fn thread_ms() -> f64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: `t` is a valid timespec for the call to fill in.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
    t.tv_sec as f64 * 1e3 + t.tv_nsec as f64 / 1e6
}
