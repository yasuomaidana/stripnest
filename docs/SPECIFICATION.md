# Strip Packing, Contour Offset, and Contour Length: Library Specification

> First specification. Status: `PACK-1` is implemented except for grouping (item 7); `PACK-2` supports 0° and optional 90° rotations ([implementation](POLYGON-PACKING.md)). General offsets and tool paths remain open. The survey of existing libraries (§8) came before any code.

## 1. Purpose

Many cut-from-roll processes share one problem: place a set of flat shapes on a strip of fixed width so that the strip is as short as possible, keep a gap between shapes, then cut around each shape. This library provides the three geometric functions that problem needs, with integer coordinates and deterministic results.

The geometry core works in memory and is independent of artwork. The optional `print` module renders a lossless sheet and separate cutting paths from RGBA8 inputs.

## 2. Scope

| Item | Release |
|---|---|
| `PACK-1` Rectangles on a strip with clearance and right-angle rotation, without grouping (item 7) | First |
| `OFFSET-1` Offset of a closed polygon | Later |
| `PATH-1` Length and visiting order of closed contours | Later |
| `PACK-2` Simple polygons on a strip (true-shape) behind the `PACK-1` interface | Initial quarter-turn implementation |
| Free rotation, shapes with holes placed inside other shapes, several strips | Not planned |

## 3. Concepts

- **Unit.** All coordinates and lengths are signed 64-bit integers in a unit the caller chooses (for example micrometres). The library never converts units and uses no floating-point number in any result. Areas and other intermediate values may need more than 64 bits. A result that does not fit its type is reported as an error; it never wraps or saturates.
- **Strip.** A region of fixed width `W > 0` on the x axis and unbounded length on the y axis, starting at y = 0.
- **Item.** A rectangle with a positive width, a positive height, a caller-supplied key, and a flag that says whether it may be turned by 90 degrees. Equal items may repeat, and a key need not be unique.
- **Clearance.** Three distances: the item clearance `d_item`, the least distance between any two placed items; the edge clearance `d_edge`, the least distance between an item and the strip's two long edges; and the end clearance `d_end`, the least distance between an item and the strip's start and its end. The distance between two items is the Euclidean distance between their nearest points, also when they face each other corner to corner; a packer may keep a wider gap there. A caller who cuts several strips one after another from one roll can pass `d_end = d_item / 2`, rounded up when `d_item` is odd, so items on neighbouring strips keep at least `d_item` between them.
- **Placement.** For each item: the position of its lower-left corner, after any turn, and whether it was turned. Placements are returned in the order of the item list.
- **Strip length.** The largest y reached by any placed item, plus `d_end`; zero when there are no items.
- **Density.** The sum of item areas divided by `W` times the strip length, as parts per million rounded to the nearest integer, ties to even; zero when there are no items. A current limit: when the sum of item areas times 1,000,000 does not fit in a signed 128-bit integer (an area above about 1.7 × 10^32), the call reports an overflow, although the density would fit.
- **Contour.** A closed polygon given as a list of at least three integer points, without self-intersection and with a non-zero area. The last point joins the first and is not repeated. The points of an input contour may run in either direction.

## 4. Requirements

### `PACK-1` Rectangles on a strip

Given `W`, a list of items, `d_item ≥ 0`, `d_edge ≥ 0`, `d_end ≥ 0`, a seed, and a time limit, a round limit, or both (at least one is required), return placements that satisfy every constraint and make the strip length small.

1. **Validity.** No two placed rectangles are closer than `d_item`. No rectangle is closer than `d_edge` to x = 0 or x = `W`, or closer than `d_end` to y = 0 or to the strip's end. Every item is placed exactly once.
2. **Infeasible input.** If an item cannot fit the width in any allowed orientation (its width, or the smaller of its two sides if it may be turned, plus twice `d_edge` exceeds `W`), the call fails and names the position of the item, counted from 0 in the list as the caller passed it. When several items do not fit, it is the first of them in that list. Nothing is placed. When the input has several faults, the call reports the first in this order: strip width; item, edge, then end clearance; the first item in the list with a side that is not positive, width before height; the first item that cannot fit; overflow. The search needs the shelf result of item 4 to compare with, so it reports an overflow whenever the shelf placement does, even if a shorter packing would fit.
3. **Determinism.** The same input and seed give the same placements on every platform. The time limit must not break this: the search proceeds in numbered rounds, the result reports the last completed round, and a caller who needs exact reproduction passes a round limit instead of a time limit. If the time limit ends before the first round completes, the result is the shelf result with zero completed rounds. The search may end before its limits when it can prove that it will find nothing shorter; the completed rounds it reports then still reproduce the result.
4. **Baseline bound.** The result is never longer than the row-by-row placement of the items sorted by height (the "shelf" result), which the library also exposes as its own function. The shelf takes the items tallest first, equal heights in list order, and starts a new row when the next item does not fit the current one. Before sorting, an item is turned only when it does not fit the width as given.
5. **Quality.** No optimality is promised. The library reports density so callers can measure it. The method (for example a skyline or guillotine heuristic with local improvement) is an implementation choice and may change between minor versions; determinism is per version. The current method fills the lowest gap of a skyline with the rectangle that suits it best, and improves the order of the rectangles by random swaps and turns, one per round. It keeps the item clearance along x or along y.
6. **Scale.** A list of 2,000 items returns a valid result within the caller's time limit on one thread.
7. **Grouping.** Optional: a caller may mark items that must stay in one contiguous band of the strip, so the strip can be cut across between groups.

