//! Rectangle types, input validation, and the totals of a packing.

use fair_split::round_half_even;

use crate::{InvalidInput, PackError};

/// Parts in a whole, for the density.
const MILLION: i128 = 1_000_000;

/// A rectangle to place.
///
/// The key belongs to the caller: it is copied to the result, need not be unique, and never
/// influences the placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Item<K> {
    /// The caller's name for the item.
    pub key: K,
    /// Size along the x axis before any turn; positive.
    pub width: i64,
    /// Size along the y axis before any turn; positive.
    pub height: i64,
    /// Whether the item may be turned by 90 degrees.
    pub may_turn: bool,
}

impl<K> Item<K> {
    /// An item that may not be turned. Its sides are checked by the packing call.
    pub const fn new(key: K, width: i64, height: i64) -> Self {
        Self {
            key,
            width,
            height,
            may_turn: false,
        }
    }

    /// The same item, with the choice whether it may be turned by 90 degrees.
    #[must_use]
    pub fn with_may_turn(mut self, may_turn: bool) -> Self {
        self.may_turn = may_turn;
        self
    }
}

/// The least distances to keep. None may be negative.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Clearance {
    /// Between any two items, as the Euclidean distance between their nearest points.
    pub item: i64,
    /// Between an item and the two long edges of the strip.
    pub edge: i64,
    /// Between an item and the start and the end of the strip.
    pub end: i64,
}

/// Where one item lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Placement<K> {
    /// Key of the item.
    pub key: K,
    /// Left side of the item, after any turn.
    pub x: i64,
    /// Lower side of the item, after any turn.
    pub y: i64,
    /// Whether the item was turned by 90 degrees, so that its width lies along the y axis.
    pub rotated: bool,
}

/// A complete packing.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Packing<K> {
    /// One placement per item, in the order of the item list.
    pub placements: Vec<Placement<K>>,
    /// The largest y that an item reaches plus the end clearance; 0 when there are no items.
    pub strip_length: i64,
    /// Total item area divided by strip width times strip length, in parts per million, rounded to
    /// the nearest integer with ties to even; 0 when there are no items.
    pub density_ppm: u32,
    /// Completed rounds of the search; 0 for a shelf placement.
    pub rounds_completed: u64,
}

impl<K> Packing<K> {
    /// Adds the totals to the placements of `items`, whose highest item ends at `top`.
    ///
    /// The placements must be valid: only then is the item area at most the area of the strip,
    /// which is below 2^126.
    pub(crate) fn from_valid_placements(
        strip_width: i64,
        items: &[Item<K>],
        clearance: Clearance,
        placements: Vec<Placement<K>>,
        top: i128,
    ) -> Result<Self, PackError<K>> {
        let strip_length = if items.is_empty() {
            0
        } else {
            i64::try_from(top + i128::from(clearance.end)).map_err(|_| PackError::Overflow)?
        };
        Ok(Self {
            density_ppm: density_ppm(strip_width, items, strip_length)?,
            placements,
            strip_length,
            rounds_completed: 0,
        })
    }
}

fn density_ppm<K>(
    strip_width: i64,
    items: &[Item<K>],
    strip_length: i64,
) -> Result<u32, PackError<K>> {
    if items.is_empty() {
        return Ok(0);
    }
    let area: i128 = items
        .iter()
        .map(|item| i128::from(item.width) * i128::from(item.height))
        .sum();
    let parts = area.checked_mul(MILLION).ok_or(PackError::Overflow)?;
    let strip_area = i128::from(strip_width) * i128::from(strip_length);
    round_half_even(parts, strip_area)
        .ok()
        .and_then(|ppm| u32::try_from(ppm).ok())
        .ok_or(PackError::Overflow)
}

/// Checks all arguments, in the order that [`PackError`] documents. After this, every item fits the
/// strip's width in at least one orientation that it may take.
pub(crate) fn validate<K: Clone>(
    strip_width: i64,
    items: &[Item<K>],
    clearance: Clearance,
) -> Result<(), PackError<K>> {
    if let Some(reason) = invalid_strip(strip_width, clearance)
        .or_else(|| items.iter().enumerate().find_map(invalid_item))
    {
        return Err(PackError::InvalidInput(reason));
    }
    let usable = usable_width(strip_width, clearance);
    let infeasible =
        |item: &Item<K>| !fits(item.width, usable) && !(item.may_turn && fits(item.height, usable));
    match items.iter().position(infeasible) {
        Some(index) => Err(PackError::Infeasible {
            index,
            key: items[index].key.clone(),
        }),
        None => Ok(()),
    }
}

/// Width between the two edge clearances. Negative when they overlap.
pub(crate) fn usable_width(strip_width: i64, clearance: Clearance) -> i128 {
    i128::from(strip_width) - 2 * i128::from(clearance.edge)
}

/// Whether a side fits the usable width.
pub(crate) fn fits(side: i64, usable: i128) -> bool {
    i128::from(side) <= usable
}

fn invalid_strip(strip_width: i64, clearance: Clearance) -> Option<InvalidInput> {
    [
        (strip_width <= 0, InvalidInput::StripWidth),
        (clearance.item < 0, InvalidInput::ItemClearance),
        (clearance.edge < 0, InvalidInput::EdgeClearance),
        (clearance.end < 0, InvalidInput::EndClearance),
    ]
    .into_iter()
    .find_map(|(broken, reason)| broken.then_some(reason))
}

fn invalid_item<K>((index, item): (usize, &Item<K>)) -> Option<InvalidInput> {
    if item.width <= 0 {
        Some(InvalidInput::ItemWidth { index })
    } else if item.height <= 0 {
        Some(InvalidInput::ItemHeight { index })
    } else {
        None
    }
}
