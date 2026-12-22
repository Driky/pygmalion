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

**Keyframe**:
The value of one property of one **Element** at one moment on the **Timeline**.

**Action**:
A meaningful animation placed on the **Timeline** with a start and a duration, such as revealing an **Element**. It generates **Keyframes** and keeps its intent, so they are recalculated when the **Scene** changes.
_Avoid_: Effect, animation, transition

**Detach**:
To turn an **Action** into ordinary, directly editable **Keyframes**, ending its link to the original intent.
_Avoid_: Bake, flatten, expand

**Marker**:
A named moment on the **Timeline** that can be jumped to. It changes nothing in the picture.
_Avoid_: Step, bookmark, chapter
