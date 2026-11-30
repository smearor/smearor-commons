//! The [`Sankey`] spec and its parts — a multi-column flow diagram:
//! node bars on column edges connected by Bezier ribbons whose
//! height encodes the flow value.

mod column;
mod edge;
mod flow;
mod index;
mod node;
mod ribbon;
mod spec;

pub use column::SankeyColumn;
pub use edge::SankeyEdge;
pub use flow::SankeyFlow;
pub use index::SankeyNodeIndex;
pub use node::SankeyNode;
pub use ribbon::SankeyRibbon;
pub use spec::Sankey;
