//! Strip packing with simple, hole-free footprints.

mod geometry;

use crate::search::Progress;
use crate::skyline::Piece;
use crate::{
    Clearance, InvalidInput, Item, PackError, PackOptions, Packing, Placement, shelf_rectangles,
};
use fair_split::round_half_even;
use geometry::Shape;
use std::time::Instant;

/// An (x, y) pair in the caller's units with y increasing up the strip.
pub type Point = (i64, i64);

/// A simple polygon in artwork coordinates. Omit the repeated closing point.
/// Its interior must cover everything needing protection, including any bleed
/// or knife margin. Either winding is accepted.
#[derive(Clone, Copy, Debug)]
pub struct PolygonItem<'a, K> {
    /// Caller identifier. Duplicate keys are allowed.
    pub key: K,
    /// One closed ring without holes.
    pub contour: &'a [Point],
    /// Whether a 90 degree counterclockwise turn is allowed.
    pub may_turn: bool,
}

impl<'a, K> PolygonItem<'a, K> {
    /// A footprint fixed in its original orientation.
    pub const fn new(key: K, contour: &'a [Point]) -> Self {
        Self {
            key,
            contour,
            may_turn: false,
        }
    }

    /// Allow or forbid a quarter turn.
    #[must_use]
    pub fn with_may_turn(mut self, allow: bool) -> Self {
        self.may_turn = allow;
        self
    }

    /// Apply the packing transform to artwork anchors or a knife path in the
    /// same coordinates as the footprint. Use the placement at this item's index.
    /// Points outside the footprint are transformed but have no clearance guarantee.
    pub fn place_path(
        &self,
        index: usize,
        placement: &Placement<K>,
        path: &[Point],
    ) -> Result<Vec<Point>, PackError> {
        let rotate = |&(x, y): &Point| {
            let (x, y) = (i128::from(x), i128::from(y));
            if placement.turned { (-y, x) } else { (x, y) }
        };
        let origin = self
            .contour
            .iter()
            .map(rotate)
            .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1)))
            .ok_or(PackError::InvalidInput(InvalidInput::Contour { index }))?;
        path.iter()
            .map(rotate)
            .map(|(x, y)| {
                let (u, v) = (x - origin.0, y - origin.1);
                let add = |a: i128, b: i64| {
                    i64::try_from(a + i128::from(b)).map_err(|_| PackError::Overflow)
                };
                Ok((add(u, placement.x)?, add(v, placement.y)?))
            })
            .collect()
    }
}

/// Nest simple polygons on a fixed-width strip. The result is at least as short
/// as packing their bounding boxes with the same seed and completed round budget.
/// Placement coordinates refer to the lower left of the transformed bounding box.
/// Density counts footprint area, including any margin in the supplied contour.
///
/// Each search round also tries a bottom-left layout at vertex contacts.
/// Clearance uses a square around each point, conservative at diagonals.
/// Zero rounds returns the bounding-box shelf. Validation and the shelf are
/// mandatory even with a time limit. No optimality is promised.
///
/// # Errors
///
/// Rejects invalid strips, invalid rings (including repeated closing vertices),
/// unrepresentable spans, infeasible widths and bounding-box packing overflow.
pub fn pack_polygons<K: Clone>(
    width: i64,
    items: &[PolygonItem<'_, K>],
    clearance: Clearance,
    options: PackOptions,
) -> Result<Packing<K>, PackError> {
    let deadline = options
        .time_limit
        .and_then(|limit| Instant::now().checked_add(limit));
    crate::packing::validate::<()>(width, &[], clearance)?;
    let mut shapes = Vec::new();
    let mut boxes = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let shape = Shape::new(item.contour, index)?;
        boxes.push(Item::new(index, shape.width, shape.height).with_may_turn(item.may_turn));
        let turned = shape.turned();
        shapes.push([shape, turned]);
    }
    let layout = nest(width, &boxes, &shapes, clearance, options, deadline)?;
    Ok(Packing {
        placements: layout
            .placements
            .into_iter()
            .map(|p| Placement {
                key: items[p.key].key.clone(),
                x: p.x,
                y: p.y,
                turned: p.turned,
            })
            .collect(),
        strip_length: layout.strip_length,
        density_ppm: layout.density_ppm,
        rounds_completed: layout.rounds_completed,
    })
}