### `OFFSET-1` Polygon offset

Given a contour and a signed distance, return the contour or contours at that distance outside (positive) or inside (negative).

1. Corner style is a parameter: mitre with a limit, bevel, or round with a stated maximum deviation. The mitre limit is the greatest allowed distance from the original corner to the mitred corner, as a multiple of the offset distance; a corner beyond it is bevelled. Both parameters are given as integers.
2. An inward offset may split a contour into several or remove it; the result is a list. An outward offset may close a gap and leave a hole. Outer boundaries run counter-clockwise and holes clockwise.
3. The result has no self-intersection. Its points are rounded to integers, and the library states the greatest deviation this causes.
4. Offsetting a rectangle outward by `d` with mitre corners gives the rectangle grown by `d` on each side, exactly, when the mitre limit allows a right angle (at least √2).
5. A contour that breaks the definition of §3 is reported as an error.

### `PATH-1` Contour length and order

1. **Length.** Given placed contours, return the sum of their perimeters. The length of a diagonal edge is generally irrational even when its ends are integer points, so the library returns the total rounded up to the unit, once and not per edge, and states the rounding.
2. **Order.** Given placed contours and a start point, return a visiting order and an entry point on each contour that makes the travel between contours short. A nearest-neighbour order with a 2-opt pass is enough; no optimality is promised. The result reports total travel length, from the start point to the last contour, with the same rounding. Each contour is left at its entry point.
3. **Inside first.** Optional: when one contour lies inside another, the inner one is visited first.

### `PACK-2` True-shape placement

The same call as `PACK-1` with items given as contours. Placement by bounding rectangle is always a valid answer, so `PACK-2` is never worse than `PACK-1` on the items' bounding rectangles. Rotation is limited to a caller-supplied finite set of angles.

## 5. Interface Sketch

```
pack_polygons(strip_width, items, clearance, options)   -> Result<Packing, PackError>
pack_rectangles(strip_width, items, clearance, options) -> Result<Packing, PackError>
shelf_rectangles(strip_width, items, clearance)         -> Result<Packing, PackError>
offset_polygon(contour, distance, corner_style)         -> Result<Vec<Contour>, GeometryError>
contour_length(contours)                                -> Result<Length, GeometryError>
contour_order(contours, start, options)                 -> Result<Tour, GeometryError>

Item { key, width, height, may_turn }
Clearance { item, edge, end }
PackOptions { seed, time_limit, round_limit }
Packing { placements: Vec<Placement>, strip_length, density_ppm, rounds_completed }
Placement { key, x, y, turned }
PackError = InvalidInput(reason) | Infeasible { index } | Overflow
CornerStyle = Mitre { limit } | Bevel | Round { max_deviation }
Tour { stops: Vec<Stop { contour_index, entry_point }>, travel_length }
GeometryError = InvalidContour | Overflow
```

Names are indicative. `shelf_rectangles` reports zero completed rounds. The optional behaviour of `PACK-1` item 7 and `PATH-1` item 3 is not shown. The library is `no_std`-friendly where practical, forbids unsafe code, and has no dependency that performs input or output.

## 6. Acceptance Criteria

