//! The [`DrawIndicatorOps`] delegation impl for `PixelBuffer<Rgba>` —
//! an owned packed buffer delegates to its packed view.

use crate::ops::DrawIndicatorOps;
use crate::ops::Gauge;
use crate::ops::ProgressBar;
use smearor_commons_buffer::AlphaPixels;
use smearor_commons_buffer::PixelBuffer;

impl<F: AlphaPixels> DrawIndicatorOps for PixelBuffer<F> {
    fn draw_progress_bar(&mut self, bar: ProgressBar) -> Result<(), Self::Error> {
        self.view_mut().draw_progress_bar(bar)
    }

    fn draw_gauge(&mut self, gauge: Gauge) -> Result<(), Self::Error> {
        self.view_mut().draw_gauge(gauge)
    }
}