// Search on indices so improving a layout never clones caller-owned artwork keys.
fn nest(
    width: i64,
    boxes: &[Item<usize>],
    shapes: &[[Shape; 2]],
    clearance: Clearance,
    options: PackOptions,
    deadline: Option<Instant>,
) -> Result<Packing<usize>, PackError> {
    let shelf = shelf_rectangles(width, boxes, clearance)?;
    if boxes.is_empty() {
        return Ok(shelf);
    }
    // The shelf has already checked sum(box areas) * 1_000_000.
    let parts = shapes.iter().map(|s| s[0].twice_area()).sum::<i128>() * 500_000;
    let usable = width - 2 * clearance.edge;
    let by_height = boxes
        .iter()
        .map(|b| {
            if b.width > usable {
                b.width
            } else if b.may_turn && b.height <= usable {
                b.width.min(b.height)
            } else {
                b.height
            }
        })
        .max()
        .unwrap();
    let scale = i128::from(usable) * 1_000_000;
    let by_area = parts / scale + i128::from(parts % scale != 0);
    let least_top = clearance.end + i64::try_from(by_area).unwrap().max(by_height);
    let mut best_top = shelf.strip_length - clearance.end;
    let mut best = Vec::new();
    let mut options = options;
    if best_top == least_top {
        options.round_limit = Some(0);
    }
    let mut pass = |sequence: &[Piece], deadline: Option<Instant>| {
        let mut placed = Vec::new();
        let mut top = clearance.end;
        for piece in sequence {
            let shape = &shapes[piece.index][usize::from(piece.turned)];
            let Some(at) = lowest(shape, &placed, width, clearance, best_top, deadline) else {
                return if expired(deadline) {
                    Progress::Expired
                } else {
                    Progress::Continue
                };
            };
            top = top.max(at.1 + shape.height);
            placed.push(Located {
                shape,
                at,
                index: piece.index,
                turned: piece.turned,
            });
        }

        best_top = top;
        placed.sort_unstable_by_key(|p| p.index);
        best = placed
            .iter()
            .map(|p| Placement {
                key: p.index,
                x: p.at.0,
                y: p.at.1,
                turned: p.turned,
            })
            .collect();
        if top == least_top {
            Progress::Optimal
        } else {
            Progress::Continue
        }
    };
    let mut result = crate::search::search(
        width,
        boxes,
        clearance,
        options,
        shelf,
        deadline,
        Some(&mut pass),
    )?;
    if best_top + clearance.end < result.strip_length {
        result.strip_length = best_top + clearance.end;
        result.placements = best;
    }
    result.density_ppm =
        round_half_even(parts, i128::from(width) * i128::from(result.strip_length))
            .ok()
            .and_then(|v| u32::try_from(v).ok())
            .ok_or(PackError::Overflow)?;
    Ok(result)
}

struct Located<'a> {
    shape: &'a Shape,
    at: Point,
    index: usize,
    turned: bool,
}

fn expired(deadline: Option<Instant>) -> bool {
    deadline.is_some_and(|d| Instant::now() >= d)
}

