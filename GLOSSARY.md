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
An **Element** made of **Nodes** and **Edges**, which it arranges by automatic layout.
_Avoid_: Graph, chart

**Node**:
An **Element** of a **Diagram** that stands for one thing in what is being explained.
_Avoid_: Box, vertex

**Edge**:
An **Element** of a **Diagram** that connects two **Nodes**.
_Avoid_: Link, connector, arrow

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
