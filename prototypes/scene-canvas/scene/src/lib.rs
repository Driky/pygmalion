//! PROTOTYPE, throwaway. Everything the two editors share: the reference Scene, its animation,
//! and a wgpu compositor that turns one moment of it into a texture. No UI toolkit in here.
pub mod compositor;
pub mod fx;
pub mod model;
pub mod script;
pub mod stats;
pub mod text;
pub mod theme;
pub mod view;

pub use compositor::{Compositor, Cost};
pub use model::{Action, Kind, Model, Style, Track, World};
pub use vello_gpu::kurbo;
