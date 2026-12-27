use crate::glib_forward::Contract;
use crate::glib_forward::GlibContract;
use glib::Variant;
use glib::WeakRef;
use glib::prelude::*;

/// A value source [`ForwardState`](crate::glib_forward::ForwardState)
/// reads contract properties from.
///
/// `variant_of` returns `None` once the source is gone - the forwarding
/// treats a dead source like a `WeakRef` whose object was dropped: no
/// reads, no emissions.
///
/// The blanket impl serves the GObject path: `WeakRef<W>` reads
/// through [`GlibContract::variant`]. Non-GObject backends implement
/// the trait on a local newtype wrapping their weak handle (orphan
/// rules keep `Weak<dyn Backend>` out of foreign crates).
pub trait ContractSource<P: Contract> {
    /// `property`'s current wire value; `None` when the source is gone.
    fn variant_of(&self, property: &P) -> Option<Variant>;
}

impl<W, P> ContractSource<P> for WeakRef<W>
where
    W: IsA<glib::Object>,
    P: GlibContract<W>,
{
    fn variant_of(&self, property: &P) -> Option<Variant> {
        self.upgrade().map(|object| property.variant(&object))
    }
}
