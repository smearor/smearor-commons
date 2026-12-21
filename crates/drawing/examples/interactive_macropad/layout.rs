//! Pad geometry — the key field partitioned by a `Grid`; gaps come
//! from each cell's half-gap inset.

use smearor_commons_geometry::Grid;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;

/// Key edge length — the Stream Deck's 72px LCD cell.
pub const KEY: Pixels<u32> = Pixels::new(72);
/// Gap between key bezels.
pub const GAP: Pixels<u32> = Pixels::new(10);
/// Sheet margin around the key field.
pub const MARGIN: Pixels<u32> = Pixels::new(14);
/// Key matrix shape.
pub const COLS: u32 = 5;
/// Key matrix shape.
pub const ROWS: u32 = 3;
/// Total key count.
pub const KEYS: usize = (COLS * ROWS) as usize;

/// Logical pad canvas — the scene renders at this size, the window
/// fit-scales it.
pub const CANVAS: Size<u32> = Size::new(MARGIN.0 * 2 + COLS * KEY.0 + (COLS - 1) * GAP.0, MARGIN.0 * 2 + ROWS * KEY.0 + (ROWS - 1) * GAP.0);

/// The pad partition — a `Grid` over the sheet's key field.
pub const PAD_GRID: Grid = Grid::new(COLS, ROWS);

/// The bezel rect of key `index` — keys are `KEY` logical pixels at
/// `KEY + GAP` pitch; `PAD_GRID.cell` maps the index to col/row.
pub fn key_rect(index: usize) -> Option<Rect<Pixels>> {
    PAD_GRID.cell(index as u32).map(|cell| {
        let pitch = (KEY + GAP).as_f64();
        Rect::new(
            Vec2::<Pixels>::new(MARGIN.as_f64() + f64::from(cell.col.0) * pitch, MARGIN.as_f64() + f64::from(cell.row.0) * pitch),
            Vec2::<Pixels>::new(KEY.as_f64(), KEY.as_f64()),
        )
    })
}

/// Key indices of the 2×2 span group, row-major over its key grid —
/// the head member (`span_index` 0) renders one combined buffer and
/// each member's LCD shows its `rect_within` slice, like the
/// launcher's `span_group` config.
pub const SPAN_KEYS: [usize; 4] = [3, 4, 8, 9];
/// The physical key grid the span group occupies.
pub const SPAN_SHAPE: Grid = Grid::new(2, 2);
