# Arrangements are saved, and later edits adjust them

A Diagram has one Arrangement from its start, and a new one from each Rearrange. Each is saved, and an edit made earlier on the Timeline adjusts the later ones as little as possible instead of laying them out again. We chose this because laying out again gives the best picture but moves almost everything: inserting one Node early in the 30-Node reference Scene moved all 27 compared Nodes of the last step with TALA, by 622 px on average, and ruined whatever had been timed or framed there.

## Considered Options

- **Lay out again after every change.** The best picture at each moment, but playback is restless and an early edit reaches every later moment.
- **One layout for the whole Timeline.** Nothing moves during playback, but an early insert still moved all 27 Nodes with TALA.
- **Never lay out again.** Nothing moves, but the picture gets worse with each change: with Shoal, 10 additions gave 23.5 crossings on average against 14.

## Consequences

- An author chooses for each Transition: Make room, the default, Keep still or Rearrange. Pygmalion can suggest a Rearrange but never makes one by itself.
- An adjusted Arrangement can be worse than a fresh one. It is marked as changed since it was laid out, and only the author or an agent can ask to Recompute it.
- Placed and Pinned Nodes belong to an Arrangement and survive Recompute. Only Pinned ones carry over into a new Rearrange.
- An added Node has a position in each Arrangement where it is present, so the file stores several positions for a Node.
- Adjusting is Pygmalion's own code, never the engine's, so that every engine behaves the same.
