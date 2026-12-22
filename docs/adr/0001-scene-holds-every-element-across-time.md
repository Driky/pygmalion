# A Scene holds every Element that ever appears

A Scene is one set of Elements covering its whole Timeline, and the Timeline says when each one is present and how its properties, container and connections change. We chose this over storing a starting state plus changes, or a series of full states, because editing an earlier moment must keep later work: each Element exists once, so inserting a Node early cannot break what later moments refer to.

## Considered Options

- **A series of full states**, like the steps in D2. Simple to picture, but the same Element is described again in each state, so an early edit has to be carried through all the later ones.
- **A starting state plus add and remove changes.** What exists at a given moment is known only by replaying the changes, and later changes can refer to something an earlier edit removed.

## Consequences

- Absent and invisible are different. An absent Element takes no part in layout. An invisible one is present and does.
- By default an Edge is absent when an Element it is attached to is absent, and contents are absent when their Container or Group is. An author can separate them first, by making the end of the Edge loose or moving the contents out.
- The editor must make clear which Elements are present at the current moment.
