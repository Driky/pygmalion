# Automatic graph layout available to Rust

Research for [issue #5](https://github.com/Driky/pygmalion/issues/5), under the [v1 map](https://github.com/Driky/pygmalion/issues/1).
All versions, dates and counts were read on **2026-12-21**. This field moves weekly: most crates below did not exist a year ago. Recheck before adopting one.

## Short answer

1. A Rust app has good options without Java, JavaScript or C. Layout quality and orthogonal routing are no longer the hard part.
2. **Hard pins, nested groups and stable positions together are the hard part.** Among the permissive (MIT/Apache) crates examined, only `arqlet` offers hard pins inside groups, and it calls itself a prototype.
3. The best functional fit is **TALA**, D2's engine, open source since September 2026 and ported to Rust as `d2-rs-tala`. In our probe it kept every locked node exactly in place, groups included. It is **MPL-2.0**: file-level copyleft, not permissive.
4. The best strictly permissive fit is **Shoal** (`merman-layout-shoal`). It has groups, labels and orthogonal routes, but previous positions are hints, not pins.
5. ELK and Graphviz ports are **EPL-2.0**. Two crates that say otherwise, `elkrs` and `elkr`, have a licence problem or are not really ELK.
6. No engine keeps a Diagram still by default. Adding one node to an 18-node graph moved 68% to 98% of the others. Stability has to be designed into Pygmalion, not assumed from the engine.

## How to read the evidence

- **Documented**: stated by the project's own docs, source or licence. Linked.
- **Measured**: from a throwaway probe described in [The probe](#the-probe). Indicative, not a benchmark.
- **Unverified**: listed in [What was not verified](#what-was-not-verified).

"Pin" means a node holds the exact position a person gave it while the engine places the rest. "Hint" means the engine may move it.

## Licences first

The map asks for a permissive licence and no GPL code. Weak copyleft sits between those two statements and is not settled by them.

| Licence | Engines | What it asks of a permissive app |
|---|---|---|
| MIT, Apache-2.0 | dagre and its ports, Shoal, graphlay, arqlet, orthel, routers | Keep notices. |
| MPL-2.0 | TALA, `d2-rs-tala`, `d2-rs-elk` | Publish the MPL files, including changes to them. The rest of the app may use any terms ([MPL 2.0 §3.2, §3.3](https://www.mozilla.org/media/MPL/2.0/index.txt)). Mozilla says static linking into a proprietary program is allowed ([FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/)). |
| EPL-2.0 | ELK, Graphviz and their ports | Offer the source of the EPL part under the EPL. Binaries may use other terms that meet its conditions. Commercial distributors also take on an indemnity towards other contributors ([EPL 2.0 §3, §4](https://www.eclipse.org/org/documents/epl-2.0/EPL-2.0.txt)). |
| LGPL | libavoid (Adaptagrams), the reference connector router | [LGPL, or a paid commercial licence](https://www.adaptagrams.org/). Awkward with static Rust linking. |
| GPL | OGDF bindings ([`ogdf-sys`](https://crates.io/crates/ogdf-sys): GPL-2.0-only OR GPL-3.0-only) | Excluded by the map. |

The Apache Software Foundation is a useful outside yardstick. It puts the EPL and MPL in "Category B": allowed in binaries with clear labelling, but not in source releases ([policy](https://www.apache.org/legal/resolved.html)).

**Licence traps**

- [`elkrs`](https://crates.io/crates/elkrs) declares Apache-2.0, but its README calls it a "byte-exact Rust rewrite" of ELK that uses the ELK source jars as its "authoritative porting reference". ELK is EPL-2.0. The question has been [open since October 2026](https://github.com/depetrol/elkrs/issues/2), and two downstream users there treat it as EPL. Do the same.
- [`elkr`](https://crates.io/crates/elkr) is BSD-2-Clause and ported from the Ruby ElkRb. Its layered layout has straight edges and longest-path layering only, so it is ELK in input format rather than in quality.
- [`elk-layout`](https://crates.io/crates/elk-layout) is `EPL-2.0 OR GPL-3.0-or-later`. The EPL option is the one that matters here; the GPL is only an alternative.

This is a reading of the texts, not legal advice.

## Candidates

"90-day" is crates.io recent downloads. Much of it is CI or parent crates, so treat it as weak evidence.

| Crate | Licence | First published, latest | Repo activity | Upkeep signal |
|---|---|---|---|---|
| [`merman-layout-shoal`](https://crates.io/crates/merman-layout-shoal) 0.13.1 | MIT OR Apache-2.0 | 2026-12-04, 2026-12-19 | [merman](https://github.com/Latias94/merman), 728 stars, pushed today | Default engine for 11 of merman's diagram families. One dominant author. Own README: standalone Rust API "remains experimental". No dependencies. |
| [`dugong`](https://crates.io/crates/dugong) 0.13.1 | MIT OR Apache-2.0 | 2026-02-23, 2026-12-19 | same repo | dagre 2.0.2 port. 457k 90-day. README: "not a separately supported product surface". |
| [`dagre`](https://crates.io/crates/dagre) 0.1.2 | Apache-2.0 | 2026-04-13, 2026-10-30 | [supramark](https://github.com/Actrium/supramark), 6 stars | Tracks dagre 3.0.1-pre. 20 cross-checked graphs. |
| [`graphlay`](https://crates.io/crates/graphlay) 0.5.0 | MIT OR Apache-2.0 | 2026-10-15, 2026-11-27 | [repo](https://github.com/aarkue/graphlay), 8 stars, 1 contributor | Good docs, own quality metrics. |
| [`arqlet`](https://crates.io/crates/arqlet) 0.20.0 | MIT OR Apache-2.0 | layout crate 2026-11-10, 2026-12-21 | [repo](https://github.com/intentweave/arqlet), 1 star, 87 open issues, 1 main author | 21 versions in six weeks. [Everything is provisional](https://github.com/intentweave/arqlet/blob/main/docs/stability.md). |
| [`orthel-core`](https://crates.io/crates/orthel-core) 0.1.0 | MIT | 2026-12-09, 2026-12-16 | [repo](https://github.com/sigma-2026/orthel), 1 star | Two weeks old. States a clean-room policy against ELK. |
| [`d2-rs-tala`](https://crates.io/crates/d2-rs-tala) 0.1.14 | MPL-2.0 | 2026-11-06, 2026-12-07 | [d2-rs](https://github.com/nelsonjchen/d2-rs), 1 star, 1 contributor | Port of D2 v0.10.1; D2 is already at [v0.12.0](https://github.com/d2lang/d2/releases) with a "much improved" TALA. The upstream engine is actively developed. Needs Rust 1.98.1. |
| [`elk-layout`](https://crates.io/crates/elk-layout) 0.12.7 | EPL-2.0 OR GPL-3.0-or-later | 2026-10-19, 2026-12-09 | [elk-rs](https://github.com/openedges/elk-rs), 12 stars, 1 main author | Most complete ELK port. Reports 0 drift from Java ELK 0.12.2 on 1,989 models. |
| [`merman-elk-layered`](https://crates.io/crates/merman-elk-layered) 0.13.1, [`ferrigura-elk`](https://crates.io/crates/ferrigura-elk) 0.17.1 | EPL-2.0 | first published 2026-06-23 and 2026-10-21; both updated 2026-12-19 or later | active | ELK layered only, built for Mermaid renderers. |
| [`graphviz-pure`](https://crates.io/crates/graphviz-pure) 1.2.0 | EPL-2.0 | 2026-10-20, 2026-11-05 | [repo](https://github.com/graphviz-pure/graphviz-pure), 5 stars | All eight engines of Graphviz 16.1.0, no C. |
| [`rust-sugiyama`](https://crates.io/crates/rust-sugiyama) 0.4.0 | MIT | 2024-03-14, 2025-09-21 | [repo](https://github.com/paddison/rust-sugiyama), quiet for 15 months | Node coordinates only: no routes, labels or groups. |
| [`layout-rs`](https://crates.io/crates/layout-rs) 0.1.3 | MIT | 2022-10-29, 2025-04-24 | [repo](https://github.com/nadavrot/layout), 741 stars, pushed 2026-12-07 | DOT in, SVG out. A renderer more than a layout library. |

Older bindings to C Graphviz ([`graphviz-sys`](https://crates.io/crates/graphviz-sys), [`graphviz-rust`](https://crates.io/crates/graphviz-rust), [`graphviz-anywhere`](https://crates.io/crates/graphviz-anywhere)) add a native library to ship, or a `dot` install, and still bring EPL code. `graphviz-pure` makes them hard to justify.

Running JavaScript dagre or elkjs in an embedded engine is possible, but native ports of both exist, so it was not studied.

## Features

| | Routing | Edge labels | Nested groups | Edge to a group | Hard pins | Stability aid |
|---|---|---|---|---|---|---|
| dagre family | Control points for a curve; can cross nodes | Yes, room reserved | Yes | Not verified | **No** | **None** |
| Shoal | Orthogonal, curved, polyline | Yes: middle, start, end | Yes, with a direction per group | Yes | **No** (internal only) | Rank, order and position hints |
| graphlay | Orthogonal, diagonal | Yes | Yes | Not verified | Flat graphs only, and see below | Seeds, flat graphs only |
| arqlet | Orthogonal, polyline | Yes | Yes, with a strategy per group | Not verified | **Yes**, nested too | Incremental sessions; many options off by default |
| orthel | Orthogonal | Yes | Yes | No (edges name nodes only) | **No** in the Rust core | Previous layout with a weight |
| TALA (Rust) | Orthogonal | Yes | Yes | Not verified | **Yes**, nested too | Locks, single-axis constraints, board continuity, reroute only |
| ELK layered | Orthogonal, polyline, splines | Yes | Yes, including edges across levels | Not verified | **No** in layered | Interactive modes |
| Graphviz `dot` | Splines, orthogonal, others | Yes, but not with `ortho` | Clusters | Through `compound` | **No** | None |
| Graphviz `neato`, `fdp` | Same | Yes | `fdp` | Not verified | **Yes** | Starting positions |

Sources and detail:

**dagre.** The input reader copies only width, height and rank from each node and ignores `x` and `y` ([`layout.ts`](https://github.com/dagrejs/dagre/blob/HEAD/lib/layout.ts)). There is no place to supply a pin or an old position, in dagre or in a faithful port. Upstream itself is maintained again (npm 3.1.5, 2026-12-11).

**Shoal.** The [README](https://docs.rs/crate/merman-layout-shoal/0.13.1/source/README.md) documents `order_hint`, `set_position_hint` and reuse of unchanged components. Reuse is limited to flat, natural-width layouts. The solver has a `pin` field, but it is `pub(crate)`. It can also route around already placed boxes with `ortho::route_spans`. It checks cancellation and work budgets, which suits an interactive editor.

**graphlay.** `Node::position` is "ignored in a graph with compounds", and `reroute` rejects compounds ([`graph.rs`](https://github.com/aarkue/graphlay/blob/main/src/graph.rs)). `Node::pinned` is documented to hold "exactly on both axes". Our probe did not reproduce that on graphs with branches and labels. The project's own tests cover it on a five-node line ([`relayout.rs`](https://github.com/aarkue/graphlay/blob/main/tests/relayout.rs)). Its guide gives useful advice: to filter without jumping, lay out the full graph once, then lay out each view seeded from it ([guide](https://github.com/aarkue/graphlay/blob/main/docs/guide.md#stability)).

**arqlet.** `pins` maps a node to a point. With `pinsInSinglePass` (off by default) the pin holds across the flow but the node stays in its rank's band along the flow ([configuration](https://github.com/intentweave/arqlet/blob/main/docs/configuration.md)). Its own [comparison](https://github.com/intentweave/arqlet/blob/main/docs/comparison.md) puts its crossings 21% above elkjs over 31 views. It is a whole graph runtime with a JSON protocol and query layer, more than a layout function.

**TALA.** D2 documents that `top` and `left` pin a shape and "TALA will position the other shapes around it" ([positions](https://d2lang.com/tour/positions/)). It became open source and bundled in [D2 v0.9.0](https://github.com/d2lang/d2/releases/tag/v0.9.0) (2026-09-07); the old closed `terrastruct/TALA` repository is archived. The Rust crate exposes a normal library API: `Node::locked_position`, `constrained_x`, `constrained_y`, `Engine::layout`, `Engine::route_edges` for edges only, and cancellation ([docs](https://docs.rs/d2-rs-tala/0.1.14/d2_rs_tala/)).

**ELK.** Layered has no "keep this node here" option. `elk.interactive` asks algorithms to "modify the current layout as little as possible". `semiInteractive` keeps the order within a layer from given positions. `elk.position` as an exact position is read by the separate Fixed algorithm ([`Core.melk`](https://github.com/eclipse-elk/elk/blob/master/plugins/org.eclipse.elk.core/src/org/eclipse/elk/core/Core.melk), [`Layered.melk`](https://github.com/eclipse-elk/elk/blob/master/plugins/org.eclipse.elk.alg.layered/src/org/eclipse/elk/alg/layered/Layered.melk)). `elk-layout` lists a libavoid module, but its source says `TODO: port libavoid server routing; keep no-op`.

**Graphviz.** [`pin`](https://graphviz.org/docs/attrs/pin/) and [`pos`](https://graphviz.org/docs/attrs/pos/) work in `neato` and `fdp` only, not in layered `dot`. Output can be shifted, so pinned nodes may come back with other coordinates. [`splines=ortho`](https://graphviz.org/docs/attrs/splines/) does not handle ports or, in `dot`, edge labels.

### Routing on its own

After a person drags a node, only the edges should change. Permissive crates now do this alone:

- [`connector-routing`](https://crates.io/crates/connector-routing) 0.3.1 (MIT OR Apache-2.0, 2026-12-16): many connectors at once, obstacle avoidance, separated parallel lines, incremental updates, any-angle routes. One author, one month old, no stars.
- [`ortho-router`](https://crates.io/crates/ortho-router) 0.1.1 (MIT OR Apache-2.0, 2026-11-17): small and simple, no incremental update.
- Shoal's `ortho::route_spans` and TALA's `route_edges`, if one of those is the layout engine.

These were read, not tested, except TALA's.

## The probe

A throwaway Rust program ran the crates on the same 60 random graphs: 18 nodes, up to 25 directed edges, about a third with labels, left to right, matching gaps where the engine offers them. The nested set puts 14 nodes at random into 4 groups, one inside another. That is harsher than a real Diagram, where groups follow the edges. Each engine then laid out the graph again after one node and two edges were added.

"Moved" is the mean distance of the surviving nodes after removing any shift common to the whole drawing. Lower is better. Crossings and hits (edges through unrelated nodes) are means per graph. Times are for one fresh layout on one Mac and only show scale.

**Flat graphs**

| Engine, mode | Crossings | Hits | Moved after an add | Crossings after an add | Time |
|---|---:|---:|---:|---:|---:|
| dugong (dagre) | 10.5 | 2.2 | 102 px | 12.2 | 0.2 ms |
| Shoal | 3.5 | 0 | 123 px | 4.4 | 0.4 ms |
| Shoal, with hints | 3.5 | 0 | 83 px | 3.8 | 0.4 ms |
| graphlay | 2.3 | 0 | 122 px | 3.1 | 1.3 ms |
| orthel | 9.7 | 0 | 103 px | 11.2 | 0.1 ms |
| orthel, previous layout, weight 1 | 9.7 | 0 | 49 px | 21.3 | 0.1 ms |
| elk-layout | 3.5 | 0 | 168 px | 4.6 | 0.4 ms |
| elk-layout, semi-interactive | 3.5 | 0 | 73 px | 5.8 | 0.3 ms |
| TALA, one seed | 6.0 | 0 | 353 px | 7.9 | 90 ms |
| **TALA, old nodes locked** | 6.0 | 0 | **0 px** | 8.8 | 90 ms |

**Nested graphs**

| Engine, mode | Crossings | Hits | Moved after an add | Crossings after an add | Time |
|---|---:|---:|---:|---:|---:|
| dugong (dagre) | 22.1 | 8.7 | 138 px | 25.6 | 0.4 ms |
| Shoal | 29.7 | 0 | 139 px | 32.7 | 0.9 ms |
| Shoal, with hints | 29.7 | 0 | 132 px | 32.1 | 0.9 ms |
| graphlay (seeds are ignored) | 42.0 | 0 | 157 px | 46.6 | 1.5 ms |
| orthel | 28.4 | 0 | 258 px | 35.6 | 0.2 ms |
| elk-layout | 19.0 | 0 | 190 px | 21.5 | 1.1 ms |
| TALA, one seed | 16.8 | 0 | 337 px | 20.1 | 62 ms |
| **TALA, old nodes and groups locked** | 16.8 | 0 | **0 px** | 20.8 | about 60 ms |

**Pins and rerouting**

- **TALA**: one pinned node landed exactly in 60 of 60 flat graphs. The *other* nodes moved a lot (626 px mean), so to move one node alone, lock everything. `route_edges` moved no node in 60 of 60 flat and 60 of 60 nested graphs.
- **TALA catch**: a lock inside a group is relative to the group's content origin, not to the canvas. With default settings that was the group's corner plus 60 on each axis, found by experiment. Groups must be locked as well. Before both were handled, nested locks were wrong by hundreds of pixels.
- **TALA catch**: with everything locked, 2 overlapping node pairs appeared over the 60 flat additions and 1 over the 60 nested ones. The host has to check for overlap.
- **arqlet**: default pins were exact in 60 of 60, flat and nested, while other nodes moved 221 px (flat) and 166 px (nested). With `pinsInSinglePass`, others moved 8 to 12 px and the pinned node was up to 47 px off. Its routes were not scored.
- **graphlay**: pins were rarely exact on flat graphs (0 to 9 of 60, depending on the drag) and had no effect with groups. This may be a bug or a condition the docs do not state. Seeding with `SeedMode::Structure` was excellent for **removals** on flat graphs: survivors moved 1.4 px on average.

**Limits of the probe.** Random graphs, one size, mostly default options, one direction, and no visual judgement. It is not committed, following the map's rule that prototypes are throwaway. ELK's fully interactive mode scored 67 crossings here; that is likely our configuration, so it is left out of the table.

## Keeping positions stable: what works

From most to least stable:

1. **Do not run layout again.** Store positions in the document and reroute edges only.
2. **Lay out everything once.** Place all Elements that ever appear, then show or hide them. Nothing moves, and any engine can do it. The cost is empty space where Elements are not yet visible. graphlay's guide recommends the same idea for filtering.
3. **Lock what exists and place only what is new.** Needs real pins: TALA, arqlet, or our own placement of new nodes. Quality falls slowly as additions pile up.
4. **Hints from the previous layout.** Shoal, orthel and ELK. Movement falls by roughly half at best here, and hardly at all with groups in Shoal.
5. **Fresh layout, animated.** Best single arrangement, most movement. Fine when the author asks for it.

TALA's [README](https://github.com/d2lang/d2/blob/HEAD/d2layouts/d2talalayout/README.md) describes this same problem for D2's animated steps: `ContinueBoard` keeps familiar objects in place between steps, and a single leaf added or removed can keep every existing box and wire. The Rust port has a [`board_continuity`](https://docs.rs/d2-rs-tala/0.1.14/d2_rs_tala/board_continuity/) module for it. Authored pins turn continuity off, and we did not run it.

## What this means for the waiting decisions

### Document model ([#9](https://github.com/Driky/pygmalion/issues/9))

Whatever engine is chosen, these hold:

- **Store resolved positions and routes in the file.** Every engine here changes its output between versions. A Diagram that recomputes on open would change when the app is updated.
- **Give each Element a position and a record of who set it**: layout or a person. That flag is what becomes a pin.
- **Store positions relative to the parent group**, or be ready to convert. Engines disagree on this.
- **Let a group be locked as a unit**, not only its members.
- **Keep the engine behind a small interface of our own**: graph, sizes, held positions in; positions and routes out. After each run the app checks that held Elements did not move and nothing overlaps. No engine-specific option should reach the file format or the MCP tools.

Options when a person moves an Element that layout placed:

- **A. It becomes pinned, and only edges reroute.** Works with any engine plus a router. The next explicit layout must respect the pin, which needs option 1 or 3 below.
- **B. It becomes a hint for the next layout.** Works with Shoal, but a later layout may undo the person's work.

Recommendation: **A**, with an explicit "release to layout" command.

### Layout over time ([#11](https://github.com/Driky/pygmalion/issues/11))

- **A. One layout for the whole Diagram.** Simple, stable, any engine. Leaves gaps.
- **B. Layout again at each change.** Movement everywhere; the probe shows how much.
- **C. One layout by default, plus explicit re-layout at chosen moments,** each giving a new stored arrangement to animate between.

Recommendation: **C**. It gives still Diagrams by default, needs no pin support to begin with, and leaves the movement under the author's control.

### Which engine

| Option | For | Against |
|---|---|---|
| **1. TALA through `d2-rs-tala`** | Exact locks, groups, labels, rerouting, a design aimed at changing diagrams. | MPL-2.0. A one-person port, behind upstream. Roughly 70 to 200 times slower than Shoal in the probe, so it must run off the UI thread. Pulls in `d2-rs-core`, which holds much of D2. |
| **2. Shoal, plus our own pin handling and a router** | Permissive, fast, no dependencies, active project, clean routes. | No pins: the app must place free nodes around held ones itself. API experimental. |
| **3. arqlet** | Permissive, with exact pins inside groups. | A prototype releasing several times a week. Large surface. Weaker layouts by its own numbers. |
| **4. ELK through `elk-layout`** | Mature algorithm, verified port, best nested result per millisecond. | EPL-2.0, and still no pins. |
| **5. Write our own** | Exact fit. | A large effort. Not justified while 1 and 2 exist. |

**Recommendation**

1. Decide the licence question first: *may Pygmalion depend on unmodified MPL-2.0 crates while its own code stays permissive?* The MPL allows it. Whether it fits the project's intent is the owner's call.
2. **If yes**, prototype option 1 against option 2 on five to ten real Diagrams and judge by eye. Prefer TALA if it looks as good, because locks are the feature we cannot cheaply add.
3. **If no**, take option 2. Combined with recommendation C for #11 and A for #9, v1 needs pins only when someone lays out again around hand-placed Elements. That case can start simple: place the free nodes with Shoal, then push them off the held ones.
4. In both cases, pin the exact crate version and expect to vendor or fork it. Every serious candidate depends on one main author.

## What was not verified

- Visual quality on real Diagrams. Only numeric proxies were measured.
- Whether `d2-rs-tala` is faithful beyond its own claims, how it behaves above 18 nodes, and how much upstream improved between D2 v0.10.1 and v0.12.0.
- `board_continuity` in the Rust port, and `constrained_x` / `constrained_y`.
- Whether graphlay's pin result is a bug, a misuse, or an undocumented limit. No issue was filed.
- `connector-routing` and `ortho-router` on real scenes.
- Edges that end on a group, for the crates marked so in the feature table.
- Linux and Windows. The probe ran on macOS only.
- The provenance of code in crates that claim to be independent of ELK. Their statements were taken as written.
- Compatibility of the Rust versions these crates need (Shoal 1.95, `d2-rs-tala` 1.98.1) with the one GPUI pins.
