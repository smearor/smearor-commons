//! GTK wiring — the Adwaita window (`window`), its header bar
//! (`toolbar`), pointer controllers (`pointer`), the frame-limited
//! raster draw path (`raster`) and the shared handles (`state`).

mod pointer;
mod raster;
mod state;
mod toolbar;
mod window;

pub use window::build_ui;
