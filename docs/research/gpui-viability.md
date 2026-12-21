# GPUI viability for an animated diagram editor

Research for [#3](https://github.com/Driky/pygmalion/issues/3), written 2026-12-21. It changes quickly: recheck before relying on it after about a month.

## Short answer

GPUI is **fit for the editor's window**: panels, Timeline, property editing, input and overlays. It is **a poor fit as the engine that draws and exports the diagram**. It cannot rotate or scale an element, fade a group as one object, clip to a shape, or export transparency, and its offscreen rendering is a testing tool. It can show frames made by another renderer, on all three platforms, at a cost that looks affordable.

## What was read

| Name here | Source | Date |
|---|---|---|
| `main` | [zed-industries/gpui@a923622][main] | 2026-12-20 |
| `0.3.0` | [published crate](https://crates.io/crates/gpui/0.3.0), tag `v0.3.0` = [531fd5d][v030] | 2026-12-09 |
| Zed | [zed-industries/zed@424843e][zed] | 2026-12-20 |

GPUI no longer lives in the Zed repository. Zed [switched to the standalone repository](https://github.com/zed-industries/zed/commit/2b464f8cac) on 2026-12-09 and [pins it by git revision](https://github.com/zed-industries/zed/blob/424843ec7fd80495be12ed3d7daaa4f4dbc4dacf/Cargo.toml#L508). Older articles that point at `zed/crates/gpui` are out of date.

Claims marked **[tested]** come from small throwaway programs run on one machine (Apple M4 Pro, macOS 27.2.1, Rust 1.100.1) against `main`. The rest is from reading source or docs.

## 1. Custom drawing

Drawing happens in a [`canvas` element][canvas] or a custom `Element`, through `Window::paint_*` methods. The complete set of things GPUI can draw is the [`Primitive` enum][primitive]: shadow, rectangle, path, underline, two kinds of glyph sprite, image sprite, surface, native view. There is no way for an app to add a primitive or a shader. The README mentions a "custom shaders" example, but [the examples folder](https://github.com/zed-industries/gpui/tree/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/examples) has none.

| Need | Support | Detail |
|---|---|---|
| Paths | Good | [`PathBuilder`][path]: lines, quadratic and cubic Béziers, arcs, polygons, fill rules |
| Strokes | Good | Width, caps, joins, miter limit, [dashes][path]. One width per path |
| Path transforms | Good | [Translate, scale, rotate or any 2D transform][path], applied to points on the CPU before painting |
| Gradients | Weak | [Linear, two stops][color], sRGB or Oklab. No radial, conic or multi-stop |
| Element transforms | **Missing** | [Only SVG sprites take a transform][transform]. [Glyphs are always painted untransformed][glyph]. Users have [asked for it][d406]; a maintainer agreed on 2026-12-18 that it is a gap but has no time for it |
| Clipping | Weak | [Rectangles only][mask]. Images also get rounded corners |
| Group opacity | **Missing** | Opacity is [multiplied into each primitive's colour][opacity], and only elements can set it, not canvas code. Overlapping children show through each other **[tested]** |
| Blend modes, blur | Missing | [Multiply][d372] and [backdrop blur][d374] are open proposals. Shadows do have blur |
| Text | Good when upright | Full shaping, wrapping and fallback. [Rasterised per font size][glyph] and cached, so zooming re-rasterises glyphs |
| Images, SVG | Good | [`paint_image`][image]: PNG, JPEG, WebP, GIF, SVG and more. Axis-aligned only |
| Zoom and pan | Input only | [Pinch events][pinch] and scrolling exist. There is no camera: the app maps every coordinate itself |

Rotating a labelled box is therefore possible for the outline (as a path) but not for its text, border style, shadow or image. All these gaps are in both `0.3.0` and `main`.

## 2. Offscreen rendering and external renderers

### Rendering offscreen and reading frames back

It works, with limits:

- `gpui_platform::current_headless_renderer()` returns a renderer that [draws a scene to a texture and returns BGRA pixels][headless-trait]. No window is needed.
- Platforms: macOS and Linux in [`0.3.0`][headless-030]. [Windows was added after that release][headless-main] and is unpublished.
- It is gated as a test tool. In `0.3.0` it needs the `test-support` or `bench-support` feature. On `main` it has its own `headless-renderer` feature, but [`HeadlessAppContext`][headless-ctx], needed for ordinary elements and text, and [`Window::render_to_image`][render-image] still need `test-support`. That context runs on a simulated test platform.
- [Output is always opaque, on black][opaque] **[tested]**. Transparent video or PNG needs a patch or a workaround.
- There is no supported call to capture a normal window's frame in a release build.

Measured on `main`, macOS **[tested]**:

| Case | Render and readback, per frame |
|---|---|
| 1080p, 200 paths | 6.2 ms |
| 1080p, 2,000 paths | 13.4 ms (plus 11.3 ms to build paths) |
| 4K, 2,000 paths | 22.4 ms (plus 11.5 ms to build paths) |
| 4K, small element tree with text, not on the main thread | 6.5 ms in total |

### Showing another renderer's output inside GPUI

| Route | macOS | Linux | Windows | Notes |
|---|---|---|---|---|
| New image each frame (`RenderImage` + [`paint_image`][image]) | Yes | Yes | Yes | Copies through the CPU. Release old frames with `drop_image` |
| [`paint_surface`][surface] | [One video format only][nv12] | [Ignored][wgpu-surface] | [Ignored][d3d-surface] | Format is 4:2:0 full-range YUV: halved colour detail and no alpha, so bad for thin coloured lines |
| [`NativeView`][native] | Yes | No | No | Embeds an `NSView`, which could host any Metal renderer (inferred, not tested). GPUI content can sit on top. The view is opaque and may trail its element by a frame or two |
| Shared GPU texture | No | No | No | The reverse, [GPUI drawing into a host's wgpu texture][i11], is an open request |

The image route added about 1.1 ms per frame at 1080p and 3.3 ms at 4K **[tested]**, over redrawing the same image. That is inside a 16.7 ms budget at 60 fps, but the renderer's own time and readback come on top, and it was measured offscreen with flat-colour frames. A [subtitle editor's author][d355] found the same route "far too slow" for 1080p60 and 4K30 video on Linux and Windows, so it needs its own test there.

## 3. Platforms

| | Graphics | State |
|---|---|---|
| macOS | Metal | Main platform. Shader build [targets macOS 12][mac]; no minimum is promised. A normal build needs full Xcode; the `runtime_shaders` feature avoids that **[tested]** |
| Linux | wgpu (Vulkan or OpenGL), Wayland and X11 | [Supported][linux]. No minimum distribution stated |
| Windows | Direct3D 11, DirectWrite | [Supported][windows]. No minimum version stated |

The project also lists FreeBSD, web and experimental iOS in its [README][readme]. It has [daily image comparisons](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/.github/workflows/visual.yml) on the three desktop platforms. Text comes from [a different engine on each platform](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui_platform/src/gpui_platform.rs), so frames drawn by GPUI **will not be pixel-identical across systems**.

Two features matter here and exist on macOS only: native views and surfaces.

## 4. Releases, stability and users

- **Pre-1.0, breaking changes expected**, [says the README][readme]. It tracks the latest stable Rust with no minimum-version promise.
- **Releases are irregular.** [0.2.2 came out on 2025-10-22 and 0.3.0 on 2026-12-09](https://crates.io/crates/gpui/versions), almost 14 months apart. A [release process](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/RELEASING.md) now exists; its sample command uses 0.4.0 and 2027-01-15, which is an example and not a promise.
- **Change is fast.** In the 12 days after `0.3.0`, `main` gained about 320 commits and [36 breaking-change notes](https://github.com/zed-industries/gpui/tree/a923622dad256b17ee2b95f64d7d847f510754cd/release_notes/breaking). Many touch custom backends only, but the screenshot type changed too. There is a [migration guide](https://gpui.rs/docs/reference/migrations/), and deprecated APIs stay for one release.
- **Do not count on the drawing gaps closing soon.** On 2026-12-18 a maintainer agreed with [element transforms][d406] and [blend modes][d372] without committing to either, and pointed [video frames][d355] at native views, which are macOS only.

The [awesome-gpui catalogue](https://github.com/zed-industries/awesome-gpui/tree/7e47f94/projects) lists 379 projects, 325 of them apps. Zed, Zed's Delta and [Longbridge Pro](https://longbridge.com/desktop) are commercial products. The six closest to Pygmalion are the useful evidence:

| App | What it is | How it uses GPUI |
|---|---|---|
| [Monocurl][monocurl] (MIT) | Animation environment | `gpui-ce` community fork. Own renderer, [frames pushed as images][monocurl-r] |
| [Tayf][tayf] (GPL-3.0: do not copy code) | Lottie viewer with MP4 export | Published 0.2.2. ThorVG renders, [frames pushed as images][tayf-r] |
| [Cap][cap] (mostly AGPL-3.0: do not copy code) | Screen recorder and video editor | Fork, [patched so surfaces accept BGRA][cap-r]. Own wgpu renderer |
| [OpenCut][opencut] (no licence declared: do not copy code) | Video editor | Pinned `main`, [with a patched Apple crate][opencut-r]. Exports by capturing headless GPUI |
| [GVE][gve] (Apache-2.0) | Video from code | Vendored GPUI copy. Exports by capturing headless GPUI |
| [Rovar][rovar] (MIT) | Figma-like editor | Its author's own fork, [gpui-fusion](https://github.com/cradiy/gpui-fusion), with added effects |

**Five of the six run a forked, vendored or patched GPUI.** The one on the plain published crate brings its own renderer. OpenCut and GVE show that exporting through GPUI can work, at the price of carrying patches.

## 5. Licences

The map requires a permissive licence and no GPL.

- **GPUI and its crates: Apache-2.0**, in the [repository](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/LICENSE-APACHE) and on crates.io. Apache-2.0 or MIT/Apache dual both remain open to Pygmalion; GPUI's own code keeps Apache-2.0 terms, including its notices.
- **Dependencies: no GPL-only crate** in the resolved trees for macOS (330 packages), Linux (392) and Windows (303) **[tested]**, from declared licence metadata. Points to note:
  - `option-ext` is MPL-2.0, linked on macOS through `zed-font-kit`. MPL covers that crate's own files, not the app; Zed [accepts it too](https://github.com/zed-industries/zed/blob/424843ec7fd80495be12ed3d7daaa4f4dbc4dacf/script/licenses/zed-licenses.toml).
  - `cbindgen` is MPL-2.0 but only runs at build time.
  - `self_cell` is "Apache-2.0 OR GPL-2.0-only": choose Apache-2.0.
  - The rest is MIT, Apache-2.0, BSD, ISC, Zlib and Unicode-3.0.
- **Bundled fonts** (IBM Plex Sans, Lilex) have [their own licences](https://github.com/zed-industries/gpui/tree/a923622dad256b17ee2b95f64d7d847f510754cd/assets/fonts).
- **Zed's own crates are mostly GPL and off limits**: 212 crates in the Zed repository declare GPL, including [`ui`](https://github.com/zed-industries/zed/blob/424843ec7fd80495be12ed3d7daaa4f4dbc4dacf/crates/ui/Cargo.toml#L6), `ui_input`, `theme`, `component`, `icons`, `settings`, `editor` and `markdown`. Do not copy from them either, including through a coding agent. `gpui_tokio` is Apache-2.0.

### Component libraries

| Library | Licence | State on 2026-12-21 |
|---|---|---|
| [GPUI Kit](https://github.com/longbridge/gpui-kit) (`gpui-component`) | Apache-2.0; Lucide icons under their own notice | 1.1.0 released today, about weekly releases, 75+ components with docks, tables, inputs and charts. Used in Longbridge Pro. The clear first choice |
| [Base GPUI](https://github.com/LukeTandjung/base-gpui) | MIT | Unstyled; last push 2026-09-29 |
| [Bezel](https://github.com/crabtalk/bezel) | MIT | Active, young |
| [guise](https://github.com/wess/guise) | MIT | Last push 2026-11-03 |
| [adabraka-ui](https://github.com/Augani/adabraka-ui) | MIT | Last push 2026-02-19 |
| [ferrum-flow](https://github.com/tu6ge/ferrum-flow), [gpui-flow](https://github.com/pacifio/gpui-flow) | Apache-2.0, MIT | Node editors; quiet since June and March. References only |
| [gpui-whiteboard](https://github.com/packetThrower/gpui-whiteboard) | MIT | Pan-and-zoom canvas, one month old. Reference only |

GPUI Kit's own tree (472 packages on macOS, 582 on Linux) has the same licence picture **[tested]**. It [pins `gpui = "=0.3.0"`](https://github.com/longbridge/gpui-kit/blob/c274cb6927c17bf81ec9779e32e23ee24dd10e7b/Cargo.toml#L63), and unreleased GPUI [refuses two copies of itself in one build](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/release_notes/breaking/single-gpui-version.md). Using the Kit therefore means **the Kit decides when Pygmalion can upgrade GPUI**. Its optional `gpui-fast` backend is a separate fork; leave it off.

## 6. Not verified

- Anything on Linux or Windows was read, not run.
- Frame rate in a real window: all timings are offscreen, on one fast Mac, with simple content.
- `NativeView` hosting a custom Metal or wgpu renderer. The documented example is a web view.
- Whether colours in a window match exported frames on wide-gamut displays.
- Minimum macOS and Windows versions in practice: the docs decline to state them.
- Licences come from crate metadata. No legal review, and no file-by-file scan.
- The offscreen tests ran on `main`, not on 0.3.0. For 0.3.0, only a build was checked: GPUI Kit 1.1.0 with GPUI 0.3.0 compiles on macOS **[tested]**.

## 7. What this means for the waiting decisions

### Who draws the diagram

| Option | For | Against |
|---|---|---|
| **A. GPUI draws and exports it** | One drawing stack; least code at first; OpenCut and GVE do it | Conflicts with the settled "core independent of GPUI". No element transforms, group fades, shape clips or transparent export. Relies on `test-support`. Likely ends in a fork |
| **B. The core has its own renderer; GPUI shows its frames as images** | Preview, export and agent frames come from the same code. Works on published GPUI and all three platforms. Monocurl and Tayf do it | A second renderer to choose. CPU copy per frame. Speed on Linux and Windows unproven |
| **C. B, plus `NativeView` on macOS** | Avoids the copy | macOS only, second code path, resize lag |
| **D. Fork GPUI and add what is missing** | Full control | Permanent merge work against roughly 25 commits a day |

**Recommendation: B, keeping C as a later optimisation.** GPUI then draws the editor around and above the diagram: Timeline, panels, selection handles, guides, snapping lines. It follows from decisions already on the map: a GPUI-free core, headless agents and rendered frames. It also limits the damage if GPUI ever has to be replaced.

The renderer needs what GPUI lacks: transforms on any object, group opacity, shape clipping, richer gradients, transparent output, and one text engine on every platform.

### Whether to keep GPUI

**Recommendation: keep it, for the editor only.** If the wish is for the UI toolkit to be the diagram renderer as well, GPUI is the wrong choice.

### How to depend on it

**Recommendation:** published `gpui 0.3.0` with GPUI Kit, both pinned exactly; upgrades as planned tasks; all GPUI code in the editor crate. Add an automated licence check that rejects GPL.

### Prototype to run before the spec depends on B

Show a 60 fps animated diagram from the candidate renderer in a real GPUI window at 4K, with pan, zoom and GPUI-drawn selection handles on top. Watch frame time, memory growth, and whether handles stay locked to the diagram. Repeat on Linux and Windows before promising them.

[main]: https://github.com/zed-industries/gpui/tree/a923622dad256b17ee2b95f64d7d847f510754cd
[v030]: https://github.com/zed-industries/gpui/tree/v0.3.0
[zed]: https://github.com/zed-industries/zed/tree/424843ec7fd80495be12ed3d7daaa4f4dbc4dacf
[canvas]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/elements/canvas.rs
[primitive]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/scene.rs#L660
[path]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/path.rs#L27-L290
[color]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/color.rs#L746-L790
[transform]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/transformation.rs
[glyph]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/window.rs#L5540-L5600
[mask]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/scene.rs#L28
[opacity]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/window.rs#L4808
[image]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/window.rs#L5764
[pinch]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/interactive.rs#L699
[surface]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/window.rs#L5877
[nv12]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui_renderer_metal/src/metal_renderer.rs#L1235-L1239
[wgpu-surface]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui_renderer_wgpu/src/wgpu_renderer.rs#L1608-L1610
[d3d-surface]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui_renderer_d3d11/src/directx_renderer.rs#L985-L990
[native]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/window/native_view.rs
[headless-trait]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/platform.rs#L1711-L1738
[headless-030]: https://github.com/zed-industries/gpui/blob/v0.3.0/crates/gpui_platform/src/gpui_platform.rs#L107-L128
[headless-main]: https://github.com/zed-industries/gpui/pull/282
[headless-ctx]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/app/headless_app_context.rs
[render-image]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/window.rs#L3191
[opaque]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui_renderer_metal/src/metal_renderer.rs#L215-L218
[mac]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/docs/src/platforms/macos.md
[linux]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/docs/src/platforms/linux.md
[windows]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/docs/src/platforms/windows.md
[readme]: https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/README.md
[d406]: https://github.com/zed-industries/gpui/discussions/406
[d372]: https://github.com/zed-industries/gpui/discussions/372
[d374]: https://github.com/zed-industries/gpui/discussions/374
[d355]: https://github.com/zed-industries/gpui/discussions/355
[i11]: https://github.com/zed-industries/gpui/issues/11
[monocurl]: https://github.com/monocurl/monocurl
[monocurl-r]: https://github.com/monocurl/monocurl/blob/88babeff8bc601de55109cf2f336b12bed89acdb/crates/monocurl/src/viewport/scene_renderer.rs#L121
[tayf]: https://github.com/amr3k/tayf
[tayf-r]: https://github.com/amr3k/tayf/blob/90c19d7611a647453457dde601e4e81b8b43d604/src/ui/canvas.rs#L138
[cap]: https://github.com/CapSoftware/Cap
[cap-r]: https://github.com/CapSoftware/Cap/blob/7693f3bf733caef79c9bf920fca2c1071e08b143/apps/desktop-gpui/Cargo.toml#L393-L399
[opencut]: https://github.com/waterblower/opencut
[opencut-r]: https://github.com/waterblower/opencut/blob/4b0d95a03b164837c5dfa620c9d4a0ef6283cc02/rust/Cargo.toml#L78-L80
[gve]: https://github.com/ahmed-besic/gpui-videoeditor
[rovar]: https://github.com/cradiy/rovar
