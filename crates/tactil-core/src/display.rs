//! An emulated braille display: a fixed row of six-dot cells that shows a window of the text,
//! plus a plain-text drawing of the raised dots. No hardware, no BRLTTY: it is the reference
//! the real display back-ends can be compared with, and a way to try braille output on a screen.

use crate::Cell;

/// Raised dot in the drawing.
pub const RAISED: char = '●';
/// Lowered dot in the drawing.
pub const LOWERED: char = '○';

/// Largest number of cells an [`EmulatedDisplay`] accepts (real displays have 14 to 80).
pub const MAX_CELLS: usize = 80;

/// Turn Unicode braille text into cells.
///
/// The six-dot patterns U+2800..=U+283F map to themselves; a space, a newline or the blank
/// pattern U+2800 gives a blank cell. Anything else (letters, eight-dot patterns U+2840..)
/// is refused with the offending character, because showing it as a blank cell would hide the error.
///
/// ```
/// use tactil_core::display::cells_from_unicode;
/// let cells = cells_from_unicode("⠁⠃ ⠉").unwrap();
/// assert_eq!(cells.len(), 4);
/// assert!(cells_from_unicode("A").is_err());
/// ```
pub fn cells_from_unicode(s: &str) -> Result<Vec<Cell>, char> {
    s.chars()
        .map(|c| match c {
            ' ' | '\n' | '\r' | '\t' => Ok(Cell::BLANK),
            _ => Cell::from_unicode(c).ok_or(c),
        })
        .collect()
}

/// A row of `cells` six-dot cells.
///
/// ```
/// use tactil_core::display::{cells_from_unicode, EmulatedDisplay};
/// let display = EmulatedDisplay::new(4).unwrap();
/// let text = cells_from_unicode("⠁⠃⠉⠙⠑").unwrap(); // five cells: A B C D E
/// let windows = display.windows(&text);
/// assert_eq!(windows.len(), 2); // the second window is padded with blank cells
/// assert_eq!(display.render_dots(&windows[0]), "● ○  ● ○  ● ●  ● ●\n○ ○  ● ○  ○ ○  ○ ●\n○ ○  ○ ○  ○ ○  ○ ○");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmulatedDisplay {
    cells: usize,
}

impl EmulatedDisplay {
    /// A display with `cells` cells; `None` for 0 or more than [`MAX_CELLS`].
    pub fn new(cells: usize) -> Option<EmulatedDisplay> {
        (1..=MAX_CELLS)
            .contains(&cells)
            .then_some(EmulatedDisplay { cells })
    }

    /// The number of cells in a row.
    pub fn cells(&self) -> usize {
        self.cells
    }

    /// Split text into the successive windows the reader sees when panning right
    /// (one window per press of the "next" key). Every window has exactly `cells()` cells; the
    /// last one is padded with blank cells. Empty text gives one blank window.
    pub fn windows(&self, text: &[Cell]) -> Vec<Vec<Cell>> {
        if text.is_empty() {
            return vec![vec![Cell::BLANK; self.cells]];
        }
        text.chunks(self.cells)
            .map(|w| {
                let mut v = w.to_vec();
                v.resize(self.cells, Cell::BLANK);
                v
            })
            .collect()
    }

    /// Draw one window as three lines of dots, one pair of columns per cell
    /// (dots 1 and 4 on the first line, 2 and 5 on the second, 3 and 6 on the third),
    /// with two spaces between cells.
    pub fn render_dots(&self, window: &[Cell]) -> String {
        let row = |left: u8, right: u8| -> String {
            window
                .iter()
                .map(|c| {
                    let dot = |n: u8| {
                        if c.bits() & (1 << (n - 1)) != 0 {
                            RAISED
                        } else {
                            LOWERED
                        }
                    };
                    format!("{} {}", dot(left), dot(right))
                })
                .collect::<Vec<_>>()
                .join("  ")
        };
        [row(1, 4), row(2, 5), row(3, 6)].join("\n")
    }

    /// The window as Unicode braille characters.
    pub fn render_unicode(&self, window: &[Cell]) -> String {
        window.iter().map(|c| c.to_unicode()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(s: &str) -> Vec<Cell> {
        cells_from_unicode(s).unwrap()
    }

    #[test]
    fn size_limits() {
        assert!(EmulatedDisplay::new(0).is_none());
        assert!(EmulatedDisplay::new(1).is_some());
        assert!(EmulatedDisplay::new(MAX_CELLS).is_some());
        assert!(EmulatedDisplay::new(MAX_CELLS + 1).is_none());
    }

    #[test]
    fn input_rules() {
        assert_eq!(cells("⠁ \n⠃").len(), 4);
        assert_eq!(cells_from_unicode("⠁x"), Err('x'));
        assert_eq!(
            cells_from_unicode("\u{2840}"),
            Err('\u{2840}'),
            "eight-dot cell is refused"
        );
        assert_eq!(cells("\u{2800}")[0], Cell::BLANK);
    }

    #[test]
    fn windows_are_full_and_padded() {
        let d = EmulatedDisplay::new(3).unwrap();
        let w = d.windows(&cells("⠁⠃⠉⠙⠑⠋⠛"));
        assert_eq!(w.len(), 3);
        assert!(w.iter().all(|x| x.len() == 3));
        assert_eq!(d.render_unicode(&w[2]), "⠛\u{2800}\u{2800}");
        assert_eq!(d.windows(&[]).len(), 1);
        assert_eq!(
            d.windows(&cells("⠁⠃⠉")).len(),
            1,
            "exactly one window when the text fits"
        );
    }

    #[test]
    fn every_dot_is_drawn_where_it_belongs() {
        let d = EmulatedDisplay::new(1).unwrap();
        for bits in 0..64u8 {
            let cell = Cell::from_bits(bits).unwrap();
            let drawing = d.render_dots(&[cell]);
            let lines: Vec<Vec<char>> = drawing
                .lines()
                .map(|l| {
                    l.chars()
                        .filter(|c| *c == RAISED || *c == LOWERED)
                        .collect()
                })
                .collect();
            assert_eq!(lines.len(), 3);
            // positions: [line][column] = dot number (1 4 / 2 5 / 3 6)
            let layout = [[1u8, 4], [2, 5], [3, 6]];
            for (r, row) in layout.iter().enumerate() {
                for (c, dot) in row.iter().enumerate() {
                    let raised = cell.bits() & (1 << (dot - 1)) != 0;
                    assert_eq!(lines[r][c] == RAISED, raised, "cell {bits}, dot {dot}");
                }
            }
        }
    }

    #[test]
    fn known_drawing() {
        let d = EmulatedDisplay::new(2).unwrap();
        // A (dot 1) and K (dots 1 and 3)
        let w = d.windows(&cells("⠁⠅"));
        assert_eq!(d.render_dots(&w[0]), "● ○  ● ○\n○ ○  ○ ○\n○ ○  ● ○");
    }
}
