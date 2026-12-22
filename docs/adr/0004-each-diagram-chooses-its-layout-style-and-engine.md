# Each Diagram chooses its layout style and engine

A Diagram has a layout style and the engine that provides it, shown together to the author, such as "Directed (Shoal)" or "Compact (TALA)". We chose this over a single engine because the two draw different pictures and neither is better everywhere: Shoal follows one direction, moves less when it lays out again and is about 100 times faster, while TALA is more compact and has fewer bends and crossings.

## Considered Options

- **Shoal only.** Less to test, and no dependency on TALA's one-author port. Large Diagrams become very wide.
- **TALA only.** It was preferred at first for its locked Nodes, but with everything locked it can place a new Node on top of an existing one, so it needs our own placement as much as Shoal does.
- **Naming only the style, and hiding the engine.** Engines could then be swapped silently, but a style could not offer more than one.

## Consequences

- The file format and the agent interface name the engine. A Scene whose engine is no longer available still opens and plays, because positions and routes are saved. Only a new layout needs another engine.
- Pygmalion's own code holds Nodes in place, places new ones and applies pins, the same way for every engine. An engine only makes full layouts and routes Edges.
- An engine's own quirks, such as what a pin is relative to or whether it resizes Nodes, must not reach the author.
- In v1 the choice applies to the whole Timeline, and changing it lays the Diagram out again.
- Shoal is the default and is built first. TALA is in the v1 spec, but v1 can be released without it.
