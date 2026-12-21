# Offscreen rendering, video encoding and codec licensing for export

Research for [issue #4](https://github.com/Driky/pygmalion/issues/4), part of the [v1 map](https://github.com/Driky/pygmalion/issues/1). Everything here was checked on **2026-12-21**. Versions, prices and pool terms change, so check them again before relying on them.

Labels used below:

- **Text**: what a licence, spec or official document says.
- **Reading**: my interpretation. This is not legal advice.
- **Measured**: a throwaway test I ran on one machine (see [Measurements](#measurements)).
- **Not verified**: I could not confirm it from a primary source.

## Short answer

1. **Rendering**: two serious candidates can draw every frame without a window: `vello_cpu` (pure Rust) and Skia through `skia-safe`. On a diagram-like 1080p scene, both took under 3 ms per frame on one CPU thread and gave identical bytes on every run.
2. **Encoding on macOS**: the operating system already contains H.264, HEVC and ProRes encoders. Using them adds no codec library to ship. It has no AV1 encoder on the machine tested.
3. **GIF**: the best-known encoder, `gifski`, is AGPL, and the related `imagequant` library is GPL. The permissive route is the `gif` crate plus a permissive colour quantizer such as `quantette`.
4. **Licensing**: code licences are easy to satisfy if we avoid x264, x265, gifski and GPL builds of FFmpeg. Codec patents are a separate matter that no open-source licence solves. H.264 has a free tier for the first 100,000 units a year. HEVC has no comparable tier in its published overview.
5. **An unresolved point for a commercial product**: Apple's macOS licence limits its H.264 functionality to "personal and non-commercial use of a consumer". Many of our users would export for work.

## Rendering

### Comparison

| | `vello_cpu` | `vello_gpu` (was `vello_hybrid`) | `vello` (compute) | Skia (`skia-safe`) | `tiny-skia` | Direct `wgpu` |
|---|---|---|---|---|---|---|
| Version, date | 0.5.0, 2026-12-07 | 0.5.0, 2026-12-07 | 0.12.1, 2026-12-07 | 0.159.0, 2026-12-13 | 0.12.0, 2026-02-02 | 31.0.1, 2026-12-05 |
| Licence | Apache-2.0 OR MIT | Apache-2.0 OR MIT | Apache-2.0 OR MIT | MIT, over BSD-3-Clause Skia | BSD-3-Clause | MIT OR Apache-2.0 |
| Needs a GPU | No | Yes, no compute shaders | Yes, with compute shaders | No, GPU optional | No | Yes, or a software driver |
| Text | Draws positioned glyphs. Layout is separate | Same | Draws glyphs | Glyphs, shaping and paragraph layout | None | None |
| Own description of maturity | "solid", "most mature" of the three | "slightly less mature" than CPU | "alpha state", "experimental" | Long-established engine, bindings published as pre-releases | "more of a research project" | Graphics API, not a 2D renderer |
| Build | Pure Rust | Pure Rust | Pure Rust | Prebuilt C++ binaries, or a source build | Pure Rust | Pure Rust |

Sources: versions, dates and licences from the crates.io API ([vello_cpu](https://crates.io/crates/vello_cpu), [vello_gpu](https://crates.io/crates/vello_gpu), [vello](https://crates.io/crates/vello), [skia-safe](https://crates.io/crates/skia-safe), [tiny-skia](https://crates.io/crates/tiny-skia), [wgpu](https://crates.io/crates/wgpu)); [Skia licence](https://github.com/google/skia/blob/main/LICENSE). Maturity quotes are from the READMEs cited below.

### Vello

- The project now recommends its CPU renderer as "the most mature choice". It says the GPU renderer "is intended to become the primary renderer for production GPU use cases as it matures", and calls the original compute renderer "an experimental implementation" kept under `research/` ([README](https://github.com/linebender/vello/blob/b14c41d4efb5aa1127c8509366185559cbd08720/README.md)). Older advice that "Vello" means the compute renderer is out of date.
- `vello_cpu` limits: complex filter graphs "will panic", even simple filters do not work in multi-threaded mode, glyph caching is experimental, and the API is still changing ([README](https://github.com/linebender/vello/blob/b14c41d4efb5aa1127c8509366185559cbd08720/vello_cpu/README.md)). Blurred rounded rectangles, the usual drop shadow, are a separate call and not a filter ([docs](https://docs.rs/vello_cpu/0.5.0/vello_cpu/struct.RenderContext.html)).
- `vello_gpu` supports "both windowed and headless rendering". It lacks masks, some blend modes panic, and "some failures panic instead of being reported" ([README](https://github.com/linebender/vello/blob/b14c41d4efb5aa1127c8509366185559cbd08720/vello_gpu/README.md)). Use the `vello_gpu` crate: `vello_hybrid` is the old name and stopped at 0.2.0.
- Both share geometry, paint and text code, but they are not pixel-identical: the shared test suite has per-platform GPU tolerances ([vello_tests](https://github.com/linebender/vello/blob/b14c41d4efb5aa1127c8509366185559cbd08720/vello_tests/README.md)).
- **Text** needs a layout library. [Parley](https://github.com/linebender/parley) does font fallback, shaping, bidirectional text and line breaking. Version 0.14.0 needs Rust 1.96. The glyph drawing layer, `glifo`, says "Consider it experimental for now" ([README](https://github.com/linebender/vello/blob/b14c41d4efb5aa1127c8509366185559cbd08720/glifo/README.md)).

### Skia

- `skia-safe` covers CPU drawing, Metal, Vulkan, OpenGL and Direct3D, plus text shaping and paragraph layout through `textlayout` ([skia-safe README](https://github.com/rust-skia/rust-skia/blob/25e3ffb07f184be28da9cafa0f041431d486d809/skia-safe/README.md)). It can also draw on an application's `wgpu` device, but that backend is experimental and has no prebuilt binaries.
- **Text differs by platform by default**: it uses CoreText on macOS and DirectWrite on Windows. The `freetype-alongside-native` feature uses FreeType everywhere "so text can be laid out identically on every platform" (same README).
- **Build cost**: the build script downloads prebuilt binaries for the main desktop targets with `curl`. Otherwise it needs LLVM, Python 3 and Ninja ([README](https://github.com/rust-skia/rust-skia/blob/25e3ffb07f184be28da9cafa0f041431d486d809/README.md)). Distributors who forbid downloads during builds must compile Skia.
- The bindings follow Chrome milestones, so the version number rises often (0.156 to 0.159 between 2026-10-26 and 2026-12-13, [releases](https://github.com/rust-skia/rust-skia/releases)).

### tiny-skia and direct wgpu

- `tiny-skia` has no text, no GPU, no resource caching, and "is not a Skia replacement and never will be" ([README](https://github.com/linebender/tiny-skia)). Glyph outlines can be drawn as paths, which is what my test did. It was the slowest candidate.
- `wgpu` gives access to the GPU and offscreen textures, but not curves, strokes, antialiasing of shapes or text. We would write a renderer. Nothing found here justifies that for v1.

### Determinism

- **Measured**: each CPU renderer produced the same hash over 300 frames in every run. `vello_cpu` gave the same bytes with one thread and with eight. Skia on Metal also repeated exactly on this one GPU.
- **Reading**: CPU rendering is the safer base for golden-image tests. The per-platform tolerances in Vello's own tests show that GPU output should not be assumed equal across machines.
- **Not verified**: byte equality of CPU output across x86 and ARM, or across operating systems. Test this before promising it.
- Whichever renderer is used, results also depend on fonts. Rendering the same Diagram identically elsewhere requires bundled or embedded fonts, not system lookup.

### Could the same renderer draw the editor canvas?

GPUI itself is the subject of issue #3. I read the source at commit [`a923622`](https://github.com/zed-industries/gpui/tree/a923622dad256b17ee2b95f64d7d847f510754cd) (2026-12-20) only for what affects this ticket.

- **External renderer into GPUI through a surface**: `paint_surface` exists only on macOS and iOS ([window.rs](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/window.rs#L5877)). The Metal renderer rejects every pixel format except 4:2:0 full-range YCbCr ([metal_renderer.rs](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui_renderer_metal/src/metal_renderer.rs#L1235)). **Reading**: this is made for video. Coloured text and thin lines would lose colour detail, and there is no transparency.
- **External renderer into GPUI through an image**: `paint_image` works on every platform and takes a bitmap ([window.rs](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/window.rs#L5764)). **Reading**: a renderer such as `vello_cpu` could feed the canvas this way, at the cost of one full upload per frame. That cost, and image cache growth, are not measured.
- **GPUI for export too**: GPUI now has a real `PlatformHeadlessRenderer` that turns a scene into a BGRA image, for macOS, Linux and Windows ([gpui_platform.rs](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui_platform/src/gpui_platform.rs#L117), [platform.rs](https://github.com/zed-industries/gpui/blob/a923622dad256b17ee2b95f64d7d847f510754cd/crates/gpui/src/platform.rs#L1713)). It sits behind the `headless-renderer` feature, in the source region marked "Testing". It would also make the core library depend on GPUI, which the map rules out.
- **Two renderers**: if GPUI draws the canvas and another library draws the export, the two will differ slightly in antialiasing and text weight. In my test, Skia's text was visibly heavier than Vello's from the same font file and glyph positions.

## Encoding

### H.264, HEVC and AV1

| Option | Codecs | Code licence | Notes |
|---|---|---|---|
| Apple VideoToolbox and AVFoundation | H.264, HEVC, ProRes | Part of macOS | macOS only. Nothing to ship |
| Windows Media Foundation | H.264, others by machine | Part of Windows | Future Windows port |
| FFmpeg libraries, LGPL build | Whatever is enabled, including VideoToolbox | LGPL-2.1+ | Large. Has obligations, see below |
| FFmpeg with x264 or x265 | H.264, HEVC | GPL | Excluded by the project's rules |
| OpenH264 | H.264 | BSD-2-Clause | Software encoder. The project's FAQ describes baseline profile |
| SVT-AV1 | AV1 | BSD-3-Clause Clear plus AOM patent licence | C library, fast |
| `rav1e` | AV1 | BSD-2-Clause plus AOM patent licence | Rust. Last crates.io release 2025-06-16 |

**Apple's encoders**

- VideoToolbox provides the encoders ([docs](https://developer.apple.com/documentation/videotoolbox)). `AVAssetWriter` writes MPEG-4 files and handles interleaving with further tracks, so it leaves room for audio later ([docs](https://developer.apple.com/documentation/avfoundation/avassetwriter)).
- **Measured**: `VTCopyVideoEncoderList` on an M4 Pro with macOS 27.2.1 lists hardware and software encoders for H.264 and HEVC, "HEVC with alpha", and ProRes including 4444. It lists **no AV1 encoder**.
- Transparency: [HEVC with alpha](https://developer.apple.com/documentation/avfoundation/avvideocodectype/hevcwithalpha) exists since macOS 10.15. H.264 through this route has no alpha. ProRes 4444 is an alternative in a MOV file. Playback of either outside Apple software was not verified.
- Rust access: [`objc2-video-toolbox`](https://crates.io/crates/objc2-video-toolbox) and [`objc2-av-foundation`](https://crates.io/crates/objc2-av-foundation) 0.3.2 (Zlib OR Apache-2.0 OR MIT), [`cidre`](https://crates.io/crates/cidre) 0.30.1 (MIT), or [`shiguredo_video_toolbox`](https://github.com/shiguredo/video-toolbox-rs) (Apache-2.0, needs Rust 1.95, macOS on ARM only, documentation in Japanese).
- **Not verified**: that these encoders work in every headless setting, such as a CI virtual machine or a login-less session. The list includes software encoders, which would be the fallback.

**Windows and Linux later**

- Windows has an H.264 encoder with Baseline, Main and High profiles that accepts 4:2:0 and YUY2 input ([docs](https://learn.microsoft.com/en-us/windows/win32/medfound/h-264-video-encoder)).
- Linux has no single system encoder. The options are a user-installed FFmpeg, OpenH264, or AV1. This is the platform where the encoder decision really bites.

**MP4 container without AVFoundation**: the common [`mp4`](https://crates.io/crates/mp4) crate has had no release since 2023-08-01. [`mp4-atom`](https://crates.io/crates/mp4-atom) (0.17.1, 2026-11-04) and [`muxide`](https://crates.io/crates/muxide) (0.5.0, 2026-10-19) are newer, both MIT OR Apache-2.0. I did not test them.

**Quality for diagrams**: the usual delivery format is 4:2:0, which stores colour at half resolution. In my test, similarity to the source was about 0.998 for brightness and 0.976 to 0.980 for colour. Fine coloured text and lines will soften. Exporting at a higher resolution reduces this.

### GIF

- **Format limits** (from the [GIF89a specification](https://www.w3.org/Graphics/GIF/spec-gif89a.txt)): colour tables of at most 256 entries, frame delays in hundredths of a second, and one fully transparent index, so no partial transparency. A steady 60 fps cannot be expressed. 50 fps (delay 2) and 25 fps (delay 4) can. Soft edges over transparency need a background colour to blend into.
- **`gifski` 1.34.0**: "AGPL 3 or later", with commercial licences offered by its author ([README](https://github.com/ImageOptim/gifski#license)). `imagequant` 4.4.1: GPL v3 or later, or a commercial licence ([README](https://github.com/ImageOptim/libimagequant#license)). Both conflict with the no-GPL rule.
- **Permissive route**: [`gif`](https://crates.io/crates/gif) 0.14.2 writes the file (MIT OR Apache-2.0), and [`quantette`](https://github.com/IanManske/quantette) 0.6.0 reduces colours with good-quality k-means (MIT OR Apache-2.0). We would write the frame differencing and palette policy.
- FFmpeg's palette filter is under the LGPL ([source header](https://github.com/FFmpeg/FFmpeg/blob/b9328a5bc53a3eda2c61e58a6d4fe43c6491fd87/libavfilter/vf_paletteuse.c)), so it is available if we ever ship an LGPL FFmpeg.
- **Reading**: diagrams have few colours and large flat areas, so they suit GIF better than film does. A palette computed for the whole clip, without dithering, is a sensible start. Compare it with `gifski` output before settling.

## Licensing: code

**FFmpeg**

- **Text**: FFmpeg is LGPL-2.1 or later. If the optional GPL parts are used, "the GPL applies to all of FFmpeg". The project's checklist asks for a build without `--enable-gpl` and `--enable-nonfree`, dynamic linking, distribution of the exact matching source, a notice in the about box, and no ban on reverse engineering in the EULA ([legal page](https://www.ffmpeg.org/legal.html)). x264 and x265 are listed as GPL libraries ([LICENSE.md](https://github.com/FFmpeg/FFmpeg/blob/b9328a5bc53a3eda2c61e58a6d4fe43c6491fd87/LICENSE.md)).
- **Text**: LGPL-2.1 section 6 allows a combined work "under terms of your choice" if those terms permit modification for the customer's own use and reverse engineering to debug such changes. It also requires one of several ways to let users swap the library, such as a shared library ([licence](https://www.gnu.org/licenses/old-licenses/lgpl-2.1.txt)).
- **Reading**: an LGPL FFmpeg shipped as a separate dynamic library is compatible with a permissive or commercial app. Static linking is possible but means giving users what they need to relink. Mac App Store rules and code signing complicate library replacement. I did not research that.
- **Running a user-installed `ffmpeg` program**: the FSF's view is that pipes and command-line arguments are normally used between separate programs, though "intimate" communication can change that, and courts decide ([GPL FAQ](https://www.gnu.org/licenses/gpl-faq.html#MereAggregation), read through an automated summary). **Reading**: launching a copy the user installed is low risk. **Bundling** a GPL build brings GPL distribution duties for that binary, and breaks our own rule.
- The Rust wrapper's licence says nothing about FFmpeg. `ffmpeg-next` is WTFPL and `ffmpeg-sidecar` is MIT, yet the FFmpeg they use keeps its own licence. An automatic licence check of crates will not see this.
- The Homebrew FFmpeg on the test machine was built with `--enable-gpl`, x264 and x265. Linking to it in development is easy to do by accident.

**x264** is GPL or commercial ([VideoLAN](https://www.videolan.org/developers/x264.html)). The MIT licence of the [`x264`](https://crates.io/crates/x264) crate covers the bindings only.

**Why no GPL**: the Apache Software Foundation states that "GPLv3 software cannot be included in Apache projects" ([page](https://www.apache.org/licenses/GPL-compatibility.html)). **Reading**: linking GPL code would oblige us to distribute the whole app under the GPL.

**Permissive parts**: MIT, BSD and Apache code needs notices in the shipped app. Skia, OpenH264, SVT-AV1 and `rav1e` all fall here for copyright. The AOM patent licence must also be reproduced.

## Licensing: patents

A code licence and a patent licence are different things. OpenH264's BSD licence, for example, does not pay for H.264 patents.

### H.264

**Text**, from [Via LA's AVC page](https://www.via-la.com/licensing-2/avc-h-264/):

- A "unit" is a decoder, an encoder, or a product with one of each. For products sold to end users for PCs, the first 1 to 100,000 units a year cost $0.00, units up to 5,000,000 cost $0.20 each, and later units cost $0.10. The cap is $9.75M a year. The free tier is available to one legal entity in a group.
- The licence covers end users' "personal and consumer (including internal business) purposes without remuneration but not for other uses".
- The page adds that only the actual agreement is definitive.
- The much-reported 2026 increase concerns **streaming services**, not software units. It does not affect a desktop exporter.

**Text**, from the macOS licence, section "H.264/AVC Notice" ([macOS 27 PDF](https://www.apple.com/legal/sla/docs/macOS27.pdf), same words in the copy installed with 27.2.1): "commercial use of H.264/AVC requires additional licensing", and the AVC functionality is licensed "only for the personal and non-commercial use of a consumer".

**Reading**:

- With VideoToolbox, we ship no encoder, and Apple appears in Via LA's licensee list. The likely view is that the encoder "unit" is Apple's. Neither text says this outright, so I would not call it settled.
- Apple's notice speaks to the person using the Mac. It is common boilerplate, and OpenH264's binary carries a similar one, but it does leave a gap for users who are paid for their videos. The app should not promise users that their exports are cleared for commercial use.
- If we ship our own encoder (OpenH264 from source, or FFmpeg with one), we become the party that supplies units. The free tier exists for this case, but the pages describe a licence to obtain, not an automatic exemption.

**OpenH264's special offer**: Cisco covers the pool fee only for **its own binary**, and only if it is "separately downloaded to an end user's device", the user can turn it off, and a set notice is shown ([binary licence](https://www.openh264.org/BINARY_LICENSE.txt)). Compiling the source, which the Rust [`openh264`](https://github.com/ralfbiedert/openh264-rs) crate does by default, loses that cover ([FAQ](https://www.openh264.org/faq.html)). The crate's `libloading` feature accepts Cisco's binary. This is a plausible Linux route.

### HEVC

**Text**, from Access Advance's [program overview, July 2026](https://accessadvance.com/wp-content/uploads/2025/07/HEVC-Advance-Program-Overview-July-2026.pdf):

- It licenses encoders and decoders in consumer products, including software. "All HEVC Software" costs $1.00 a copy in Region 1 and $0.50 in Region 2 with the trademark discount, $1.111 and $0.555 without it, or $1.333 and $0.667 at standard rates.
- Licensees that owe royalties and comply get a credit of $25,000 a year. No free volume tier is listed.
- One royalty is due per device or software copy at first sale. Software sold separately from a device also owes one.
- Access Advance announced in December 2025 that it was taking over Via LA's HEVC pool, now called VCL Advance ([announcement](https://accessadvance.com/2025/12/15/access-advance-and-via-licensing-alliance-announce-hevc-vvc-program-acquisition/)). A licence from one pool may not cover every patent holder.

**Reading**: shipping our own HEVC encoder is a poor trade for v1. Using Apple's raises the same question as H.264. The macOS licence has no HEVC notice that I could find, which gives neither a permission nor a warning.

### AV1

- **Text**: the Alliance for Open Media licence is "perpetual, worldwide, non-exclusive, no-charge, royalty-free". It ends for anyone who sues over an implementation, and it only covers patents owned by the licensors ([text](https://aomedia.org/license/patent-license/)). SVT-AV1's own licence grants no patent rights and relies on this one ([README](https://gitlab.com/AOMediaCodec/SVT-AV1/-/blob/master/README.md)).
- **Outside claims exist**: Sisvel runs an AV1 pool aimed at consumer products. Its [page](https://www.sisvel.com/licensing-programmes/audio-and-video-coding-decoding/video-coding-platform-av1/) refused automated access, so I saw it only through search extracts. They mention rates per consumer device (EUR 0.32 standard, 0.24 compliant for display devices), and an older statement that only hardware was being licensed at that time but "this could change". **Not verified**: whether software encoders are covered today.
- **Reading**: AV1 has the lowest patent cost for us, but not zero risk. It is weaker as the only MP4 output, because an AV1 file is less certain to play wherever the user sends it. I did not survey player support.

### GIF

The LZW patents that once affected GIF are generally reported as expired in the early 2000s. **Not verified** against a primary source, though the date makes the risk negligible.

## Measurements

One Apple M4 Pro, macOS 27.2.1, Rust 1.93.0, release build. The scene was 1920x1080 with 60 labelled rounded boxes, 60 outlines and 100 curved edges, all moving by fractions of a pixel, for 300 frames. Text was Arial at 20 px, unhinted, with glyph positions supplied by the test rather than by each library's own layout. Other work was running on the machine, so treat small differences as noise. Figures are the range of five runs. Two earlier runs under very heavy machine load were several times slower and are left out of the table, but their hashes matched.

| Renderer | ms per frame |
|---|---|
| `vello_cpu`, fast mode, 8 threads | 0.65 to 0.72 |
| `vello_cpu`, precise mode, 8 threads | 0.93 to 1.10 |
| Skia on Metal, with readback | 1.05 to 1.30 |
| `vello_cpu`, fast mode, 1 thread | 2.28 to 2.43 |
| Skia CPU | 2.65 to 2.78 |
| `vello_cpu`, precise mode, 1 thread | 4.27 to 4.38 |
| `tiny-skia`, text as paths | 12.28 to 13.76 |

This does not cover shadows, gradients, images, complex scripts, 4K or start-up time.

Encoding the same 300 frames (5 seconds at 60 fps) with the local FFmpeg 8.0.1, including reading raw frames and colour conversion. Quality settings were not matched, so sizes are not a codec ranking.

| Encoder | Time | Size | Repeat run |
|---|---|---|---|
| VideoToolbox H.264, hardware | 1.4 to 1.5 s | 12.3 MB | Different file, identical decoded frames |
| VideoToolbox HEVC, hardware | 1.5 s | 10.3 MB | Different file, identical decoded frames |
| VideoToolbox H.264, software | 1.8 to 2.1 s | 5.4 MB | Identical file |
| SVT-AV1, preset 8 | 1.8 s | 4.8 MB | Identical file |
| GIF, 960 px wide, 25 fps, FFmpeg palette | 1.1 s | 12.0 MB | Not repeated |

**Consequence for testing**: compare rendered frames, or decoded video, and never the bytes of the MP4.

## What this means for the waiting decisions

These are options and a recommendation. The decision is the project owner's.

### Renderer (issue #8)

| Option | For | Against |
|---|---|---|
| A. `vello_cpu` plus Parley for export and agent frames, GPUI for the canvas | Pure Rust, permissive, no GPU needed, repeatable | Two drawing paths that can drift. Young APIs. Limited filters |
| B. `vello_cpu` for both, shown in GPUI as an image | One look everywhere, core stays free of GPUI | Upload cost per frame on large or high-density displays is unknown |
| C. Skia for export, or for both | Broadest features, built-in text layout, long track record | C++ dependency, heavier builds, frequent version changes |
| D. GPUI's headless renderer for export | Canvas and export match | Core depends on GPUI. Feature is aimed at tests. Needs a GPU |

**Recommendation**: define a small list of drawing commands in the core (shapes, strokes, positioned glyphs, images, clips, opacity) and produce it from a Diagram at a given time. Lay text out once, in the core, so that wrapping cannot differ between canvas and export. Start with `vello_cpu` behind that boundary, and keep Skia as the fallback if effects or text quality fall short.

Have the canvas prototype (issue #7) time option B against native GPUI drawing. If B is fast enough at the target display size, prefer it, because it removes the drift problem.

### Encoder

**Recommendation for v1 on macOS**:

- **MP4**: H.264 through AVFoundation and VideoToolbox, behind an encoder interface that accepts frames and timestamps. Bundle no FFmpeg.
- **GIF**: `gif` plus `quantette`, with our own frame differencing. Offer 25 and 50 fps, not 30 or 60.
- **Extras**: HEVC with alpha or ProRes 4444 can come later as macOS-only choices for transparency. AV1 through SVT-AV1 is a candidate for other platforms.

**Alternatives**: an LGPL FFmpeg as a dynamic library gives one code path on all platforms, for a larger download and more compliance work. Detecting a user-installed `ffmpeg` is a cheap optional extra on Linux.

### Licensing

- Keep the no-GPL rule and enforce it with a crate licence check in CI, plus a manual list for native libraries that such a check cannot see.
- Before the first **paid** release, or before shipping any H.264 or HEVC encoder of our own, ask a lawyer two questions. Does an app that calls the operating system's encoder need its own pool licence? What should users be told about commercial use of exported H.264?

### Questions to carry forward

1. Is macOS-only export acceptable at first, given that Linux has no equivalent system encoder?
2. Must MP4 export work for a headless agent on a Linux server? If so, the encoder choice cannot wait for a later port.
3. Are fonts bundled or embedded with a Diagram? Repeatable output depends on it.
4. Is transparent export required in v1? GIF gives on-or-off transparency only, and H.264 gives none.

## Not verified

- CPU rendering equality across processor types and operating systems.
- VideoToolbox in CI virtual machines and sessions without a logged-in user.
- Sisvel's current AV1 terms for software, and its page in full.
- The full pool agreements, which are supplied on request. Only public summaries were read.
- Which H.264 patents remain in force, and until when, in each country.
- AV1, HEVC-with-alpha and ProRes playback across common players.
- Visual quality of `quantette` GIFs against `gifski`.
- Mac App Store constraints on LGPL libraries.
