# Pygmalion

Pygmalion is an app for authoring animated diagrams, used equally by people and by agents.

## Language

**Scene**:
What an author creates and animates: a set of **Elements** and the **Timeline** that animates them.
_Avoid_: Composition, canvas, presentation

**Element**:
A thing placed in a **Scene**, directly or inside a **Diagram**. It is usually visible.
_Avoid_: Object, shape, item

**Diagram**:
An **Element** that arranges the **Nodes** inside it, and the **Edges** between them, by automatic layout.
_Avoid_: Graph, chart

**Node**:
The role any **Element** other than an **Edge** takes when it is placed in a **Diagram**: it stands for one thing in what is being explained.
_Avoid_: Box, vertex

**Edge**:
An **Element** drawn between two ends, each attached to another **Element** anywhere in the **Scene** or left loose.
_Avoid_: Link, connector, arrow

**Group**:
An **Element** that holds others where they were put by hand. Inside a **Diagram** it is a single **Node**, and layout never rearranges its contents.

**Container**:
A shape with other **Elements** inside it, such as a box named "VPC". Inside a **Diagram**, layout arranges its contents.
_Avoid_: Frame, cluster, subgraph

**Camera**:
The invisible **Element** that decides which part of a **Scene** is in shot. A **Scene** has exactly one.
_Avoid_: Viewport, view

**Effect**:
A visual treatment in the style of an **Element**, such as a glow or an animated gradient, with settings that can be animated.
_Avoid_: Filter, shader

**Look**:
The set of defaults and drawing rules that gives a **Scene** its appearance wherever its author made no style choice.
_Avoid_: Theme, skin

**Layout style**:
The kind of **Arrangement** automatic layout produces, such as directed, where everything runs one way, or compact. One or more layout engines can provide the same style.
_Avoid_: Layout mode, algorithm

**Arrangement**:
Where the **Nodes** and **Edges** of a **Diagram** are, from its start or from one **Rearrange** to the next. Each has its own **Layout style**. Smaller changes adjust it without starting a new one.
_Avoid_: Layout, picture, state

**Rearrange**:
To lay out a whole **Diagram** again in a **Transition**, starting a new **Arrangement**.
_Avoid_: Relayout, reflow, tidy

**Make room**:
To fit a change into the current **Arrangement** by shifting **Nodes** just enough, without changing their order.
_Avoid_: Reflow, push

**Keep still**:
To fit a change into the current **Arrangement** without moving any **Node** already there.
_Avoid_: Hold, freeze

**Recompute**:
To lay out an existing **Arrangement** again, planning all its steps together without changing the order of **Nodes**, and leaving every other one as it is.
_Avoid_: Refresh, rebuild

**Placed**:
Said of a **Node** put somewhere by hand. It stays there until the next **Rearrange**, which is free to move it.
_Avoid_: Moved, fixed

**Pinned**:
Said of a **Node** put somewhere by hand that new **Rearranges** also have to work around, until it is unpinned.
_Avoid_: Locked, fixed

**Size**:
The room an **Element** takes up. Changing the size of a **Node** affects layout.
_Avoid_: Scale

**Scale**:
A magnification applied to an **Element** for emphasis. It never affects layout.
_Avoid_: Size, zoom

**Present**:
Said of an **Element** that exists at a given moment on the **Timeline**. A present **Element** takes part in layout even when it is invisible, and an absent one does not.
_Avoid_: Active, enabled

**Timeline**:
The time axis of a **Scene**, holding its **Actions**, **Keyframes** and **Markers**.
_Avoid_: Sequence, storyboard

**Track**:
Everything that changes one property of one **Element** along the **Timeline**.
_Avoid_: Lane, layer, channel

**Keyframe**:
The value of one property of one **Element** at one moment on the **Timeline**, set directly by an author.

**Action**:
A meaningful animation placed on the **Timeline** with a start and an end, such as revealing an **Element**. It keeps its intent, so its motion always follows the current **Scene**.
_Avoid_: Effect, animation, transition

**Transition**:
An **Action** that holds a set of changes to the **Scene**, such as an added **Node**, and animates everything those changes affect.
_Avoid_: Step, state, slide

**Follow**:
An **Action** that sets a property from a value provided by another **Action**, such as a counter that rises as particles arrive.
_Avoid_: Expression, formula, binding

**Temporary**:
Said of an **Action** that adds to the current value of a property and leaves no trace when it ends, such as a shake. Every other **Action** is lasting: its final value holds.
_Avoid_: Additive, transient

**Link**:
To tie the start or end of an **Action**, or a **Marker**, to another **Action** or **Marker** with an offset, so that it moves when the other one does.
_Avoid_: Anchor, attach, parent

**Conflict**:
Two changes to the same property that came to overlap in time through an edit made elsewhere, and that the author still has to resolve.
_Avoid_: Collision, clash

**Detach**:
To turn an **Action** into ordinary, directly editable **Keyframes**, losing the original intent. Not every **Action** allows it.
_Avoid_: Bake, flatten, expand

**Release**:
To make an attached end of an **Edge** loose at a moment on the **Timeline**.
_Avoid_: Detach, disconnect

**Attach**:
To connect a loose end of an **Edge** to an **Element**, possibly at a moment on the **Timeline**.
_Avoid_: Link, bind

**Marker**:
A named moment on the **Timeline** that can be jumped to and that **Actions** can be linked to. It changes nothing in the picture.
_Avoid_: Step, bookmark, chapter

**Export range**:
The part of the **Timeline** that becomes a video. It never changes the **Scene**, whose own length follows its content.
_Avoid_: Recording range, scene duration, work area

**Operation**:
One change to a **Scene** as its author means it, such as placing a **Node** or pinning it, together with everything that follows from it.
_Avoid_: Command, mutation

**Undo step**:
One or more **Operations** by one author that are applied together and undone together.
_Avoid_: Transaction, history entry

**Record**:
To make a change that starts at a chosen moment on the **Timeline** and leaves everything before it as it was.
_Avoid_: Capture, auto-key

**Correct**:
To change a value where it was set, whether as a starting value or by an earlier change, instead of adding a change at the current moment.
_Avoid_: Fix, overwrite

**Revert**:
To take back a single **Undo step** while keeping the ones made after it.
_Avoid_: Roll back, undo
