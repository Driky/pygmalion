# UI toolkits for the editor: GPUI, egui, Iced, Xilem and Slint

Research for [#19](https://github.com/Driky/pygmalion/issues/19), written 2026-12-21. Versions move monthly: recheck before relying on this after about a month.

**[ran]** marks something I ran. Everything else was read in source code, docs or licence texts. **[inferred]** marks my own reasoning.

## Short answer

- **egui, Iced and Slint can show our wgpu frames without a CPU copy**, on macOS and Linux **[ran]**, and through the same wgpu code on Windows (read only).
- **GPUI can do it on macOS only**, through a native view **[ran]**. On Linux and Windows it must copy frames through the CPU.
- **Xilem needs a small patch** to its window crate **[ran]**, and calls itself alpha.
- **Version match with `vello_gpu` 0.5.0 (wgpu 30)**: egui, Slint and Xilem match in published releases. Iced matches only on its unreleased main branch.
- **Skia can share too**: it drew straight into a wgpu texture shown by egui on macOS **[ran]**.
- **Recommendation**: prototype **egui** first and **Iced** second. Slint replaces Iced if its licence is acceptable, which is a question for the project owner. See [section 8](#8-what-this-means-for-the-choice).

| | GPUI | egui | Iced | Xilem | Slint |
|---|---|---|---|---|---|
| No CPU copy: macOS | Native view **[ran]** | Yes **[ran]** | Yes **[ran]** | Patched **[ran]** | Yes **[ran]** |
| No CPU copy: Linux | No | Yes **[ran]** | Yes **[ran]** | Patched, not run | Yes **[ran]** |
| No CPU copy: Windows | No | Yes, not run | Yes, not run | Patched, not run | Yes, not run |
| Published release on wgpu 30 | Does not apply | Yes | **No** (0.14.0 is on 27) | Yes | Yes, "unstable" feature |
| Free custom drawing | Yes | Yes | Yes | Yes | **No canvas API** |
| Accessibility | Yes | Yes | **No** | Yes | Yes |
| Native menu bar | Yes | Not found | Not found | Not found | Yes |
| Licence | Apache-2.0 | MIT or Apache-2.0 | MIT | Apache-2.0 | GPLv3, royalty-free or paid |
| Own description | Pre-1.0 | "interfaces are still in flux" | "experimental software" | "alpha state" | Stable 1.x |

## 1. What was read and run

| Toolkit | Published release | Main branch read |
|---|---|---|
| GPUI | [0.3.0](https://crates.io/crates/gpui/0.3.0), 2026-12-09 | [a923622][gpui], 2026-12-20 |
| egui | [0.38.1](https://crates.io/crates/egui/0.38.1), 2026-12-15 | [74e4dac][egui], 2026-12-17 |
| Iced | [0.14.0](https://crates.io/crates/iced/0.14.0), 2025-12-07 | [1778a67][iced], 2026-12-11 |
| Xilem and Masonry | [0.5.0](https://crates.io/crates/xilem/0.5.0), 2026-12-03 | [981483d][xilem], 2026-12-21 |
| Slint | [1.19.1](https://crates.io/crates/slint/1.19.1), 2026-11-24 | [e2d79cf][slint], 2026-12-21 |

GPUI findings build on the [GPUI research](https://github.com/Driky/pygmalion/blob/research/gpui-viability/docs/research/gpui-viability.md), and renderer findings on the [rendering research](https://github.com/Driky/pygmalion/blob/research/rendering-and-export/docs/research/rendering-and-export.md).

**The test programs [ran].** One shared crate draws a Scene with `vello_gpu` 0.5.0 into an `Rgba8Unorm` texture every frame: 60 labelled Nodes, 100 curved Edges, with rotation, scaling and group fades. Each toolkit shows that texture beside a panel, and draws a red outline over one moving Node. Each run: 2 s warm-up, 8 s animated, a capture, then 5 s idle. No pixels pass through the CPU while animating.

- **macOS**: Apple M4 Pro, macOS 27.2.1, 60 Hz display at 2x scale, Rust 1.100.0, release build, Metal.
- **Linux**: Debian 13 container on the same machine (ARM), virtual X11 display, Rust 1.100.1, Vulkan through the **software** driver llvmpipe. It proves that the route works, and says nothing about speed or real drivers.
- **Versions**: published egui 0.38.1 and Slint 1.19.1. Iced, Xilem and GPUI from the main commits above.
- **Windows**: nothing was run.

## 2. GPU sharing

### How each one does it

| Toolkit | Route | Who owns the GPU device |
|---|---|---|
| egui | [`register_native_texture`][egui-tex] shows a texture as an image. [`CallbackTrait`][egui-cb] draws inside egui's own pass | Either side: [`WgpuSetup::Existing`][egui-setup] accepts ours |
| Iced | [`shader` widget][iced-shader] with a [`Primitive`][iced-prim] that receives the device, queue and render pass | Iced only. It [requests one optional feature][iced-dev], and I found no way to ask for more |
| Slint | [`Image::try_from(wgpu::Texture)`][slint-tex], or draw under or over the UI | Either side: [`WGPUConfiguration::Manual`][slint-manual] accepts ours, and automatic mode takes required features |
| Xilem | None in the published window crate, see below | Masonry. It [hands over its device][xilem-ready] |
| GPUI | macOS: [`NativeView`][gpui-nv] with our own wgpu surface in it. Elsewhere: [a new image each frame][gpui-img] | Separate devices |

Notes:

- **Iced's fixed device** matters later: video frames may need extra device features. A [pull request for one such feature](https://github.com/iced-rs/iced/pull/3498) is open.
- **Iced needs shared state to be thread-safe.** A `vello_gpu` scene is not, so it had to sit behind a lock **[ran]**.
- **Slint takes only `Rgba8Unorm` and `Rgba8UnormSrgb`** textures. egui documents `Rgba8Unorm`. Neither is a wide-gamut or HDR path.
- **Xilem**: Masonry has a [placeholder for external content][xilem-ext], but its [paint code only ever produces its own scene][xilem-paint], and the helper used by the window crate skips placeholders. The drawing layer below it, `imaging_wgpu`, gained [texture binding in 0.0.3](https://crates.io/crates/imaging_wgpu/0.0.3) (2026-12-01). I added about seven lines to `masonry_winit` to reach it, and it worked. The alternative is to write our own window host around Masonry.
- **GPUI**: the native view exists in 0.3.0 as well as main. The [request to share a wgpu texture](https://github.com/zed-industries/gpui/issues/11) concerns the opposite direction and is still open.

### Results on macOS **[ran]**

| Toolkit | Canvas in pixels | Frames per second | Median / 99th percentile gap | Process CPU | Idle CPU |
|---|---|---|---|---|---|
| egui 0.38.1 | 3571 x 2256 | 59.4 | 16.67 / 17.38 ms | 37% | 0.11% |
| Iced main | 3570 x 2256 | 59.2 | 16.68 / 17.33 ms | 38% | 0.13% |
| Slint 1.19.1, FemtoVG | 3570 x 2256 | 56.0 (one 0.6 s stall) | 16.68 / 17.60 ms | 38% | 0.12% |
| Slint 1.19.1, Skia | 3570 x 2256 | 59.9 | 16.66 / 17.47 ms | 37% | 0.12% |
| Masonry main, patched | 3570 x 2256 | 59.6 | 16.71 / 21.00 ms | 42% | 0.04% |
| GPUI main, native view | 3570 x 2256 | 60.0 | 16.67 / 17.73 ms | 35% | 0.02% |

- About 5 ms of CPU per frame was `vello_gpu` preparing the Scene, the same in every toolkit. **The toolkit is not the bottleneck at this size.**
- These are single runs, limited to 60 Hz, near 4K (8.05 million pixels against 8.3). Treat small differences as noise.
- Captured images showed rotation, scaling, group fade and text correctly. The toolkit's outline sat on the Node in every capture.
- **That does not prove frame-exact alignment.** The Node moved slowly. In GPUI the canvas and the outline are separate layers, and the [earlier research](https://github.com/Driky/pygmalion/blob/research/gpui-viability/docs/research/gpui-viability.md) warns that they may drift by a frame or two. In the other four, one pass draws both.

On Linux, egui, Iced and Slint all displayed the same Scene correctly through Vulkan **[ran]**.

### wgpu versions: who keeps pace

The toolkit, `vello_gpu` and our compositor must use the same major wgpu version to pass textures as plain wgpu types.

| | wgpu 30 (released [2026-07-01](https://github.com/gfx-rs/wgpu/releases/tag/v30.0.0)) | wgpu 31 (released [2026-12-04](https://github.com/gfx-rs/wgpu/releases/tag/v31.0.0)) |
|---|---|---|
| egui | 0.36.0, 2026-08-05: 35 days | [Open pull request](https://github.com/emilk/egui/pull/9018) |
| Slint | 1.18.0, 2026-09-16: 77 days | On main since 2026-12-06, beside 30 |
| **`vello_gpu`** | **0.3.0, 2026-10-02: 93 days** | [Open pull request](https://github.com/linebender/vello/pull/2136) |
| Xilem | 0.5.0, 2026-12-03: 155 days | Not found |
| Iced | On main since 2026-10-03, **unreleased** | Not found |

Release dates and requirements come from the crates.io pages, main-branch dates from each repository's history.

- **`vello_gpu` sets the pace, not the toolkit.** egui moved 58 days earlier than `vello_gpu` last time. During such a gap we stay on the older egui.
- **Slint supports two wgpu versions at once**, which softens that gap. But the feature is [documented as removable in minor releases][slint-unstable], and on main only its Skia and Vello renderers still support 30.
- **Iced 0.14.0 needs wgpu 27.** The last matching Vello crate is the old `vello_hybrid` 0.0.6 (2026-01). Published Iced and current `vello_gpu` do not fit.
- **`vello_gpu` itself is unstable.** Its drawing API on main already differs from 0.5.0, two weeks old: code written from main did not compile against 0.5.0 **[ran]**.
- **[inferred]** With mismatched versions, a texture could still be passed through its raw Metal, Vulkan or Direct3D handle. That means unsafe code per platform. Not tested.

### Skia

**[ran]** `skia-safe` 0.159.0 (Ganesh on Metal, prebuilt binaries) drew 60 rotating labelled boxes, some faded as a group, straight into a wgpu texture that egui displayed at about 60 fps. It uses the raw device, queue and texture behind wgpu, so any toolkit that gives access to its wgpu device can do the same **[inferred]**.

- wgpu must first consider the texture initialised, so the test cleared it once.
- Vulkan and Direct3D 12 need separate unsafe code. Slint ships [all three variants][slint-skia], which shows it is possible. Do not copy that code: it carries Slint's licences.
- On Vulkan, Skia must also [return the image in the layout wgpu expects][slint-vk].

## 3. Custom widgets and the Timeline

**[ran]** A dense stand-in for the Timeline: 40 rows, 1,000 labelled clips and 4,000 diamond Keyframes, all visible and all moving every frame, in a 1900 x 1128 point window.

| Toolkit | How it was built | Frames per second | Process CPU |
|---|---|---|---|
| egui | Painter calls | 59.5 to 59.9 | 28 to 29% |
| Iced | `canvas` widget | 59.8 to 59.9 | 35% |
| GPUI | `canvas` element | 60.0 | 35% |
| Masonry | Custom widget | 59.8 | 48% |
| Slint, Skia | One element per clip and Keyframe | 59.8 to 59.9 | 62% |
| Slint, FemtoVG | Same | 59.9 to 60.0 | 71%, memory grew from 98 to 461 MB |

All of them keep up, without optimisation. Dragging and snapping were not built.

- **egui** has the closest real example. Rerun's [time panel](https://github.com/rerun-io/rerun/tree/main/crates/panels/re_time_panel) is a zoomable, many-row timeline in egui, under MIT or Apache-2.0, so it may be studied and reused.
- **Iced** and **GPUI** give full control over drawing and input in a custom widget. In Iced, drag state lives in the widget and changes travel as messages.
- **Slint** has no way to draw freely from Rust: the [canvas API request](https://github.com/slint-ui/slint/issues/432) has been open since 2021. A Timeline is built from Slint elements, or drawn by our own renderer into a texture, with Slint handling only input **[inferred]**. The second way also loses Slint's text editing and accessibility inside the Timeline.
- **Xilem** needs a hand-written Masonry widget. That API works but is young.

## 4. Desktop basics

Read, not run, except high-density display (2x), which worked in all five **[ran]**.

| | GPUI | egui | Iced | Xilem | Slint |
|---|---|---|---|---|---|
| Input methods (IME) | [Yes](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/input.rs#L26) | [Yes](https://github.com/emilk/egui/blob/74e4dac7ac472446af76e8e6ec85581bb777fdfb/crates/egui-winit/src/lib.rs#L771) | [Since 0.14](https://github.com/iced-rs/iced/pull/2777) | [Yes](https://github.com/linebender/xilem/blob/981483df8e18f83476568cb909c09c7937019ecf/masonry_winit/src/convert_winit_event.rs#L21) | [Yes](https://github.com/slint-ui/slint/blob/e2d79cf72bb954d76a202c8427e481a32e966432/CHANGELOG.md) |
| Right-to-left text | Not checked | [Not handled yet](https://github.com/emilk/egui/blob/74e4dac7ac472446af76e8e6ec85581bb777fdfb/crates/epaint/src/text/unicode.rs#L15) | Not checked | Through [Parley](https://github.com/linebender/parley) | Not checked |
| Screen readers | [AccessKit](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/docs/src/app/accessibility.md) | [AccessKit, on by default](https://github.com/emilk/egui/blob/74e4dac7ac472446af76e8e6ec85581bb777fdfb/docs/accessibility.md) | [Open since 2020](https://github.com/iced-rs/iced/issues/552), [draft only](https://github.com/iced-rs/iced/pull/3111) | [AccessKit](https://github.com/linebender/xilem/blob/981483df8e18f83476568cb909c09c7937019ecf/xilem/README.md) | Yes, AccessKit feature |
| Native menus | [Yes](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/app.rs#L3225) | In-window only | None found | None found | Yes, `MenuBar` |
| Shortcuts | [Key bindings](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/app.rs#L3042) | [Shortcut checks](https://github.com/emilk/egui/blob/74e4dac7ac472446af76e8e6ec85581bb777fdfb/crates/egui/src/input_state/mod.rs#L765) | [Raw key events](https://github.com/iced-rs/iced/blob/1778a675d3183f40c2e7cc2ab3234fe03cdba734/futures/src/keyboard.rs) | Raw key events | `KeyBinding`, linked to menus |
| Several windows | Yes | [Yes](https://github.com/emilk/egui/tree/74e4dac7ac472446af76e8e6ec85581bb777fdfb/examples/multiple_viewports) | [Yes](https://github.com/iced-rs/iced/tree/1778a675d3183f40c2e7cc2ab3234fe03cdba734/examples/multi_window) | [Yes](https://github.com/linebender/xilem/blob/981483df8e18f83476568cb909c09c7937019ecf/xilem/examples/multiple_windows.rs) | Yes |

- Where native menus are missing, the separate `muda` crate, which Slint uses, is the likely route. I did not test it with egui or Iced.
- **A custom Timeline is invisible to screen readers in every toolkit** unless we describe it ourselves. In Iced there is currently nothing to describe it to.

## 5. Look, redraw and idle cost

- **GPUI**: detailed styling per element, and a rich component library in [GPUI Kit](https://github.com/longbridge/gpui-kit). The shortest path to a polished look.
- **egui**: colours, spacing, fonts and shapes can be changed, and everything can be custom-painted. ["Native looking interface" is listed as a non-goal](https://github.com/emilk/egui/blob/74e4dac7ac472446af76e8e6ec85581bb777fdfb/README.md), and the default look is that of a developer tool. Layout is weaker by design: sizes are only known after a pass, so some layouts settle a frame late.
- **Iced**: each widget takes a style, and themes are plain Rust. Fewer ready-made widgets than GPUI Kit, and none for docking beyond split panes.
- **Slint**: a design language of its own (`.slint` files) with live preview. Strong styling, but the UI is written in a second language.
- **Xilem**: styling through properties, with a small widget set.

**Redraw.** egui rebuilds the whole interface each time it repaints, and [estimates 1 to 2 ms per frame](https://github.com/emilk/egui/blob/74e4dac7ac472446af76e8e6ec85581bb777fdfb/README.md) for most cases. The others keep a widget tree, and Iced redraws only when needed [since 0.14](https://github.com/iced-rs/iced/pull/2662). During playback every toolkit redraws each frame, so this matters most when editing.

**Idle.** All five stopped drawing and used 0.02 to 0.13% CPU **[ran]**.

## 6. Risk

| | Releases | Main contributors | Comparable apps |
|---|---|---|---|
| GPUI | 14 months between the last two, about 25 commits a day | Zed's company | Zed. Five of the six closest apps run a fork or patch ([earlier research](https://github.com/Driky/pygmalion/blob/research/gpui-viability/docs/research/gpui-viability.md)) |
| egui | About every 1 to 2 months, with breaking changes | Emil Ernerfeldt: 169 of 386 commits in six months | [Rerun](https://github.com/rerun-io/rerun): own wgpu renderer [inside egui](https://github.com/rerun-io/rerun/blob/main/ARCHITECTURE.md), on egui 0.38 and wgpu 30 |
| Iced | 15 months, then more than 12 so far | Héctor Ramón: 454 of 486 commits in six months | [Sniffnet](https://github.com/GyulyVGC/sniffnet) on 0.14. [Halloy](https://github.com/squidowl/halloy) and [COSMIC](https://github.com/pop-os/libcosmic) on their own forks |
| Xilem | 13 months between 0.4 and 0.5. 66 commits in six months | Olivier Faure: 33 of 66 | None found |
| Slint | About every 2 months, stable 1.x | A company, 3,890 commits in six months | [LibrePCB](https://github.com/LibrePCB/LibrePCB), a circuit board editor. Its own [demos](https://github.com/slint-ui/slint/tree/e2d79cf72bb954d76a202c8427e481a32e966432/demos) are mostly devices and dashboards |

- **egui** is closest to our case: Rerun is a commercial-grade viewer with its own renderer and a timeline, by the company that [sponsors egui](https://github.com/emilk/egui/blob/74e4dac7ac472446af76e8e6ec85581bb777fdfb/README.md). That ties egui's direction partly to Rerun's needs **[inferred]**.
- **Iced's next version** (0.15) has [124 issues closed and 11 open](https://github.com/iced-rs/iced/milestones), with no date. Its main branch depends on [its own git forks of `winit` and `cosmic-text`](https://github.com/iced-rs/iced/blob/1778a675d3183f40c2e7cc2ab3234fe03cdba734/Cargo.toml#L248), which must be published or replaced before a normal release.
- **Copyleft in the test programs' dependencies** **[ran]**, from declared licences on the three platforms: none in egui, Iced or Masonry. `self_cell` offers "Apache-2.0 OR GPL-2.0-only", so choose Apache-2.0. GPUI on macOS has `option-ext` (MPL-2.0, allowed) and a build-time MPL tool. Slint's own crates are below.
- Halloy and LibrePCB are GPL-3.0, and COSMIC's library is MPL-2.0. Do not copy from the GPL ones.

## 7. Slint's licences

Not legal advice. Slint offers [three licences](https://github.com/slint-ui/slint/blob/e2d79cf72bb954d76a202c8427e481a32e966432/README.md#license), of which we choose one.

| | GPLv3 | [Royalty-free 2.0][slint-rf] | [Paid][slint-paid] |
|---|---|---|---|
| Fits Pygmalion | No, ruled out by the map | Possibly | Yes, at a cost |
| Cost | Free | Free | Per developer seat, see [pricing](https://slint.dev/pricing) |
| Main duty | Whole app under GPL | Show an "About Slint" widget, or a badge on a public web page | A seat for everyone who develops the app |

What the royalty-free text says:

- Desktop use is allowed, including selling the app. Our own source can stay Apache-2.0 or MIT, as [Slint's FAQ confirms](https://github.com/slint-ui/slint/blob/e2d79cf72bb954d76a202c8427e481a32e966432/FAQ.md#can-i-keep-my-own-code-under-a-permissive-license-such-as-mit).
- **The app may not expose Slint's APIs**, "in part or in total". This would limit a future plugin system that lets plugins build UI.
- **No embedded use**, defined as a computer "designed to perform a specific task within a larger mechanical or electrical system".
- **Slint cannot be distributed on its own** under this licence.

What that means for us:

- **It is not an open-source licence** **[inferred]**: it restricts the field of use. The combined app would not be fully permissive, even though our code is.
- Anyone who forks Pygmalion must [choose their own Slint licence](https://github.com/slint-ui/slint/blob/e2d79cf72bb954d76a202c8427e481a32e966432/FAQ.md#scenario-what-happens-if-my-application-is-open-source-eg-under-mit-forked-by-a-different-person-and-then-redistributed).
- Linux distributions that accept only free software would probably have to ship it under the GPL **[inferred]**.
- Slint [pledges](https://github.com/slint-ui/slint/blob/e2d79cf72bb954d76a202c8427e481a32e966432/CONTRIBUTING.md) to keep both an open-source and a royalty-free licence. A pledge is not a contract term.
- **The paid licence changed on 2026-12-12**, from version 3.0 (in 1.19.1) to 4.0 (on main), and now refers to [general terms](https://slint.dev/legal/gtc/1.0) with seats and audits. The royalty-free text stayed at 2.0.

## 8. What this means for the choice

**Options**

| Option | For | Against |
|---|---|---|
| **A. egui** | Shares frames everywhere, in published versions. First to release on wgpu 30. Rerun proves the pattern, timeline included. Accessible. Permissive | The look needs real work. Breaking releases. Right-to-left text and native menus missing. Layout limits |
| **B. Iced** | Shares frames everywhere. Strong control over look and custom drawing. MIT | Needs an unreleased version. No accessibility. No choice of GPU device features. One main author |
| **C. Slint** | Shares frames everywhere. Most stable and complete: menus, shortcuts, accessibility, regular releases | Licence. No free drawing, so the Timeline is awkward. Second language. wgpu support is marked unstable |
| **D. GPUI** | Most polished components. Smooth. Accessible, native menus | No sharing on Linux and Windows, so two canvas paths. Canvas and handles are separate layers. Breaks often |
| **E. Xilem** | Same family as `vello_gpu`. Clean architecture | Alpha, needs a patch, few widgets, slow pace, no comparable app |

**Recommendation: A, egui, as the leading candidate**, because it is the only one that passes the deciding question on all three platforms with published, permissively licensed versions, and also has accessibility and a comparable app. The version match alone is not the reason: Slint and Xilem match too, and the match will lapse for weeks at each wgpu release.

**Prototype these two in [#7](https://github.com/Driky/pygmalion/issues/7):**

1. **egui**, to answer its real doubt: can it look and feel like a commercial editor? Style it seriously, rather than testing only the canvas.
2. **Iced (main)**, the strongest contrast on look and structure that still shares frames everywhere. Choosing it means accepting no accessibility for now and waiting for 0.15.

If the owner accepts Slint's royalty-free terms, **test Slint instead of Iced**: it is the more finished product. In that case, include the Timeline in the prototype.

GPUI returns as a candidate only if CPU copies on Linux and Windows are acceptable. Xilem is worth another look in a year.

**Whichever wins**

- Keep the compositor independent of the toolkit: it accepts a wgpu device and returns a texture. The shared test crate worked that way in all five.
- Pin the toolkit, wgpu and `vello_gpu` together, and upgrade them as one planned task.
- Test fast pan and zoom with handles on top, plus a real Windows and a real Linux GPU, before promising either platform.

## 9. Not verified

- Anything on Windows, and any real Linux GPU or Wayland. Linux ran only with a software driver under X11.
- GPUI and Masonry on Linux. Published Masonry 0.5.0 (main was patched), and published GPUI 0.3.0 with this test.
- Skia sharing on Vulkan or Direct3D 12, and in any toolkit window other than egui.
- Input methods, screen readers, menus, shortcuts and several windows: read, not tried.
- Frame-exact alignment under fast motion, window resizing, more than one display, refresh rates above 60 Hz, and colour accuracy.
- Transparent canvases: the test Scene was opaque. Toolkits differ on premultiplied alpha, so check this before relying on it.
- The cause of Slint's memory growth with FemtoVG, seen in both Timeline runs, and of its single stall.
- Whether `muda` menus work well with egui or Iced.
- Licence checks use declared metadata only. Slint's terms need a lawyer's reading before a commercial release.

[gpui]: https://github.com/zed-industries/gpui/tree/a923622dad256b17ee2b95f64d7d847f510754cd
[egui]: https://github.com/emilk/egui/tree/74e4dac7ac472446af76e8e6ec85581bb777fdfb
[iced]: https://github.com/iced-rs/iced/tree/1778a675d3183f40c2e7cc2ab3234fe03cdba734
[xilem]: https://github.com/linebender/xilem/tree/981483df8e18f83476568cb909c09c7937019ecf
[slint]: https://github.com/slint-ui/slint/tree/e2d79cf72bb954d76a202c8427e481a32e966432
[egui-tex]: https://github.com/emilk/egui/blob/74e4dac7ac472446af76e8e6ec85581bb777fdfb/crates/egui-wgpu/src/renderer.rs#L870
[egui-cb]: https://github.com/emilk/egui/blob/74e4dac7ac472446af76e8e6ec85581bb777fdfb/crates/egui-wgpu/src/renderer.rs#L88
[egui-setup]: https://github.com/emilk/egui/blob/74e4dac7ac472446af76e8e6ec85581bb777fdfb/crates/egui-wgpu/src/setup.rs#L61
[iced-shader]: https://github.com/iced-rs/iced/blob/1778a675d3183f40c2e7cc2ab3234fe03cdba734/widget/src/shader.rs
[iced-prim]: https://github.com/iced-rs/iced/blob/1778a675d3183f40c2e7cc2ab3234fe03cdba734/wgpu/src/primitive.rs#L14
[iced-dev]: https://github.com/iced-rs/iced/blob/1778a675d3183f40c2e7cc2ab3234fe03cdba734/wgpu/src/window/compositor.rs#L169-L187
[slint-tex]: https://github.com/slint-ui/slint/blob/e2d79cf72bb954d76a202c8427e481a32e966432/internal/core/graphics/wgpu_30.rs#L118
[slint-manual]: https://github.com/slint-ui/slint/blob/e2d79cf72bb954d76a202c8427e481a32e966432/internal/core/graphics/wgpu_30.rs#L97
[slint-unstable]: https://github.com/slint-ui/slint/blob/e2d79cf72bb954d76a202c8427e481a32e966432/api/rs/slint/lib.rs#L577
[slint-skia]: https://github.com/slint-ui/slint/tree/e2d79cf72bb954d76a202c8427e481a32e966432/internal/renderers/skia/wgpu_30_surface
[slint-vk]: https://github.com/slint-ui/slint/blob/e2d79cf72bb954d76a202c8427e481a32e966432/internal/renderers/skia/wgpu_30_surface/vulkan.rs
[slint-rf]: https://github.com/slint-ui/slint/blob/e2d79cf72bb954d76a202c8427e481a32e966432/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md
[slint-paid]: https://github.com/slint-ui/slint/blob/e2d79cf72bb954d76a202c8427e481a32e966432/LICENSES/LicenseRef-Slint-Software-4.0.md
[xilem-ready]: https://github.com/linebender/xilem/blob/981483df8e18f83476568cb909c09c7937019ecf/masonry_winit/src/app_driver.rs#L111
[xilem-ext]: https://github.com/linebender/xilem/blob/981483df8e18f83476568cb909c09c7937019ecf/masonry_core/src/app/visual_layers.rs#L86
[xilem-paint]: https://github.com/linebender/xilem/blob/981483df8e18f83476568cb909c09c7937019ecf/masonry_core/src/passes/paint.rs#L283
[gpui-nv]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/window/native_view.rs
[gpui-img]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/window.rs#L5764
