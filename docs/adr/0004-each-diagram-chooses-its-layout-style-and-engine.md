# Each Arrangement chooses its layout style and engine

Each Arrangement of a Diagram has a layout style, the engine that provides it and the engine's settings. The author sees style and engine together, such as "Directed (Shoal)" or "Compact (TALA)". We chose this over a single engine because the two draw different pictures and neither is better everywhere: Shoal follows one direction, moves less when it lays out again and is about 100 times faster, while TALA is more compact and has fewer bends and crossings.

## Considered Options

- **Shoal only.** Less to test, and no dependency on TALA's one-author port. Large Diagrams become very wide.
- **TALA only.** It was preferred at first for its locked Nodes, but with everything locked it can place a new Node on top of an existing one, so it needs our own placement as much as Shoal does.
- **Naming only the style, and hiding the engine.** Engines could then be swapped silently, but a style could not offer more than one.

## Consequences

- The file format and the agent interface name the engine. A Scene whose engine is no longer available still opens and plays, because positions and routes are saved. Only a new layout needs another engine.
- Pygmalion's own code holds Nodes in place, places new ones and applies pins, the same way for every engine. An engine only makes full layouts and routes Edges. A Recompute uses even less of it: the engine's layouts are starting points, and Pygmalion draws the Edges itself, because it compares far too many pictures to ask an engine to route each one.
- An engine's own quirks, such as what a pin is relative to or whether it resizes Nodes, must not reach the author.
- The choice is a setting of the Rearrange that starts the Arrangement, or of the Diagram for its first one. A new Rearrange takes over the choice in force. Changing it recomputes that Arrangement only. This was first decided for the whole Timeline, and changed once Arrangements were saved separately ([ADR 0005](0005-arrangements-are-saved-and-later-edits-adjust-them.md)).
- Shoal is the default and is built first. TALA is in the v1 spec, but v1 can be released without it.