- **PK-AC-01** For any generated input that is feasible, every placement satisfies the item, edge, and end clearances (property test with an independent checker).
- **PK-AC-02** For any feasible input, the packed strip length is less than or equal to the shelf strip length.
- **PK-AC-03** The same input, seed, and round limit give byte-identical output on two platforms.
- **PK-AC-04** An infeasible item is reported by its position in the list as passed, the first when there are several, and no partial result is returned.
- **PK-AC-05** The outward mitre offset of an axis-aligned rectangle is exact when the mitre limit is at least √2; the outward offset of a convex polygon contains the original; the inward offset by more than the inradius is empty.
- **PK-AC-06** The reported contour length of a set of axis-aligned rectangles equals the sum of their perimeters exactly.
- **PK-AC-07** The visiting order contains every contour exactly once.
- **PK-AC-08** No floating-point value appears in any public type.
- **PK-AC-09** With a valid strip width and valid clearances, an empty item list gives no placements, strip length 0, and density 0; an empty contour list gives length 0 and an empty order.
- **PK-AC-10** Input whose result does not fit in 64 bits returns an error, in debug and release builds alike.
- **PK-AC-11** No contour returned by an offset intersects itself (property test with an independent checker).

## 7. Worked Example

Strip width 560,000 units. Item clearance `d_item` 5,000; edge clearance `d_edge` 5,000; end clearance `d_end` 5,000. Twelve items: four of 250,000 × 100,000, eight of 120,000 × 120,000, all may be turned.

A shelf placement puts two of the wide items on a row (250,000 + 5,000 + 250,000 = 505,000, within the usable width `W` − 2 × `d_edge` = 550,000), so two rows for the four wide items, each 100,000 high. The square items go four to a row (4 × 120,000 + 3 × 5,000 = 495,000), two rows, each 120,000 high. Strip length = `d_end` + 100,000 + `d_item` + 100,000 + `d_item` + 120,000 + `d_item` + 120,000 + `d_end` = 5,000 + 100,000 + 5,000 + 100,000 + 5,000 + 120,000 + 5,000 + 120,000 + 5,000 = 465,000. The order of the rows does not change the length.

Item area = 4 × 25,000,000,000 + 8 × 14,400,000,000 = 215,200,000,000. Density = 215,200,000,000 ÷ (560,000 × 465,000) ≈ 826,421 parts per million.

A better packing must not exceed 465,000 (PK-AC-02). For this input the shelf result is already the shortest among packings that keep each gap along x or along y, and any such packing with a turned wide item is at least 485,000 long (both found by an exact search).

Cut length with an outward offset of 2,000 on every item: each wide item's contour is 254,000 × 104,000, perimeter 716,000; each square's is 124,000 × 124,000, perimeter 496,000. Total = 4 × 716,000 + 8 × 496,000 = 6,832,000 units.

## 8. Prior Work to Survey Before Writing Code

Existing open-source libraries for rectangle packing, irregular nesting, and polygon clipping and offsetting are surveyed first, with their licences and whether they are deterministic and integer-based. If one covers `PACK-1` or `OFFSET-1` with a compatible licence, this library wraps it behind the interface above or does not provide that function. The survey's result is recorded in the repository before the first implementation commit.

## 9. Open Questions

1. Library name and licence. Settled: `stripnest`, under MIT or Apache-2.0 at the user's option.
2. Is the grouping option of `PACK-1` item 7 needed in the first release? Settled: no.
3. Should `PATH-1` length be returned as a rational with a stated error bound instead of a rounded integer? An exact rational is not possible in general (`PATH-1` item 1).
4. Which of the candidate additions of §10 belong in the first release? Settled: none.

## 10. Candidate Additions (not in the first release)

Each is a general geometric function. None changes the existing requirements of `PACK-1`, `OFFSET-1`, or `PATH-1`; the area function would be added to `PATH-1` as item 4.

| ID | Function |
|---|---|
| `PACK-3` | **Bounded strip, largest count.** As `PACK-1`, with a maximum strip length `L_max` and a target count per item. Places as many items as fit; returns the count placed per item key and the unused length. Each item may carry its own clearance; the gap between two items is at least the larger of their two clearances. Determinism as `PACK-1` |
| `PACK-4` | **Blocks in a strip.** Given a block of width `w ≤ W` and height `h`, a gap between blocks, and a target length `L`, return how many whole blocks fit, their positions, and the residual length |
| `SIMPLIFY-1` | **Bounded simplification of a closed contour.** Given a tolerance `t ≥ 0`, return a contour with no more points than the input, whose every point is within `t` of the input; the result is closed and has no self-intersection |
| `UNION-1` | **Union of closed contours** (nonzero fill), before or after `OFFSET-1`; the result has no self-intersection |
| `PATH-1` item 4 | **Area.** The area enclosed by a set of contours, as an exact integer of twice the area |
