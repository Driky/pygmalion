# One GPU renderer draws the editor and every export

The editor, exported video and the frames agents get back are all drawn by the same compositor. It takes a wgpu device and returns a texture, and uses `vello_gpu` for vectors. We chose this because v1 Effects are GPU shaders: a second renderer for export would need its own version of each one, and the editor could look right while the video is wrong.

Images and Effects, and later video and 3D objects, become textures that `vello_gpu` places in the picture. Stacking, rotation, clipping and group fades then work the same for everything.

## Considered Options

- **A CPU renderer for export, such as `vello_cpu`.** It needs no graphics driver, but cannot run the shaders.
- **Skia for vectors.** Far more proven, but its direct support for wgpu is experimental and aborts the app when the GPU is lost. The other route needs unsafe code for each graphics API. We did not compare picture quality.
- **An interface for swapping vector renderers.** With one implementation, we would be guessing what another one needs.
- **Assembling the picture in our own code, with `vello_gpu` as one source among others.** Less dependent on it, but every image between two shapes splits the vectors into another pass, and fades and clipping become ours to write.
- **Shipping a software graphics driver.** Export would work on any Linux machine, but we would have to keep the driver updated and secure.
- **Drawing in a separate process.** It would survive a driver crash, but sharing the picture needs different code on each system.

## Consequences

- No `vello_gpu` type leaves the compositor's crate. Replacing it means rewriting the drawing code there, and nothing else.
- Without a GPU, Pygmalion uses the machine's software driver if it has one, and says so. Quality and features are not guaranteed there, and Effects are not limited to what it can run. With no driver at all, Scenes can still be edited but not drawn.
- The same machine, driver and size give exactly the same pixels in the editor and in export. Different GPUs give no visible difference, checked against reference pictures with a small tolerance.
- Effects use Scene units and the Timeline's time, never pixels or a clock. Otherwise export would not match the editor.
- Export runs its own instance of the renderer, so that most failures there leave the canvas alone.
- `vello_gpu` is young and can panic. We catch that and rebuild the renderer, so release builds must not abort on panic. Some crashes cannot be caught, so the editor also needs a recovery copy of the Scene.
- A 3D object will be a flat picture in the Scene, so two of them cannot pass through each other.
