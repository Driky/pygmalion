# People and agents share one undo history

People and agents change a Scene through the same operations in the core library, and every change lands in one history, in order, with its author. The core records the old and new value of everything a step changed, including what it caused elsewhere, such as adjusted Arrangements. Undo puts the old values back. We chose this because an agent works for the person: consent cannot stop a local program from changing a Scene, so being able to undo what an agent did is the real safety net.

An operation is one thing an author means, such as "place `db` here", and the core works out the consequences. One gesture by a person is one undo step. So is one call by an agent, however many operations it holds, and it is applied whole or not at all.

## Considered Options

- **One history per author**, as in Figma, tldraw and Excalidraw. It suits several people with separate intentions, but a person could not simply undo what an agent just did.
- **Small property changes as the operations.** Undo is easy, but every client would have to get the sequence behind "add a Node" right, and could stop halfway.
- **Undoing with the opposite operation.** It is often wrong: Make room shifts Nodes to fit a new one, and deleting that Node leaves the gap open. A Recompute has no opposite.
- **Keeping a version of the whole Scene per step.** Exact, but it cannot take back one step and keep the later ones.
- **Selecting as an undo step**, as in tldraw and Excalidraw. Clicking through 15 Nodes would put 15 steps in front of the last real change.
- **Locking the file.** Locks work differently on each system, and saving safely replaces the file, which leaves the lock on the old one.
- **Merging two versions of a file.** Element IDs would make it possible, but the Arrangements of the two versions can disagree.
- **Keeping the history in the file.** A Scene sent to someone would still contain what its author deleted.

## Consequences

- Only the core can change a Scene, in one place that records every change. No operation has undo code of its own.
- Undo and redo never run layout, so redoing a Recompute is instant and gives the same picture.
- One step can be reverted while keeping the later ones, unless one of them depends on it. That check is real work to build and test.
- An agent can undo only its own steps, and only while they are the latest.
- A person's edit always applies. An agent's call is refused if someone else has set the same value since the revision it is based on, so agents pass that revision with every call.
- An operation says whether it Records a change at a moment or Corrects the existing value. The core never guesses, and only the editor has a default.
- When something else changes the file, the person or agent is told, and chooses to reload it or overwrite it. Without a lock, two saves within a few milliseconds can still lose one, which is noticed at the next call.
- The history survives a crash, through the recovery copy, but not closing the file. A headless agent's changes therefore cannot be undone once its process ends, so Pygmalion keeps a copy of the file from before them. That copy can be turned off.
- Several people working together would need a history each. Authors on steps and reverting a single step leave room for that.
