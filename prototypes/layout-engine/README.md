# PROTOTYPE: TALA or Shoal on real Diagrams

Throwaway code for [Layout engine: TALA or Shoal on real Diagrams](https://github.com/Driky/pygmalion/issues/18). Never merge it.

**Look at it**: open `tala-or-shoal.html` in a browser. Both engines run inside the page.

**Rebuild it**: Rust 1.98.1 or newer with the `wasm32-unknown-unknown` target, then
`cargo build --release && cargo build --release --lib --target wasm32-unknown-unknown && node bundle.js`.

| File | What it holds |
|---|---|
| `scenes.js` | The six Diagrams, their steps, and the Node inserted early |
| `src/tala.rs`, `src/shoal.rs` | One adapter per engine |
| `src/hold.rs` | Our own placement of new Nodes around held ones, and port choice for Shoal's router |
| `freq.js`, `freq.txt` | Every Node removed once and added back once |
| `pins.js`, `pins.txt` | Every Node dragged once, then laid out again around the pin |
| `early.js`, `early.txt` | How far the last step shifts after an early insert |
| `worker.js` | How often TALA rearranges the reference Scene, over 20 seeds |
| `d2.js`, `parity.js` | The same Diagrams through upstream D2, to check the Rust port and our adapter |

`tala-or-shoal.html` contains compiled, unmodified `d2-rs-tala` 0.1.14 and `d2-rs-core` 0.1.14 (MPL-2.0, source on
[crates.io](https://crates.io/crates/d2-rs-tala/0.1.14)) and `merman-layout-shoal` 0.13.1 (MIT OR Apache-2.0).

## Layout over time

For [How layout behaves when a Diagram changes over time](https://github.com/Driky/pygmalion/issues/11). Open `over-time.html`. Rebuild it with `python3 bundle-over-time.py`, which reuses the engines inside `tala-or-shoal.html`.

| File | What it holds |
|---|---|
| `over-time.js` | Hold, make room and lay out again, plus how an early insert reaches saved later arrangements |
| `over-time-numbers.js`, `.txt` | Movement and picture quality for each, on every Diagram |
| `many-changes.js`, `.txt` | How the 30-Node picture gets worse over 10 additions. "Make room" crashes in 2 of 8 runs, when a Node is added to an empty Container |
| `mixed-engines.js`, `.txt` | One engine before a new layout and another after it, with the early insert |
| `morph.js` | Bends an Edge from one route to another without a snap |

## Make room

For [Make room: fitting a change into an Arrangement](https://github.com/Driky/pygmalion/issues/25). Open `make-room.html`. Rebuild it with `node bundle-make-room.js`, which reuses the engines inside `tala-or-shoal.html`.

| File | What it holds |
|---|---|
| `make-room.js` | Second version of Make room. Keep still is the same code with a shift limit of 0 |
| `situations.js`, `make-room-page.html` | What the page shows, and the page itself |
| `reference.js`, `.txt` | Both sizes of the reference Scene with the early insert, with and without a Rearrange |
| `fuzz.js`, `.txt` | Random additions, removals, drags, size and Container changes around Placed and Pinned Nodes, checked against the rules |
| `many-changes-2.js`, `.txt`, `ten-additions.js`, `.json` | 10 additions, compared with Keep still, Rearrange and the first versions |
| `prices.txt` | The same with other prices for moving Nodes and other shift limits, on 12 orders |
| `suggest.js`, `.txt` | When a fresh layout would be clearly better |
| `plan-ahead.js`, `.txt` | One layout that knows every later Node, with Make room for edits made afterwards |

### Planning ahead

Open `planner.html`: one pane, every mode, and an editor to show what you expect. Rebuild it with `node precompute-plans.js && node bundle-planner.js`.

| File | What it holds |
|---|---|
| `plan.js` | Second version of planning ahead: every step is compact and uses the arrangement of the last one. Also the finishing pass on Edges |
| `precompute-plans.js`, `plans.json` | The plans shown on the page, since planning takes up to 119 s at 30 Nodes |
| `ten-planned.js`, `ten-planned-join.js`, `ten-planned-*.json` | 10 additions in every mode, all with the same Edge pass |
| `user-version-ten.json` | The first version corrected by hand, on the earlier order of additions |
| `user-version-ten-2.json` | The second version corrected by hand, on the present order of additions. The target for the next planner |
| `early-moves.js` | How many Nodes move at each step of the stored plans |

What the hand-corrected version taught:

- Nothing moves before the step that needs it. A second pass, forwards, makes sure of that.
- An Edge ends in the middle of a side unless something is in the way.
- An Edge pays for crossing a Container that neither end belongs to.
- A Node with no Edge yet floats around. That is up to the story, so the test sequence changed and the layout did not.

What the second one adds, not built yet:

- Side-by-side Containers line up: Observability moves up level with the first row of Services.
- Nodes that hang off the same Container stack on one side: `stripe`, `sms`, `email`.
- Parallel lines and line ends need more space between them, even at the price of one crossing.
- The motion was kept as planned: the same Nodes move at every step, plus `stripe` in the last one.

## Recompute: planning an Arrangement

For [Planning an Arrangement: one Recompute for all its steps](https://github.com/Driky/pygmalion/issues/26). Open `recompute.html`: it runs the real planner in Web Workers. Rebuild it with
`cargo build --release && cargo build --release --lib --target wasm32-unknown-unknown && node bench.js && node bundle-recompute.js`.

| File | What it holds |
|---|---|
| `src/plan.rs` | The planner in Rust: full picture, backward pass, forward pass, order of Nodes, Keep still, hand-placed Nodes |
| `src/wire.rs` | Draws the Edges of one step, without an engine |
| `recompute.js` | Turns steps into a request, for Node and for the page |
| `bench.js`, `recompute.txt`, `ten-recompute.json` | Every situation and the 20 random orders, both engines |
| `alone.js`, `alone.txt` | The price of planning together: each step in its plan against the same step planned alone |
| `splits.js` | What it saves to rearrange a part at a big structural change |
| `cut.js`, `cut.txt` | What a Rearrange would gain at each step: the plan split there, against one plan for all steps |
| `fuzz-recompute.js`, `.txt` | 120 random Timelines checked against the rules |
| `where-time-goes.js` | Where the JavaScript planner spent its time |
| `sheet.js`, `one.js` | Draw every step of a situation on one sheet, and write one request |

How it covers what the first planner could not:

- A Node that changes Container or is put somewhere by hand is a new occurrence from that step on. The full picture holds both.
- The full picture uses each Node's largest size. Every step then uses its own.
- Steps joined by Keep still share one picture, so the room is there in advance.
- Placed and Pinned Nodes never move. Everything else is planned around them.
