// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal dimensions for PTY allocation and resize.

use corvnox_types::CellSize;

/// Portable PTY window size in cells and optional pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PtySize {
    /// Grid rows.
    pub rows: u16,
    /// Grid columns.
    pub cols: u16,
    /// Pixel width, or `0` when unknown.
    pub pixel_width: u16,
    /// Pixel height, or `0` when unknown.
    pub pixel_height: u16,
}

impl PtySize {
    /// Creates a cell-based PTY size with zero pixel dimensions.
    #[must_use]
    pub const fn new(rows: u16, cols: u16) -> Self {
        Self {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        }
    }

    /// Adds pixel dimensions to this size.
    #[must_use]
    pub const fn with_pixels(mut self, pixel_width: u16, pixel_height: u16) -> Self {
        self.pixel_width = pixel_width;
        self.pixel_height = pixel_height;
        self
    }

    /// Converts kernel grid dimensions, saturating at `u16::MAX`.
    #[must_use]
    pub fn from_cells(size: CellSize) -> Self {
        Self::new(saturating_u16(size.rows), saturating_u16(size.cols))
    }
}

fn saturating_u16(value: usize) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}
