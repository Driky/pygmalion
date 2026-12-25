# Arrangements are saved, and later edits adjust them

A Diagram has one Arrangement from its start, and a new one from each Rearrange. Each is saved, and an edit made earlier on the Timeline adjusts the later ones as little as possible instead of laying them out again. We chose this because laying out again gives the best picture but moves almost everything: inserting one Node early in the 30-Node reference Scene moved all 27 compared Nodes of the last step with TALA, by 622 px on average, and ruined whatever had been timed or framed there.

The better picture comes from a Recompute, which the author or an agent asks for, typically once all the steps exist. It plans every step of an Arrangement together, so that each step is compact and additions mostly expand what is already there. The order of Nodes stays the same through the whole Arrangement, except for a Node that changes Container or is moved by hand.

## Considered Options

- **Lay out again after every change.** The best picture at each moment, but playback is restless and an early edit reaches every later moment.
- **One layout for the whole Timeline.** Nothing moves during playback, but an early insert still moved all 27 Nodes with TALA.
- **Never lay out again.** Nothing moves, but the picture gets worse with each change: with Shoal, 10 additions gave 23.5 crossings on average against 14.
- **Keep still as the default instead of Make room.** Nothing moves while editing, but with TALA 10 of 20 runs of 10 additions ended with overlaps or an Edge through a Node, against none for Make room.
- **Plan again after every edit.** The best picture without asking, but steps the author has already checked would change on their own.
- **Let a Recompute rearrange part of a Diagram by itself at a big change.** It improved the plan by 11% at most in our tests and moved more Nodes. An author who wants a big move asks for a Rearrange.
- **Let the order of Nodes change between steps.** Crossings and area came out about the same, with 3 order changes per 10 additions instead of almost none.
- **Keep the Diagram editable during a Recompute, and cancel the run on an edit.** One stray drag would throw the run away.

## Consequences

- An author chooses for each Transition: Make room, the default, Keep still or Rearrange. Pygmalion can suggest a Recompute but never makes one by itself. After a Recompute it may mention that a Rearrange would help at a given step, but only where the author already changed a lot of the existing structure, since a Rearrange adds a big move to the video.
- An adjusted Arrangement can be worse than a fresh one. It is marked as changed since it was laid out, and only the author or an agent can ask to Recompute it.
- Placed and Pinned Nodes belong to an Arrangement and survive Recompute. Only Pinned ones carry over into a new Rearrange.
- Make room and Recompute both move Nodes within an Arrangement, so the file stores a position for a Node at each step that moves it, not one per Arrangement.
- Recompute is Pygmalion's own planning on top of the engine's full layouts. It has to know every Node that is ever present in the Arrangement, including those removed before its end.
- A Recompute takes seconds, so it runs in the background and never slows the editor. The Diagram is locked meanwhile, for people and agents alike, and the rest of the Scene stays editable. Only cancelling stops it.
- Adjusting is Pygmalion's own code, never the engine's, so that every engine behaves the same.
