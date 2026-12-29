# A Scene is one JSON file

A Scene is saved as a single `.pyg` file holding JSON text. An author can choose a compressed form instead, a zip holding the same JSON with its images as separate files. We chose text because engineers keep Scenes in git, and agents and scripts can read them without Pygmalion. Size and speed did not decide it: a generated Scene the size of the 30-Node reference, with everything moving at each of 10 steps, took 77 KB and 4 ms to write safely.

## Considered Options

- **A binary format.** Smaller, but nothing outside Pygmalion could read it, compare two versions or repair one.
- **A package, a folder shown as one file.** The best fit for git, but only macOS shows it as one file. Email and sync services can damage it, and its parts cannot be replaced in one step.
- **Embedding fonts.** A Scene would look the same everywhere, but many font licences forbid it, and a font's own permission flag does not settle what its licence allows.
- **Opening a newer file read-only, or keeping what is not understood.** One edit has consequences elsewhere in a Scene, so an older version could break parts it does not know.
- **Repairing an invalid file on opening.** Pygmalion would be guessing what the author meant.
- **Kept copies and recovery copies in Pygmalion's own folder.** Tidier, but harder to find than files beside the Scene.
- **Comparing the file's content before saving, instead of a version ID.** It would also notice edits made by hand, but an ID is simpler.

## Consequences

- Text is always written in the same order and layout, so a small edit gives a small diff. A Rearrange still changes many lines.
- Images are embedded by default and can be linked. Each save rewrites the whole file, so large videos should be linked once they exist.
- Fonts are only named and must be installed. Pygmalion ships those of the default Look, so their licences must allow that. With a font missing, the Scene opens with a substitute and a warning, and nothing moves.
- The file has a format version, separate from the app's. An older file opens only if the person agrees to convert it, and is written only when they save. An agent has to allow it in its call. A newer file is refused, naming the version of Pygmalion that saved it, so any format change locks out people who have not updated.
- When an image, Effect, Look version or layout engine is missing, the Scene still opens and says so. What is missing is saved back unchanged.
- An invalid file is refused with every problem listed, and is never changed.
- Each saved version has a unique ID in the file, checked before every save. An edit made outside Pygmalion that leaves the ID as it was is not noticed, and can be overwritten without a warning.
- The last 2 kept copies sit beside the Scene as `.pyg1` and `.pyg2`, and the recovery copy as `.pyg-recovery`. A Scene never saved has its recovery copy in Pygmalion's own folder. The pattern `*.pyg?*` excludes them all from git. They can hold content the author has since deleted, so they should not be sent to anyone.
- The format is documented publicly, with a JSON Schema for each version. It can still change.