fn lowest(
    shape: &Shape,
    placed: &[Located<'_>],
    width: i64,
    c: Clearance,
    top: i64,
    deadline: Option<Instant>,
) -> Option<Point> {
    let right = width - c.edge - shape.width;
    let high = top - shape.height;
    if high <= c.end {
        return None;
    }
    let mut xs = vec![c.edge, right];
    let mut ys = vec![c.end];
    for p in placed {
        for &(x, y) in &p.shape.vertices {
            if expired(deadline) {
                return None;
            }
            for &(u, v) in &shape.vertices {
                for offset in [-c.item, 0, c.item] {
                    if let Some(a) = (p.at.0 + x - u)
                        .checked_add(offset)
                        .filter(|a| (c.edge..=right).contains(a))
                    {
                        xs.push(a)
                    }
                    if let Some(b) = (p.at.1 + y - v)
                        .checked_add(offset)
                        .filter(|b| (c.end..high).contains(b))
                    {
                        ys.push(b)
                    }
                }
            }
        }
    }
    xs.sort_unstable();
    xs.dedup();
    ys.sort_unstable();
    ys.dedup();
    for y in ys {
        for &x in &xs {
            if expired(deadline) {
                return None;
            }
            if placed
                .iter()
                .all(|p| !shape.conflicts((x, y), p.shape, p.at, c.item))
            {
                return Some((x, y));
            }
        }
    }
    None
}

/// Make a rectangular knife path around artwork spanning (0, 0) to (width, height).
/// Pass this ring to [PolygonItem::new] to reserve the margin before packing.
/// The inter-item gap then applies between knife paths. Returns [None] for
/// nonpositive dimensions, a negative margin or a span exceeding i64.
pub fn rectangular_mask(width: i64, height: i64, margin: i64) -> Option<[Point; 4]> {
    if width <= 0 || height <= 0 || margin < 0 {
        return None;
    }
    width.max(height).checked_add(margin)?.checked_add(margin)?;
    let (right, top) = (width + margin, height + margin);
    Some([
        (-margin, -margin),
        (right, -margin),
        (right, top),
        (-margin, top),
    ])
}

/// Check external placements against the original integer polygons and compute
/// their totals. Poses in input order are ((left, bottom), counterclockwise turn).
/// Returns `None` for a wrong count, forbidden turn, overlap or clearance violation.
/// As in [pack_polygons], the square gap is conservative at diagonals.
/// The result has zero internal rounds. Preserve the poses themselves for replay.
///
/// # Errors
///
/// Invalid strip or contour data and arithmetic overflow produce [PackError].
pub fn validate_polygon_layout<K: Clone>(
    width: i64,
    items: &[PolygonItem<'_, K>],
    c: Clearance,
    poses: &[(Point, bool)],
) -> Result<Option<Packing<K>>, PackError> {
    crate::packing::validate::<()>(width, &[], c)?;
    if items.len() != poses.len() {
        return Ok(None);
    }
    let mut placed: Vec<(Shape, Point)> = Vec::with_capacity(items.len());
    let mut placements = Vec::with_capacity(items.len());
    let mut length = 0;
    let mut area2 = 0i128;
    for (i, (item, &(at @ (x, y), turned))) in items.iter().zip(poses).enumerate() {
        let mut shape = Shape::new(item.contour, i)?;
        if turned {
            shape = shape.turned();
        }
        if (turned && !item.may_turn)
            || x < c.edge
            || y < c.end
            || i128::from(x) + i128::from(shape.width) + i128::from(c.edge) > i128::from(width)
        {
            return Ok(None);
        }
        let end = y
            .checked_add(shape.height)
            .and_then(|v| v.checked_add(c.end))
            .ok_or(PackError::Overflow)?;
        if placed
            .iter()
            .any(|(s, p)| shape.conflicts(at, s, *p, c.item))
        {
            return Ok(None);
        }
        length = length.max(end);
        // Disjoint shapes inside a valid i64 strip have twice-area below 2^127.
        area2 += shape.twice_area();
        placed.push((shape, at));
        placements.push(Placement {
            key: item.key.clone(),
            x,
            y,
            turned,
        });
    }
    let density_ppm = if length == 0 {
        0
    } else {
        let parts = area2.checked_mul(500_000).ok_or(PackError::Overflow)?;
        round_half_even(parts, i128::from(width) * i128::from(length))
            .ok()
            .and_then(|v| u32::try_from(v).ok())
            .ok_or(PackError::Overflow)?
    };
    Ok(Some(Packing {
        placements,
        strip_length: length,
        density_ppm,
        rounds_completed: 0,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeout_during_contact_generation_or_collision_checks() {
        let shape = Shape::new(&[(0, 0), (1, 0), (0, 1)], 0).unwrap();
        let placed = [Located {
            shape: &shape,
            at: (0, 0),
            index: 0,
            turned: false,
        }];
        let c = Clearance::default();
        assert_eq!(lowest(&shape, &placed, 2, c, 3, None), Some((1, 0)));
        assert_eq!(lowest(&shape, &placed, 1, c, 2, None), None);
        assert_eq!(lowest(&shape, &placed, 1, c, 1, None), None);
        for previous in [&placed[..], &[]] {
            assert_eq!(
                lowest(
                    &shape,
                    previous,
                    2,
                    Clearance::default(),
                    3,
                    Some(Instant::now())
                ),
                None
            );
        }
    }
}
