//! The packing search.

use core::cmp::Reverse;
use core::mem;
use std::time::Instant;

use crate::packing::{fits, usable_width};
use crate::skyline::{Piece, Region, Spot, Stop};
use crate::{Clearance, Item, PackError, PackOptions, Packing, Placement, shelf_rectangles};

/// Places the items so that the strip is short, and never longer than [`shelf_rectangles`] makes
/// it. Returns placements in the order of the item list.
///
/// The search starts from the shelf result and works in numbered rounds. Each round builds one
/// layout, and the shortest layout so far is kept. Every two items keep the item clearance along x
/// or along y, also where they face each other corner to corner. No optimality is promised.
///
/// The same input, seed and round limit give the same result on every platform, for one version of
/// this library. With a time limit, the result is that of the last completed round: the reported
/// [`rounds_completed`](Packing::rounds_completed), given as a round limit with the same seed,
/// reproduces it. When no round completes, the result is the shelf result with 0 rounds.
///
/// The search ends before its limit when the total area, or the least height of an item, shows that
/// it cannot find a shorter strip. Otherwise it runs until the limit, so a very high round limit
/// needs a time limit beside it. The time of a round grows at most with the square of the number of
/// items.
///
/// ```
/// use stripnest::{Clearance, Item, PackOptions, pack_rectangles, shelf_rectangles};
///
/// let items = [(60, 30), (60, 20), (40, 10), (40, 9)].map(|(w, h)| Item::new((), w, h));
/// let clearance = Clearance::default();
/// let packing = pack_rectangles(100, &items, clearance, PackOptions::rounds(100))?;
/// assert_eq!(packing.strip_length, 50);
/// assert_eq!(shelf_rectangles(100, &items, clearance)?.strip_length, 59);
/// # Ok::<(), stripnest::PackError>(())
/// ```
///
/// # Errors
///
/// The errors of [`shelf_rectangles`] for the same input. In particular, the call returns
/// [`PackError::Overflow`] when the shelf placement does, even if a shorter packing would fit.
pub fn pack_rectangles<K: Clone>(
    strip_width: i64,
    items: &[Item<K>],
    clearance: Clearance,
    options: PackOptions,
) -> Result<Packing<K>, PackError> {
    // A limit that the clock cannot represent is no limit.
    let deadline = options
        .time_limit
        .and_then(|limit| Instant::now().checked_add(limit));
    let shelf = shelf_rectangles(strip_width, items, clearance)?;
    search(
        strip_width,
        items,
        clearance,
        options,
        shelf,
        deadline,
        None,
    )
}

// A polygon pass and a skyline pass commit as one replayable round.
pub(crate) enum Progress {
    Continue,
    Optimal,
    Expired,
}
type Pass<'a> = &'a mut dyn FnMut(&[Piece], Option<Instant>) -> Progress;

pub(crate) fn search<K: Clone>(
    strip_width: i64,
    items: &[Item<K>],
    clearance: Clearance,
    options: PackOptions,
    shelf: Packing<K>,
    deadline: Option<Instant>,
    pass: Option<Pass<'_>>,
) -> Result<Packing<K>, PackError> {
    if items.is_empty() {
        return Ok(shelf);
    }
    let gap = clearance.item.unsigned_abs();
    // Between the two end clearances, with the item clearance above the highest item.
    let shelf_top = shelf.strip_length.unsigned_abs() - 2 * clearance.end.unsigned_abs() + gap;
    let mut search = Search::new(strip_width, items, clearance, shelf_top, deadline);
    let rounds = search.run(options, pass);
    let mut packing = if search.best.is_empty() {
        shelf
    } else {
        let top = i128::from(search.best_top - gap) + i128::from(clearance.end);
        let placements = place(items, clearance, &search.best)?;
        Packing::from_valid_placements(strip_width, items, clearance, placements, top)?
    };
    packing.rounds_completed = rounds;
    Ok(packing)
}

/// Local search over the sequence in which [`Region::fill`] considers the pieces.
struct Search {
    region: Region,
    sequence: Vec<Piece>,
    /// No layout of this search can be shorter.
    least_top: u64,
    /// Length of the shortest layout so far; at first that of the shelf.
    best_top: u64,
    /// The shortest layout; empty while the shelf is the shortest.
    best: Vec<Spot>,
}

/// A change of the sequence. Making it twice undoes it.
#[derive(Clone, Copy)]
enum Change {
    Swap(usize, usize),
    Turn(usize),
}

