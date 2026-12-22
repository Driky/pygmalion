# Actions are computed, not stored as Keyframes

An Action is a rule that gives the value of what it animates at any moment in its span. It does not write Keyframes into the Scene. We chose this because an Action must adapt when an earlier moment is edited, and because some motion, such as a burst of particles along a moving Edge, cannot be expressed as a few Keyframes.

## Considered Options

- **Every Action generates Keyframes**, regenerated when the Scene changes. Simple to play back, but flows along an Edge would need a separate concept, and so would physics later.
- **Two kinds of Action**, one that generates Keyframes and one that does not. Every feature that touches Actions would then have to handle both.

## Consequences

- Any moment gives the same picture whether it is reached by scrubbing, playback or export. An Action that simulates must therefore be repeatable, for example by caching its simulation.
- An Action starts from the value the property has at that moment, unless its author sets a start. Its cost and its result can depend on what comes before it.
- Each type of Action says whether it can be Detached. A burst of particles cannot.
- An Action's motion may come from recorded samples, which leaves room for physics and for baking a simulation after v1.
- The Scene never stores full states. A Transition holds only the changes made at its moment, in line with [ADR 0001](0001-scene-holds-every-element-across-time.md).
