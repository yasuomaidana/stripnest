//! Builds one layout from a sequence of rectangles.
//!
//! The rectangles here include the item clearance on their right and upper sides, and the region
//! starts at (0, 0), so they only have to be disjoint. Sides and coordinates are `u64`: a side is
//! the sum of two non-negative `i64`, and no coordinate passes the region's width or the length
//! bound, so no sum wraps.

use std::time::Instant;

/// A rectangle in its preferred orientation.
#[derive(Clone, Copy)]
pub(crate) struct Piece {
    /// Position in the caller's item list.
    pub(crate) index: usize,
    pub(crate) width: u64,
    pub(crate) height: u64,
    /// Whether it may also be placed in the other orientation.
    pub(crate) may_turn: bool,
    /// Whether this orientation is a turn of the item as given.
    pub(crate) rotated: bool,
}

impl Piece {
    /// The same rectangle in the other orientation.
    pub(crate) fn turned(self) -> Self {
        Self {
            width: self.height,
            height: self.width,
            rotated: !self.rotated,
            ..self
        }
    }

    pub(crate) fn area(&self) -> u128 {
        u128::from(self.width) * u128::from(self.height)
    }
}

/// Where a rectangle lies: its lower-left corner.
#[derive(Clone, Copy)]
pub(crate) struct Spot {
    /// Position in the caller's item list.
    pub(crate) index: usize,
    pub(crate) x: u64,
    pub(crate) y: u64,
    pub(crate) rotated: bool,
}

/// Why a layout was not completed.
pub(crate) enum Stop {
    TooLong,
    OutOfTime,
}

/// What all layouts of one search have in common.
pub(crate) struct Region {
    pub(crate) width: u64,
    /// Total area of the pieces.
    pub(crate) area: u128,
    pub(crate) deadline: Option<Instant>,
}

/// A part of the skyline at one height.
#[derive(Clone, Copy)]
struct Segment {
    x: u64,
    y: u64,
    width: u64,
}

/// The upper outline of the placed rectangles, from left to right. Neighbours differ in height.
struct Skyline(Vec<Segment>);

/// The lowest segment, the leftmost among equals. `left` and `right` say how far its neighbours
/// rise above it; the sides of the region count as very high neighbours.
struct Gap {
    position: usize,
    segment: Segment,
    left: u64,
    right: u64,
}

/// How well a rectangle suits a gap, worst first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    /// It leaves a narrower gap and a new step.
    Loose,
    /// Its top is level with a neighbour of the gap.
    Level,
    /// It fills the width.
    Filled,
    /// It fills the width and its top is level with a neighbour.
    Exact,
}

impl Region {
    /// Fills the lowest gap again and again: with the piece that suits it best, the first in the
    /// sequence among equals, or, when none fits, with nothing up to the lower neighbour.
    ///
    /// Leaves the layout in `spots` and returns the largest y reached, which is at most `bound`.
    /// Every piece must fit the region's width in its preferred orientation.
    pub(crate) fn fill(
        &self,
        sequence: &[Piece],
        bound: u64,
        spots: &mut Vec<Spot>,
    ) -> Result<u64, Stop> {
        let room = u128::from(self.width) * u128::from(bound);
        // The area that may stay empty below the bound.
        let mut spare = room.checked_sub(self.area).ok_or(Stop::TooLong)?;
        let mut skyline = Skyline::flat(self.width);
        let mut remaining: Vec<usize> = (0..sequence.len()).collect();
        let mut top = 0;
        spots.clear();
        while !remaining.is_empty() {
            if self.deadline.is_some_and(|end| Instant::now() >= end) {
                return Err(Stop::OutOfTime);
            }
            let gap = skyline.lowest();
            let Some((position, piece)) = gap.choose(sequence, &remaining) else {
                let lost = skyline.close(&gap);
                spare = spare.checked_sub(lost).ok_or(Stop::TooLong)?;
                continue;
            };
            let y = gap.segment.y;
            if piece.height > bound - y {
                return Err(Stop::TooLong);
            }
            remaining.remove(position);
            top = top.max(y + piece.height);
            spots.push(Spot {
                index: piece.index,
                x: skyline.place(&gap, &piece),
                y,
                rotated: piece.rotated,
            });
        }
        Ok(top)
    }
}

