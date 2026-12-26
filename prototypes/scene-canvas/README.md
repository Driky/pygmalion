# PROTOTYPE: animated Scene canvas in the editor

Throwaway code for [Animated Scene canvas in the editor](https://github.com/Driky/pygmalion/issues/7). Never merge it.

**Run it** (Rust 1.100.0, picked by `rust-toolchain.toml`): `cargo run --release -p app-egui`

Space plays and pauses, F fits the view, H hides the panels, T switches the light and dark interface, the arrows step one frame.
Scroll to pan, pinch or Cmd-scroll to zoom. Drag Elements, their corners and the round knob. Drag and stretch the bars on the Timeline.

| Folder | What it holds |
|---|---|
| `scene` | The Scene, its animation, the wgpu compositor with `vello_gpu`, the glow Effect, and the design shared by both editors. No UI toolkit |
| `app-egui` | The editor in egui |
| `bench` | Frame cost without a window, and single frames as pictures |
| `data` | The 30-Node reference Scene with its planned steps, exported by `export.js` from `prototype/plan-arrangement` |

Other modes: `cargo run --release -p app-egui -- measure` (frame times, takes over the screen for 90 s), `-- align`, `-- shot`, and `cargo run --release -p bench`.
Environment switches for `measure`: `QUICK`, `LATENCY`, `NOVSYNC`, `WINDOWED`, `NOCANVAS`.

Licences: Inter is OFL-1.1, Lucide is ISC, the photo of Earth (Apollo 17) is by NASA and in the public domain.
