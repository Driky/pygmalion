# PROTOTYPE: animated Scene canvas in the editor

Throwaway code for [Animated Scene canvas in the editor](https://github.com/Driky/pygmalion/issues/7). Never merge it.

**Run it** (Rust 1.100.0, picked by `rust-toolchain.toml`): `cargo run --release -p app-egui` or `cargo run --release -p app-iced`

Space plays and pauses, F fits the view, H hides the panels, T switches the light and dark interface, the arrows step one frame.
Scroll to pan, pinch or Cmd-scroll to zoom. Drag Elements, their corners and the round knob. Drag and stretch the bars on the Timeline.

| Folder | What it holds |
|---|---|
| `scene` | The Scene, its animation, the wgpu compositor with `vello_gpu`, the glow Effect, and the design shared by both editors. No UI toolkit |
| `app-egui` | The editor in egui |
| `app-iced` | The same editor in Iced, on its unreleased main branch |
| `bench` | Frame cost without a window, and single frames as pictures |
| `results` | Pictures of both editors, and the measurements: MacBook Pro M4 Pro, 3840x2560 at 60 Hz, release build |
| `data` | The 30-Node reference Scene with its planned steps, exported by `export.js` from `prototype/plan-arrangement` |

Other modes: `cargo run --release -p app-egui -- measure` (frame times, takes over the screen for 90 s), `-- align`, `-- shot`, and `cargo run --release -p bench`.
Environment switches for `app-egui`'s `measure`: `QUICK`, `LATENCY`, `NOVSYNC`, `WINDOWED`, `NOCANVAS`.

Licences: Inter is OFL-1.1, Lucide is ISC, the photo of Earth (Apollo 17) is by NASA and in the public domain.

Iced drops about 1 frame in 7, because it fixes its queue at one frame. To see it without that, clone Iced at the commit in `app-iced/Cargo.toml`, set `desired_maximum_frame_latency` to 2 in `wgpu/src/window/compositor.rs`, and add this to `Cargo.toml`:

```toml
[patch."https://github.com/iced-rs/iced"]
iced = { path = "<the clone>" }
```
