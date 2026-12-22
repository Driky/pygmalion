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
An **Element** that holds others in an arrangement made by hand. Inside a **Diagram** it is a single **Node**, and layout never rearranges its contents.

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
The kind of arrangement automatic layout gives a **Diagram**, such as a strict flow in one direction or a compact drawing. One or more layout engines can provide the same style.
_Avoid_: Layout mode, algorithm

**Pinned**:
Said of a **Node** that was placed by hand, so automatic layout leaves it where it is and works around it.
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

**Recording range**:
The part of the **Timeline** that becomes a video. It never changes the **Scene**, whose own length follows its content.
_Avoid_: Scene duration, work area
