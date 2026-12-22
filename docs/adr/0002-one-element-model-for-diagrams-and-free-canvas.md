# Diagrams and the free canvas share one Element model

Node is a role that any Element except an Edge takes when it is placed in a Diagram, not a type of its own, and an Edge can connect any two Elements in the Scene. We chose this because Diagrams and the free canvas have equal standing: an Element can move between them and keep its identity, style and animation, and flows and styling work on every Edge.

## Considered Options

- **A separate Node type**, with its own label and icon. Every move in or out of a Diagram becomes a conversion that can lose work.
- **Edges only inside a Diagram, with a simpler arrow for the free canvas.** This creates two connection concepts, and a note outside a Diagram could not point at a Node inside it.

## Consequences

- Only Edges attached at both ends inside the same Diagram influence its layout. All others follow their ends.
- A Group inside a Diagram is one Node whose contents layout never touches. A Container's contents are arranged by layout.
- Layout sets the place of a Node, and its size unless the author sets it. Offset, scale, rotation and opacity apply on top and never trigger layout.