impl Search {
    /// The input must have passed the shelf placement and hold at least one item.
    fn new<K>(
        strip_width: i64,
        items: &[Item<K>],
        clearance: Clearance,
        shelf_top: u64,
        deadline: Option<Instant>,
    ) -> Self {
        let gap = clearance.item.unsigned_abs();
        let usable = usable_width(strip_width, clearance);
        let mut sequence: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(index, item)| lay_flat(index, item, usable, gap))
            .collect();
        sequence.sort_by_key(|piece| Reverse(piece.area()));
        // The last gap of a row may lie past the edge clearance, so the region is wider by one gap.
        let width = strip_width.unsigned_abs() - 2 * clearance.edge.unsigned_abs() + gap;
        // The shelf holds these pieces side by side, so their area is at most that of its region.
        let area: u128 = sequence.iter().map(Piece::area).sum();
        let by_area = area.div_ceil(u128::from(width));
        let by_height = sequence.iter().map(least_height).max().unwrap_or(0);
        Self {
            region: Region {
                width,
                area,
                deadline,
            },
            sequence,
            least_top: u64::try_from(by_area).unwrap_or(shelf_top).max(by_height),
            best_top: shelf_top,
            best: Vec::new(),
        }
    }

    /// Runs rounds until a limit or the least length is reached, and returns how many completed.
    ///
    /// The first round uses the sequence as it is: largest area first. Every later one makes one
    /// random change and keeps it unless the layout becomes longer than the last one kept.
    fn run(&mut self, options: PackOptions, mut pass: Option<Pass<'_>>) -> u64 {
        let limit = options.round_limit.unwrap_or(u64::MAX);
        let mut random = Random(options.seed);
        let mut kept_top = u64::MAX;
        let mut spots = Vec::with_capacity(self.sequence.len());
        let mut rounds = 0;
        // Bounding boxes can tile the strip while their interiors still have gaps.
        while rounds < limit && (self.best_top > self.least_top || pass.is_some()) {
            let change = (rounds > 0).then(|| self.random_change(&mut random));
            self.apply(change);
            let layout = self.region.fill(&self.sequence, kept_top, &mut spots);
            let optimal = match (&mut pass, &layout) {
                (Some(run), Ok(_) | Err(Stop::TooLong)) => {
                    match run(&self.sequence, self.region.deadline) {
                        Progress::Expired => break,
                        Progress::Optimal => true,
                        Progress::Continue => false,
                    }
                }
                _ => false,
            };
            match layout {
                Ok(top) => {
                    kept_top = top;
                    if top < self.best_top {
                        self.best_top = top;
                        mem::swap(&mut self.best, &mut spots);
                    }
                }
                Err(Stop::TooLong) => self.apply(change),
                Err(Stop::OutOfTime) => break,
            }
            rounds += 1;
            if optimal {
                break;
            }
        }
        rounds
    }

    fn random_change(&self, random: &mut Random) -> Change {
        let first = random.below(self.sequence.len());
        if self.sequence[first].may_turn && random.below(4) == 0 {
            Change::Turn(first)
        } else {
            Change::Swap(first, random.below(self.sequence.len()))
        }
    }

    fn apply(&mut self, change: Option<Change>) {
        match change {
            Some(Change::Swap(a, b)) => self.sequence.swap(a, b),
            Some(Change::Turn(a)) => self.sequence[a] = self.sequence[a].turned(),
            None => {}
        }
    }
}

/// The item with its clearance, turned so that its longer side lies along x if that is allowed.
fn lay_flat<K>(index: usize, item: &Item<K>, usable: i128, gap: u64) -> Piece {
    let as_given = Piece {
        index,
        width: item.width.unsigned_abs() + gap,
        height: item.height.unsigned_abs() + gap,
        may_turn: item.may_turn && fits(item.width, usable) && fits(item.height, usable),
        turned: false,
    };
    let only_turned = !fits(item.width, usable);
    if only_turned || (as_given.may_turn && item.height > item.width) {
        as_given.turned()
    } else {
        as_given
    }
}

/// The least height of a piece in the orientations it may take.
fn least_height(piece: &Piece) -> u64 {
    if piece.may_turn {
        piece.height.min(piece.width)
    } else {
        piece.height
    }
}

/// Moves a layout to the strip, in the order of the item list.
fn place<K: Clone>(
    items: &[Item<K>],
    clearance: Clearance,
    spots: &[Spot],
) -> Result<Vec<Placement<K>>, PackError> {
    let mut spots = spots.to_vec();
    spots.sort_unstable_by_key(|spot| spot.index);
    let coordinate = |offset: u64, clearance: i64| {
        i64::try_from(i128::from(offset) + i128::from(clearance)).map_err(|_| PackError::Overflow)
    };
    items
        .iter()
        .zip(&spots)
        .map(|(item, spot)| {
            Ok(Placement {
                key: item.key.clone(),
                x: coordinate(spot.x, clearance.edge)?,
                y: coordinate(spot.y, clearance.end)?,
                turned: spot.turned,
            })
        })
        .collect()
}

/// The SplitMix64 generator: integer operations only, so it is the same on every platform.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// A number below `count`, close enough to uniform for a search.
    fn below(&mut self, count: usize) -> usize {
        // The product's upper half is below `count`, so it fits.
        ((u128::from(self.next()) * count as u128) >> 64) as usize
    }
}
