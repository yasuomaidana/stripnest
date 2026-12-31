//! A checker of packings for the integration tests.
//!
//! It is written from the specification alone and sees only the public interface, so it shares no
//! code with the placement. It uses 128-bit arithmetic: its inputs must keep the total item area
//! times 1,000,000 and the squared distances within that range.

use stripnest::{Clearance, Item, Packing, Placement};

/// What is wrong with a packing. Numbers are positions in the item list.
#[derive(Debug, PartialEq, Eq)]
pub enum Fault {
    Count,
    Key(usize),
    ForbiddenTurn(usize),
    Edge(usize),
    End(usize),
    Overlap(usize, usize),
    TooClose(usize, usize),
    StripLength,
    Density,
}

struct Rect {
    left: i128,
    right: i128,
    bottom: i128,
    top: i128,
}

/// Checks a packing against `PACK-1` item 1 and the definitions of strip length and density.
pub fn check_packing<K: PartialEq>(
    strip_width: i64,
    items: &[Item<K>],
    clearance: Clearance,
    packing: &Packing<K>,
) -> Result<(), Fault> {
    if packing.placements.len() != items.len() {
        return Err(Fault::Count);
    }
    let rects = items
        .iter()
        .zip(&packing.placements)
        .enumerate()
        .map(|(index, (item, placement))| rect(index, item, placement))
        .collect::<Result<Vec<_>, _>>()?;
    for (index, rect) in rects.iter().enumerate() {
        check_strip(index, rect, strip_width, clearance, packing.strip_length)?;
    }
    for (second, b) in rects.iter().enumerate() {
        for (first, a) in rects[..second].iter().enumerate() {
            check_pair((first, a), (second, b), clearance.item)?;
        }
    }
    check_totals(strip_width, &rects, clearance, packing)
}

fn rect<K: PartialEq>(
    index: usize,
    item: &Item<K>,
    placement: &Placement<K>,
) -> Result<Rect, Fault> {
    if item.key != placement.key {
        return Err(Fault::Key(index));
    }
    if placement.rotated && !item.may_turn {
        return Err(Fault::ForbiddenTurn(index));
    }
    let (along_x, along_y) = if placement.rotated {
        (item.height, item.width)
    } else {
        (item.width, item.height)
    };
    let (left, bottom) = (i128::from(placement.x), i128::from(placement.y));
    Ok(Rect {
        left,
        right: left + i128::from(along_x),
        bottom,
        top: bottom + i128::from(along_y),
    })
}

fn check_strip(
    index: usize,
    rect: &Rect,
    strip_width: i64,
    clearance: Clearance,
    strip_length: i64,
) -> Result<(), Fault> {
    let (edge, end) = (i128::from(clearance.edge), i128::from(clearance.end));
    if rect.left < edge || i128::from(strip_width) - rect.right < edge {
        return Err(Fault::Edge(index));
    }
    if rect.bottom < end || i128::from(strip_length) - rect.top < end {
        return Err(Fault::End(index));
    }
    Ok(())
}

fn check_pair(
    (first, a): (usize, &Rect),
    (second, b): (usize, &Rect),
    least: i64,
) -> Result<(), Fault> {
    // Signed gaps along each axis: negative when the two spans share more than a point.
    let gap_x = (b.left - a.right).max(a.left - b.right);
    let gap_y = (b.bottom - a.top).max(a.bottom - b.top);
    // With a clearance of 0 the distance alone would accept two items on top of each other.
    if gap_x < 0 && gap_y < 0 {
        return Err(Fault::Overlap(first, second));
    }
    let (dx, dy) = (gap_x.max(0), gap_y.max(0));
    if dx * dx + dy * dy < i128::from(least).pow(2) {
        return Err(Fault::TooClose(first, second));
    }
    Ok(())
}

fn check_totals<K>(
    strip_width: i64,
    rects: &[Rect],
    clearance: Clearance,
    packing: &Packing<K>,
) -> Result<(), Fault> {
    let Some(top) = rects.iter().map(|rect| rect.top).max() else {
        return match (packing.strip_length, packing.density_ppm) {
            (0, 0) => Ok(()),
            (0, _) => Err(Fault::Density),
            _ => Err(Fault::StripLength),
        };
    };
    if i128::from(packing.strip_length) != top + i128::from(clearance.end) {
        return Err(Fault::StripLength);
    }
    let area: i128 = rects
        .iter()
        .map(|rect| (rect.right - rect.left) * (rect.top - rect.bottom))
        .sum();
    let strip_area = i128::from(strip_width) * i128::from(packing.strip_length);
    // Nearest integer without a division: the reported value is at most half a unit away.
    let error = (area * 1_000_000 - i128::from(packing.density_ppm) * strip_area).abs();
    if 2 * error > strip_area {
        return Err(Fault::Density);
    }
    Ok(())
}
