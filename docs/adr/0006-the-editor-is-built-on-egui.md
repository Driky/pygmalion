# The editor is built on egui, with its logic kept apart

The editor's interface uses egui. What the editor knows and decides, such as the selection, the zoom, snapping and what a drag means, lives in a crate of its own that does not depend on egui. We chose egui because it shows our GPU-drawn Scene without copying frames through the CPU, in published versions, and supports screen readers. Of the toolkits we compared, no other offered all of that with free drawing and an open-source licence, without a patch. We keep the logic apart so that it can be tested without a window and would survive a change of toolkit.

egui is known for developer tools, and its default look shows it. A prototype styled as a commercial editor was judged good enough in look, layout, complex controls and keyboard use.

## Considered Options

- **Iced.** It looked the same and felt no better. It has no screen reader support, and matches our renderer's wgpu version only in unreleased code. It also dropped about 1 frame in 7 and ignored trackpad pinch, but both have small fixes. Its panels and complex controls were never built, so that comparison is missing.
- **GPUI.** It can share GPU frames only on macOS.
- **Slint.** Its royalty-free licence is not open source, and it has no free drawing for the Timeline.
- **Xilem.** It is still alpha, and needed a patch to show our frames.
- **Using egui anywhere in the editor.** Less structure at first, but the logic could then be tested only through the interface, and a change of toolkit would mean untangling it.
- **Our own layer over egui.** Toolkits differ too much in how they work for one layer to fit them, so we would be maintaining a second toolkit for a change that may never come.

## Consequences

- Changes to the Scene belong in the core library, not in either part of the editor, because agents must be able to make them too.
- Panels may use egui directly for layout, but take their controls from one shared library of ours. Most complex controls are ours to write.
- Keyboard focus is largely ours to manage, and it breaks silently. It is handled in one place, and its tests click with the mouse before using the keyboard.
- Panels cannot leave the main window in v1. No panel may assume it is in the main window, so that opening one in its own window can be added later.
- egui does not lay out right-to-left text, so v1 does not properly support authoring in Arabic or Hebrew.
- egui has no native macOS menu bar, so it has to come from another library. None has been tried yet.
- Screen reader support is only partly checked, and Japanese input has not been tried by a person. Both need a hands-on review before v1 is released.
