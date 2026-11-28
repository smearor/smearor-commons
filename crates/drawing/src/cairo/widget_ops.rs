//! The [`DrawControlOps`] implementation for [`CairoTarget`].
//!
//! Empty impl — the trait's default compositions over the primitive
//! ops do all the work; cairo may later override individual methods
//! for a vector-fidelity pass.

use crate::cairo::CairoTarget;
use crate::ops::DrawControlOps;

impl DrawControlOps for CairoTarget {}
