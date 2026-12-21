# Timeline features in Blick and comparable editors

Research for [issue #2](https://github.com/Driky/pygmalion/issues/2). It feeds the animation model ([#10](https://github.com/Driky/pygmalion/issues/10)) and the Timeline UI ([#15](https://github.com/Driky/pygmalion/issues/15)).

All sources were read on 2026-12-21. Claims come from official docs or source code. Text marked **Inference** is a conclusion, not a sourced fact. Nothing was tested in a running app.

## Short answer

- Blick is a footage editor in beta. Its strength is interaction: hold-key tools, instant scrubbing, and Keyframe lanes that open under a clip. Its script API runs the same code as its UI.
- Blick has no equivalent of an Action, no documented nesting, and no timing relations between clips. It is a good reference for the Timeline UI, and a weak one for the animation model.
- The model problems are solved better elsewhere: Excalimate and Apple Motion (generated motion and Detach), Blender (stacked layers), Cavalry (Markers that drive timing, sequencing), Motion Canvas (named events), and D2 and Keynote (diagram states).
- For Diagrams, relative timing matters more than ripple trimming. Slip, rate stretch, linked audio and video, proxies, and waveforms only serve footage.
- [Excalimate](https://github.com/excalimate/excalimate) already combines diagrams, Actions that generate Keyframes, Detach, and an MCP server. It is the closest prior art found.

## Blick

Version read: Beta 0.5.2 ([changelog](https://blickeditor.com/changelog)). Unless noted, claims in this section come from the [documentation](https://blickeditor.com/documentation), which is one page. Section names are given in brackets.

### What makes it powerful

| Feature | How it works | Section |
| --- | --- | --- |
| Hold-key tools | Hold S for knife, D for slip, R for rate stretch, A for ripple trim, M for marker. Releasing the key leaves the mode. A chip shows the active mode, and the status bar shows what the mouse buttons do. | Navigating the Timeline |
| Consistent mouse rules | Left click selects or seeks, left drag moves or scrubs, right drag box-selects, middle drag pans. | Navigating the Timeline |
| Keyframe lanes in place | The Keyframe editor expands below the selected clip, one lane per animated property. Views: dope sheet, curve editor, or both. | Keyframe Editor |
| Editing across clips | With several clips selected, all their lanes show, and selected Keyframes drag together. | Working across several clips |
| Keyframes that belong to the clip | Moving a clip moves its Keyframes. Keyframes may sit outside the clip bounds. | Working across several clips |
| Ripple as a modifier | Ripple can be switched on or off during a trim drag. | Ripple Editing |
| Shuttle and stepping | J, K, L play backward, stop, and forward, up to 32x. Comma and period step one frame. | Playhead |
| Overview | The scrollbar is a minimap of the whole timeline. | Scroll |
| Command palette | Searches every action and setting. | Command palette, [home page](https://blickeditor.com/) |

### How it handles each topic

- **Tracks**: separate video and audio sections. Track order is draw order. Tracks have lock, hide or mute, and solo. One track per section is selected, and paste lands relative to it. Tracks are not tied to an object; any clip can sit on any track of its kind. *(Timeline Panel, The selected track)*
- **Clips**: video, audio, image, text, and color. Text and image clips have no fixed length. *(Edit clips)*
- **Keyframes**: enabled per property. While enabled, editing the value writes a Keyframe at the playhead. Switching Keyframes off keeps them and restores the static value. Multi-component properties, such as Position, share Keyframe times until the user decouples them. *(Keyframe Controls, Components)*
- **Easing**: six presets (Linear, Hold, Ease in, Ease out, Easy ease, Swish) and custom Bézier handles. The preset is shown by the Keyframe's shape. A separate smoothing knob softens a whole lane without changing stored values. *(Presets, Handles, Keyframe Controls)*
- **Snapping**: clip edges snap to clip edges and the playhead, with a threshold in settings. Clips and markers snap to each other. *(Move clips, Navigating the Timeline)*
- **Ripple**: shifts everything after the edit on all unlocked tracks. *(Ripple Editing)*
- **Markers**: comments pinned to a time. They snap but drive nothing. The limit is 256 per project. *(Navigating the Timeline; [changelog](https://blickeditor.com/changelog), 0.4.0)*
- **Grouping**: linked clips select and move together. "Set as synced" remembers an alignment and offers to restore it. *([changelog](https://blickeditor.com/changelog), 0.4.0)*
- **Nesting**: the documentation and changelog mention no compound clips or nested timelines. Absence from the docs is not proof.

### Scripting and agent access

Blick has a script server, added in 0.4.0 and still marked beta. The docs mention no MCP server. It listens on localhost and needs a licence. *(Scripting)*

Worth learning from:

- "A command changes the project with the same code as the UI", and each command is one undo step.
- `batch` runs several commands as one undo step. It stops at the first error.
- `commands.list` and `types.list` describe the API, so a client can discover it.
- Tracks and clips use handles with a generation number, so a stale handle is detected.
- `keyframe.add` accepts a preset name. `keyframe.set_handles` accepts exact curves.
- Errors have codes, such as `not_found`, `not_ready`, and `bad_params`.

Worth avoiding:

- Markers are addressed by index, and the index changes when another marker is added or moved. Keyframes are addressed by time, not by an id.
- `screenshot.start` is asynchronous, writes a file, and needs an open monitor panel. An agent cannot simply ask for a frame at a time.
- Keyframe positions use timeline time while handle offsets use source time.

## Comparable tools

### Motion and video editors

**Apple Motion** has Behaviors, which are motions without Keyframes, close to an Action.

- [Convert to Keyframes](https://support.apple.com/guide/motion/convert-behaviors-to-keyframes-motn13743c3a/mac) is its Detach. It converts every Behavior on the object, because Behaviors share parameters. One cannot be converted alone.
- The result can be "a very large number of keyframes", so there is a separate Reduce Keyframes command. Some Behaviors cannot be converted at all.
- A Behavior and Keyframes on one parameter are combined into one value ([guide page](https://support.apple.com/guide/motion/combining-behaviors-with-keyframes-motn13743116/mac)).

**Final Cut Pro** replaces tracks with relations.

- In the [Magnetic Timeline](https://support.apple.com/guide/final-cut-pro/intro-to-the-magnetic-timeline-verb8fcfc133/mac), clips in the primary storyline close up on their own, and connected clips move with the clip they are attached to.
- [Compound clips](https://support.apple.com/guide/final-cut-pro/intro-to-compound-clips-verbbd3496b/mac) nest. Editing one changes all its instances, unless an instance is made independent.
- [Snapping](https://support.apple.com/guide/final-cut-pro/snap-to-items-in-the-timeline-ver9f7888dc3/mac) covers clip edges, playhead, markers, Keyframes, and ranges. Holding N toggles it for the moment.

**Blender** (5.3 manual) separates Keyframes from reusable strips. Blender's own "action" is a block of Keyframes, not Pygmalion's Action.

- In the [NLA editor](https://docs.blender.org/manual/en/latest/editors/nla/introduction.html), strips sit on stacked tracks, and higher tracks take precedence.
- Each strip has an explicit [blend mode](https://docs.blender.org/manual/en/latest/editors/nla/sidebar.html) (Replace, Add, Multiply, Subtract, Combine) and an extrapolation mode (Hold, Hold Forward, Nothing).
- [Tab enters Tweak Mode](https://docs.blender.org/manual/en/latest/editors/nla/editing/strip.html), which opens a strip's Keyframes and returns with Tab. The same page covers Bake Action, which writes a Keyframe on every frame, and meta strips for grouping.
- [Markers](https://docs.blender.org/manual/en/latest/animation/markers.html) come in two kinds: scene markers, and pose markers that belong to an action.

**Cavalry** is a procedural 2D motion tool.

- [Time Markers](https://cavalry.studio/docs/user-interface/menus/window-menu/scene-window/time-markers/) can be connected to Keyframes and clip ends. Moving the marker moves them.
- A [Scheduling Group](https://cavalry.studio/docs/nodes/utilities/scheduling-group/) sequences or staggers its children. Lengthening one child ripples to the others.
- [Keyframe Layers](https://cavalry.studio/docs/user-interface/menus/window-menu/scene-window/keyframe-layers/) add to or overwrite lower layers, with an animatable strength.
- [Keybars](https://cavalry.studio/docs/user-interface/menus/window-menu/scene-window/time-editor/) join pairs of Keyframes. Dragging one moves the whole segment. A dashed bar means the value does not change.
- [Pre-comps](https://cavalry.studio/docs/nodes/shapes/composition/pre-comp-overrides/) are nested compositions with chosen properties exposed as overrides.
- [Release 2.8](https://cavalry.studio/docs/tech-info/release-notes/2.8/2-8-0-release-notes/) (2026-09-30) added a [local MCP server](https://cavalry.studio/docs/tips/ai-automation-with-claude/). The app must be running.

**Rive** builds interactive animation.

- The [timeline](https://rive.app/docs/editor/animate-mode/timeline) lists one row per keyed object, with property rows below. It has search, "Show Selected", one-property filters, object summary bars, and an all-Keyframes row.
- [Staggering](https://rive.app/docs/editor/animate-mode/keys) is a drag gesture on selected Keyframes, and follows row order.
- It separates two easings ([graph editor](https://rive.app/docs/editor/animate-mode/graph-editor)). *Cubic* is a normalised curve between two Keyframes, like CSS. *Cubic Value* has handles in time and value.
- Its [MCP server](https://rive.app/docs/editor/ai/mcp) edits Keyframes and interpolation, and needs the desktop app open. A [CLI](https://rive.app/docs/editor/ai/agent-vs-cli) lets agents work on project files without the editor.

### Code-driven tools

- **Motion Canvas**: code calls `waitUntil('event')`, and the [event](https://motioncanvas.io/docs/time-events/) appears in the editor as a draggable pill. Moving it moves all later events, and Shift prevents that. An event can also set a duration. [Flow generators](https://motioncanvas.io/docs/flow/) compose motion: `all`, `any`, `chain`, `delay`, `sequence`.
- **GSAP**: a [position parameter](https://gsap.com/resources/position-parameter/) places a tween at an absolute time, at a label, or relative to the previous tween's start or end. For conflicts, [`overwrite`](https://gsap.com/docs/v3/GSAP/Tween/) defaults to doing nothing; `"auto"` stops only the conflicting properties of the other tween.
- **Theatre.js**: [aggregate Keyframes](https://www.theatrejs.com/docs/latest/manual/sequences) on an object row stand for all child Keyframes at that time. A focus range loops one part. The [repository](https://github.com/theatre-js/theatre) was last pushed on 2024-08-14.
- **Remotion**: [Sequences](https://www.remotion.dev/docs/sequence) nest, and each child counts time from its parent's start. The [Studio](https://www.remotion.dev/docs/studio/interactivity) edits Keyframes and easing and writes them back to code. Easings that do not fit one cubic Bézier are shown as computed and cannot be edited.
- **Manim**: [`lag_ratio`](https://docs.manim.community/en/stable/reference/manim.animation.composition.AnimationGroup.html) staggers a group by a fraction of each animation. [Sections](https://docs.manim.community/en/stable/tutorials/output_and_config.html) split one scene into separate videos.

### Diagram and presentation tools

**D2** has no timeline. A Diagram is a list of boards.

- Each [step](https://d2lang.com/tour/steps/) inherits from the one before and holds only the changes.
- [Animation](https://d2lang.com/tour/animation/) is marked alpha. `animate-interval` and `animate-duration` control all steps. Style changes and grid cells animate, matched by ID. A pinned shape moves only when its coordinate is bound to a variable.
- This is new: the [release notes](https://github.com/d2lang/d2/releases) add animated transitions in v0.10.0 (2026-11-27) and MP4 and WebM export in v0.10.1 (2026-11-30).

**Keynote** offers two models.

- [Builds](https://support.apple.com/guide/keynote/change-build-order-and-timing-tan3ad5f8d82/mac) form an ordered list. Each starts on click, with a build, or after a build, plus a delay.
- [Magic Move](https://support.apple.com/guide/keynote/add-transitions-tanff5ae749e/mac) animates between two slides. Shared objects move, and others fade in or out.

**Excalimate** animates Excalidraw drawings. It is MIT-licensed. Commit [`8911c87`](https://github.com/excalimate/excalimate/tree/8911c8708018d46c5e3463b8bd009ddfb0d7dd5e) was read. Its README warns that much of the code was built with AI and that cleanup is ongoing.

- It has [three levels](https://github.com/excalimate/excalimate/blob/8911c8708018d46c5e3463b8bd009ddfb0d7dd5e/docs/v2-user-guide.md): Magic (presets), Sequence (ordered actions), and Studio (tracks and Keyframes).
- An action generates tracks and owns them. Its status is `managed`, `customized`, `disabled`, or `detached`. Editing a generated Keyframe marks the action `customized`, which stops regeneration. Detaching keeps the tracks and stops regeneration.
- Start modes are `absolute`, `afterPrevious`, and `withPrevious`, with a stagger across targets ([compiler](https://github.com/excalimate/excalimate/blob/8911c8708018d46c5e3463b8bd009ddfb0d7dd5e/packages/animation-core/src/compiler.ts)).
- A customized or detached action still holds its place in the sequence, using its original timing values. **Inference**: if its Keyframes are then retimed, later actions do not follow.
- When two managed actions drive one property, their Keyframes are joined into one track, with a hold between them. A later hand-made track replaces an earlier one ([runtime](https://github.com/excalimate/excalimate/blob/8911c8708018d46c5e3463b8bd009ddfb0d7dd5e/packages/animation-core/src/runtime.ts)). **Inference**: the result depends on list order, and overlaps are not reported at this layer.
- Its [MCP server](https://github.com/excalimate/excalimate/blob/8911c8708018d46c5e3463b8bd009ddfb0d7dd5e/docs/mcp-v2.md) shares the schema and compiler with the browser app, and changes appear live. The README tells agents to use actions before raw Keyframes.

## What matters for Diagrams

This table is judgement, based on the findings above and the product context in [#1](https://github.com/Driky/pygmalion/issues/1).

| Feature | For Diagrams | Why |
| --- | --- | --- |
| Keyframe lanes, dope sheet | Essential | Needed for direct Keyframes and Detach |
| Easing presets, Hold | Essential | Most Diagram motion is a preset ease |
| Value curve editor | Useful, can come later | Matters for polish; most properties go from A to B |
| Relative timing (after, with, offset) | Essential | Explanations are sequences; inserting a step must shift the rest |
| Stagger | Essential | Revealing many nodes or edges is common |
| Markers that drive timing | High | Named beats, and later sync to narration |
| Object rows, summary bars, filters | Essential | One Diagram may have many Elements, each with several properties |
| Scrubbing, frame step, loop a range | Essential | Any frame must be computable directly |
| Snapping | Essential | To Keyframes, Action edges, Markers, playhead, frames |
| Ripple | Useful in another form | Insert or remove time, or follow a relation; not closing gaps in footage |
| Nesting | Useful, can come later | Reused sequences, sections |
| Element visibility span | High | When an Element exists; the Diagram equivalent of a clip |
| Track lock, hide, solo | Useful | Isolating a part of a dense Diagram |
| Hold-key tools, command palette | Useful | Speed, whatever the content |
| Slip, rate stretch of media, reverse | Footage only | They need source media. Scaling a group of Keyframes is still useful |
| Linked audio and video, clip sync | Footage only | Until audio tracks exist |
| Knife, range extract, gap removal | Mostly footage | Diagrams have few continuous clips to cut |
| Proxies, bins, color strips, waveforms, J/K/L at 32x | Footage only | They address long recordings. Waveforms return with audio |

**Inference on scrubbing**: Blick's hard problem is decoding video. For Diagrams, it is evaluating the scene at any time without replaying from the start. The model should make state a function of time.

## What this means for the waiting decisions

These are options and recommendations. The decisions are open.

### Animation model (#10)

**1. What a track belongs to**

- A. Free tracks holding any clip, as in Blick. Familiar, but track order would compete with the Diagram's own draw order.
- B. One row per Element, with property lanes below, as in Rive.
- C. Relations without tracks, as in Final Cut Pro.
- **Recommendation: B.** An Action with several targets still needs one place to be shown as a whole, so also give Actions a view of their own. This departs from Blick on purpose.

**2. How an Action relates to its Keyframes**

- A. Generate once, then forget the Action. Simple, but the intent is lost.
- B. Keep the Action as the source and compute its Keyframes. Detach makes them ordinary.
- C. As B, but editing a generated Keyframe silently changes the Action's state, as Excalimate does.
- **Recommendation: B, with an explicit Detach.** Show generated Keyframes read-only until then. Detach should affect one Action, unlike Motion, and should write only the Keyframes needed, not one per frame. That requires every Action to be expressible as a small set of Keyframes and easings. Any Action that cannot be, such as motion along a rerouting edge, needs a stated rule.

**3. Two sources on one property**

- A. Forbid overlaps. Clear, but strict for quick editing.
- B. Order decides, with later starts replacing earlier ones.
- C. Explicit layers with blend modes, as in Blender and Cavalry.
- **Recommendation: B with a visible warning, returned to agents as well.** Hand-written Keyframes win over an Action within their span. Leave room for C, but do not build it in v1. Avoid implicit combining, as in Motion, because the result is hard to predict.

**4. Timing**

- A. Absolute times only.
- B. An ordered list with "after previous" and "with previous", as in Keynote and Excalimate.
- C. An anchor to a named thing: an Action's start or end, or a Marker, plus an offset. Absolute time is one kind of anchor.
- **Recommendation: C, with B as shortcuts in the UI.** "Previous" breaks when the list is reordered; an anchor by id does not. The model needs rules for cycles and for a deleted anchor. After a Detach, the Action's start and end should follow the real Keyframes, which avoids the Excalimate drift described above.

**5. Markers**

- A. Comments only, as in Blick.
- B. Named times that Actions and Keyframes can be anchored to, as in Cavalry and Motion Canvas.
- **Recommendation: B.** Moving a Marker then moves what depends on it. This also prepares narration without adding audio in v1.

**6. Easing**

- A. Normalised curves between two Keyframes, as in CSS and Rive's Cubic.
- B. Handles in time and value, as in Blick.
- **Recommendation: A for v1**, with named presets, Hold, and custom cubic Béziers. It works for colors and positions alike, survives a change of value, and is easy for an agent to write. Decide early whether spring or bounce is needed, since one cubic Bézier can overshoot once but cannot oscillate.

**7. Time base and nesting**

- Store time exactly, not as floating-point seconds. Blick uses integer nanoseconds; [OpenTimelineIO](https://opentimelineio.readthedocs.io/en/latest/tutorials/otio-timeline-structure.html) uses a value and a rate. Snap to frames in the UI. **Recommendation: integer ticks independent of the export frame rate.**
- Store Keyframe times relative to their owner, so moving a group is one change. Full nested timelines can wait if groups exist in the model.

### Timeline UI (#15)

- **Two levels, one Timeline.** Show Actions as bars on Element rows. Expand a row in place to see lanes, as Blick does, instead of opening another window.
- **Density.** Prototype with a Diagram of about 100 Elements. Try collapsed summary bars, "show selected", filter by property, and search, as in Rive. Add aggregate Keyframes on collapsed rows.
- **Take from Blick**: hold-key tools with a visible mode, consistent mouse rules, a minimap scrollbar, Keyframe shapes that show the preset, and editing Keyframes across several objects.
- **Take from others**: draggable segments between Keyframes (Cavalry), stagger by dragging (Rive), and a loop range (Theatre.js).
- **Ripple**: test "insert time here" and "move everything after". Relations between Actions may make both rare.
- **Agents**: every gesture needs a named operation. Stagger, retime, and Detach should be single operations, not many Keyframe edits.

### Agent interface

Useful for the MCP ticket, though it does not wait on this one:

- Use one command layer for UI and agents, with atomic batches that undo as one step.
- Give every object a stable id, including Keyframes and Markers.
- Offer a direct "render the frame at time T" call that needs no open window.
- Cavalry's and Rive's MCP servers need the app open; Rive covers headless work with a separate CLI. Pygmalion's plan to serve both from one core remains a real difference.

## Risks and new questions

- **Prior art.** Excalimate covers much of the same idea: Actions, Detach, and MCP. D2 gained animated steps and MP4 export within the last month. The v1 spec should say what Pygmalion does better. Candidates are automatic layout over time, a native editor, headless frames, and depth of the Timeline.
- **States or Actions?** D2, Keynote, and Excalimate's Smart Transitions let the author describe two Diagram states and derive the motion. This suits layout changes and suits agents. The map has no ticket for it. It could be an Action type ("go to this state") or a separate concept. It touches #10 and the ticket on layout over time.
- **Blick as the reference.** The map names Blick as the Timeline reference. The findings support that for interaction only. A note on the map may prevent the model from inheriting footage concepts.

## Not verified

- No app was run. Feel, performance, and undocumented behaviour are unknown.
- Blick's home page videos were not watched. Its nesting support is unknown beyond the docs' silence.
- After Effects: Adobe's help site refused automated access (HTTP 403), so it is left out. It is the main gap in this comparison.
- DaVinci Resolve and Premiere Pro were not studied. Only unofficial copies of Resolve's scripting docs were found.
- Apple Motion's exact order of operations for Behaviors and Keyframes was not confirmed.
- Excalimate's source was read in part: the compiler, the runtime, and the docs. Its tests were not run.
- Beta or alpha features may change soon: Blick's script commands, D2's animation, and MCP servers in general.
