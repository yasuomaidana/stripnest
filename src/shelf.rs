//! Row-by-row placement.

use core::cmp::Reverse;

use crate::packing::{fits, usable_width, validate};
use crate::{Clearance, Item, PackError, Packing, Placement};

/// An item in its chosen orientation, with its place in the item list.
struct Oriented {
    index: usize,
    width: i64,
    height: i64,
    turned: bool,
}

/// Places the items in rows, tallest first, and returns placements in the order of the item list.
///
/// - An item is turned only when it does not fit the strip's width as given. This is decided first,
///   so an item is sorted by its height after the turn. Equal heights keep their list order.
/// - An item goes to the right of the previous one. When it does not fit there, it starts a new row
///   above the tallest item of the current row. Earlier rows are never revisited.
///
/// The time grows as `n log n` with the number of items.
///
/// # Errors
///
/// - [`PackError::InvalidInput`] when the strip width or an item's side is not positive, or a
///   clearance is negative, also when the list is empty.
/// - [`PackError::Infeasible`] for the first item of the list, as passed, that does not fit the width
///   in any orientation it may take.
/// - [`PackError::Overflow`] when the strip length does not fit in an `i64`, or the total item area
///   times 1,000,000 does not fit in an `i128`.
pub fn shelf_rectangles<K: Clone>(
    strip_width: i64,
    items: &[Item<K>],
    clearance: Clearance,
) -> Result<Packing<K>, PackError> {
    validate(strip_width, items, clearance)?;
    let usable = usable_width(strip_width, clearance);
    let mut order: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(index, item)| orient(index, item, usable))
        .collect();
    order.sort_by_key(|item| Reverse(item.height));

    let gap = i128::from(clearance.item);
    let left = i128::from(clearance.edge);
    let mut placements: Vec<_> = items.iter().map(at_origin).collect();
    let (mut x, mut y) = (left, i128::from(clearance.end));
    let mut top = y;
    for item in &order {
        let width = i128::from(item.width);
        if x > left && x + width > left + usable {
            x = left;
            y = top + gap;
        }
        if x == left {
            // The first item of a row is its tallest.
            top = y + i128::from(item.height);
        }
        let placement = &mut placements[item.index];
        placement.x = i64::try_from(x).map_err(|_| PackError::Overflow)?;
        placement.y = i64::try_from(y).map_err(|_| PackError::Overflow)?;
        placement.turned = item.turned;
        x += width + gap;
    }
    Packing::from_valid_placements(strip_width, items, clearance, placements, top)
}

fn orient<K>(index: usize, item: &Item<K>, usable: i128) -> Oriented {
    let turned = !fits(item.width, usable);
    let (width, height) = if turned {
        (item.height, item.width)
    } else {
        (item.width, item.height)
    };
    Oriented {
        index,
        width,
        height,
        turned,
    }
}

fn at_origin<K: Clone>(item: &Item<K>) -> Placement<K> {
    Placement {
        key: item.key.clone(),
        x: 0,
        y: 0,
        turned: false,
    }
}