impl Gap {
    /// The piece to place here, in its best orientation, with its position in `remaining`.
    fn choose(&self, sequence: &[Piece], remaining: &[usize]) -> Option<(usize, Piece)> {
        let mut best = None;
        let mut best_fit = None;
        for (position, &next) in remaining.iter().enumerate() {
            let piece = self.orient(sequence[next]);
            let fit = self.fit(&piece);
            if fit > best_fit {
                best_fit = fit;
                best = Some((position, piece));
            }
            if fit == Some(Fit::Exact) {
                break;
            }
        }
        best
    }

    /// Turns a piece that may turn and suits the gap better then.
    fn orient(&self, piece: Piece) -> Piece {
        let turned = piece.turned();
        if piece.may_turn && self.fit(&turned) > self.fit(&piece) {
            turned
        } else {
            piece
        }
    }

    /// `None` when the piece is too wide.
    fn fit(&self, piece: &Piece) -> Option<Fit> {
        if piece.width > self.segment.width {
            return None;
        }
        let filled = piece.width == self.segment.width;
        let level = piece.height == self.left || piece.height == self.right;
        Some(match (filled, level) {
            (true, true) => Fit::Exact,
            (true, false) => Fit::Filled,
            (false, true) => Fit::Level,
            (false, false) => Fit::Loose,
        })
    }

    /// Whether a piece of this height goes to the left end of the gap: beside a neighbour that it
    /// is level with, else beside the higher one, and to the left among equals.
    fn goes_left(&self, height: u64) -> bool {
        height == self.left || (height != self.right && self.left >= self.right)
    }
}

impl Skyline {
    fn flat(width: u64) -> Self {
        Self(vec![Segment { x: 0, y: 0, width }])
    }

    fn lowest(&self) -> Gap {
        let mut position = 0;
        for (next, segment) in self.0.iter().enumerate() {
            if segment.y < self.0[position].y {
                position = next;
            }
        }
        let segment = self.0[position];
        let rise = |neighbour: Option<&Segment>| neighbour.map_or(u64::MAX, |n| n.y) - segment.y;
        Gap {
            position,
            segment,
            left: rise(self.0[..position].last()),
            right: rise(self.0.get(position + 1)),
        }
    }

    /// Raises the gap to its lower neighbour and returns the area lost. There is a neighbour,
    /// because a gap as wide as the region takes any piece.
    fn close(&mut self, gap: &Gap) -> u128 {
        let height = gap.left.min(gap.right);
        self.0[gap.position].y += height;
        self.join(gap.position);
        u128::from(height) * u128::from(gap.segment.width)
    }

    /// Puts a piece at one end of the gap and returns its left side.
    fn place(&mut self, gap: &Gap, piece: &Piece) -> u64 {
        let rest = gap.segment.width - piece.width;
        let left = gap.goes_left(piece.height);
        let covered = Segment {
            x: if left {
                gap.segment.x
            } else {
                gap.segment.x + rest
            },
            y: gap.segment.y + piece.height,
            width: piece.width,
        };
        let open = Segment {
            x: if left {
                gap.segment.x + piece.width
            } else {
                gap.segment.x
            },
            y: gap.segment.y,
            width: rest,
        };
        let position = if left { gap.position } else { gap.position + 1 };
        self.0[gap.position] = open;
        self.0.insert(position, covered);
        if rest == 0 {
            self.0.retain(|segment| segment.width > 0);
            self.join(gap.position);
        } else {
            self.join(position);
        }
        covered.x
    }

    /// Joins a segment with the neighbours at its height.
    fn join(&mut self, position: usize) {
        self.join_next(position);
        if position > 0 {
            self.join_next(position - 1);
        }
    }

    fn join_next(&mut self, position: usize) {
        if let [segment, next, ..] = &mut self.0[position..]
            && segment.y == next.y
        {
            segment.width += next.width;
            self.0.remove(position + 1);
        }
    }
}
