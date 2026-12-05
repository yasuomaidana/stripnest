# Strip Packing, Contour Offset, and Contour Length: Library Specification

> First specification. Status: proposed; nothing is implemented yet. The survey of existing libraries (§8) comes before any code.

## 1. Purpose

Many cut-from-roll processes share one problem: place a set of flat shapes on a strip of fixed width so that the strip is as short as possible, keep a gap between shapes, then cut around each shape. This library provides the three geometric functions that problem needs, with integer coordinates and deterministic results.

It does no input or output, draws nothing, and knows nothing about what the shapes are.

## 2. Scope

| Item | Release |
|---|---|
| `PACK-1` Rectangles on a strip with clearance and right-angle rotation | First |
| `OFFSET-1` Offset of a closed polygon | First |
| `PATH-1` Length and visiting order of closed contours | First |
| `PACK-2` Simple polygons on a strip (true-shape) behind the `PACK-1` interface | Later |
| Free rotation, shapes with holes placed inside other shapes, several strips | Not planned |

## 3. Concepts

- **Unit.** All coordinates and lengths are signed 64-bit integers in a unit the caller chooses (for example micrometres). The library never converts units and uses no floating-point number in any result.
- **Strip.** A half-plane region of fixed width `W` on the x axis and unbounded length on the y axis, starting at y = 0.
- **Item.** A rectangle with a width, a height, a caller-supplied key, and a flag that says whether it may be turned by 90 degrees. Equal items may repeat.
- **Clearance.** Three distances: the item clearance `d_item`, the least distance between any two placed items; the edge clearance `d_edge`, the least distance between an item and the strip's two long edges; and the end clearance `d_end`, the least distance between an item and the strip's start and its end. A caller who cuts several strips one after another from one roll can pass `d_end = d_item / 2`, so items on neighbouring strips keep `d_item` between them.
- **Placement.** For each item: the position of its lower-left corner and whether it was turned.
- **Strip length.** The largest y reached by any placed item, plus `d_end`.
- **Density.** The sum of item areas divided by `W` times the strip length, as parts per million.
- **Contour.** A closed polygon given as a list of integer points, without self-intersection.

## 4. Requirements

### `PACK-1` Rectangles on a strip

Given `W`, a list of items, `d_item ≥ 0`, `d_edge ≥ 0`, `d_end ≥ 0`, a seed, and a time limit, return placements that satisfy every constraint and make the strip length small.

1. **Validity.** No two placed rectangles are closer than `d_item`. No rectangle is closer than `d_edge` to x = 0 or x = `W`, or closer than `d_end` to y = 0 or to the strip's end. Every item is placed exactly once.
2. **Infeasible input.** If an item cannot fit the width in any allowed orientation (its smaller allowed side plus twice `d_edge` exceeds `W`), the call fails and names that item's key. Nothing is placed.
3. **Determinism.** The same input and seed give the same placements on every platform. The time limit must not break this: the search proceeds in numbered rounds, the result reports the last completed round, and a caller who needs exact reproduction passes a round limit instead of a time limit.
4. **Baseline bound.** The result is never longer than the row-by-row placement of the items sorted by height (the "shelf" result), which the library also exposes as its own function.
5. **Quality.** No optimality is promised. The library reports density so callers can measure it. The method (for example a skyline or guillotine heuristic with local improvement) is an implementation choice and may change between minor versions; determinism is per version.
6. **Scale.** A list of 2,000 items returns a valid result within the limit on one thread.
7. **Grouping.** Optional: a caller may mark items that must stay in one contiguous band of the strip, so the strip can be cut across between groups.

### `OFFSET-1` Polygon offset

Given a contour and a signed distance, return the contour or contours at that distance outside (positive) or inside (negative).

1. Corner style is a parameter: mitre with a limit, bevel, or round with a stated maximum deviation.
2. An inward offset may split a contour into several or remove it; the result is a list.
3. The result has no self-intersection.
4. Offsetting a rectangle outward by `d` with mitre corners gives the rectangle grown by `d` on each side, exactly.

### `PATH-1` Contour length and order

1. **Length.** Given placed contours, return the sum of their perimeters. Because coordinates are integers and edges may be diagonal, the result is a rational bound: the library returns the length rounded up to the unit, and states the rounding.
2. **Order.** Given placed contours and a start point, return a visiting order and an entry point on each contour that makes the travel between contours short. A nearest-neighbour order with a 2-opt pass is enough; no optimality is promised. The result reports total travel length.
3. **Inside first.** Optional: when one contour lies inside another, the inner one is visited first.

### `PACK-2` True-shape placement

The same call as `PACK-1` with items given as contours. Placement by bounding rectangle is always a valid answer, so `PACK-2` is never worse than `PACK-1` on the items' bounding rectangles. Rotation is limited to a caller-supplied finite set of angles.

## 5. Interface Sketch

```
pack_rectangles(strip_width, items, clearance, options) -> Result<Packing, PackError>
shelf_rectangles(strip_width, items, clearance)         -> Result<Packing, PackError>
offset_polygon(contour, distance, corner_style)         -> Vec<Contour>
contour_length(contours)                                -> Length
contour_order(contours, start, options)                 -> Tour

Clearance { item, edge, end }
Packing { placements: Vec<Placement>, strip_length, density_ppm, rounds_completed }
Placement { key, x, y, rotated }
```

Names are indicative. The library is `no_std`-friendly where practical, forbids unsafe code, and has no dependency that performs input or output.

## 6. Acceptance Criteria

- **PK-AC-01** For any generated input that is feasible, every placement satisfies the item, edge, and end clearances (property test with an independent checker).
- **PK-AC-02** For any feasible input, the packed strip length is less than or equal to the shelf strip length.
- **PK-AC-03** The same input, seed, and round limit give byte-identical output on two platforms.
- **PK-AC-04** An infeasible item is reported by key and no partial result is returned.
- **PK-AC-05** The outward mitre offset of an axis-aligned rectangle is exact; the offset of a convex polygon contains the original; the inward offset by more than the inradius is empty.
- **PK-AC-06** The reported contour length of a set of axis-aligned rectangles equals the sum of their perimeters exactly.
- **PK-AC-07** The visiting order contains every contour once.
- **PK-AC-08** No floating-point value appears in any public type.

## 7. Worked Example

Strip width 560,000 units. Item clearance `d_item` 5,000; edge clearance `d_edge` 5,000; end clearance `d_end` 5,000. Twelve items: four of 250,000 × 100,000, eight of 120,000 × 120,000, all may be turned.

A shelf placement puts two of the wide items on a row (250,000 + 5,000 + 250,000 = 505,000, within the usable width `W` − 2 × `d_edge` = 550,000), so two rows for the four wide items, each 100,000 high. The square items go four to a row (4 × 120,000 + 3 × 5,000 = 495,000), two rows, each 120,000 high. Strip length = `d_end` + 100,000 + `d_item` + 100,000 + `d_item` + 120,000 + `d_item` + 120,000 + `d_end` = 5,000 + 100,000 + 5,000 + 100,000 + 5,000 + 120,000 + 5,000 + 120,000 + 5,000 = 465,000.

Item area = 4 × 25,000,000,000 + 8 × 14,400,000,000 = 215,200,000,000. Density = 215,200,000,000 ÷ (560,000 × 465,000) ≈ 826,421 parts per million.

A better packing must not exceed 465,000 (PK-AC-02). Turning one wide item to stand beside squares cannot help here, because 250,000 is taller than any row; the packer may still find a shorter strip by mixing rows, and reports what it found.

Cut length with an outward offset of 2,000 on every item: each wide item's contour is 254,000 × 104,000, perimeter 716,000; each square's is 124,000 × 124,000, perimeter 496,000. Total = 4 × 716,000 + 8 × 496,000 = 6,832,000 units.

## 8. Prior Work to Survey Before Writing Code

Existing open-source libraries for rectangle packing, irregular nesting, and polygon clipping and offsetting are surveyed first, with their licences and whether they are deterministic and integer-based. If one covers `PACK-1` or `OFFSET-1` with a compatible licence, this library wraps it behind the interface above or is not created. The survey's result is recorded in the repository before the first implementation commit.

## 9. Open Questions

1. Library name and licence.
2. Is the grouping option of `PACK-1` item 7 needed in the first release?
3. Should `PATH-1` length be returned as an exact rational instead of a rounded integer?
4. Which of the candidate additions of §10 belong in the first release?

## 10. Candidate Additions (not in the first release unless decided)

Each is a general geometric function. None changes `PACK-1`, `OFFSET-1`, or `PATH-1`.

| ID | Function |
|---|---|
| `PACK-3` | **Bounded strip, largest count.** As `PACK-1`, with a maximum strip length `L_max` and a target count per item. Places as many items as fit; returns the count placed per item key and the unused length. Each item may carry its own clearance; the gap between two items is at least the larger of their two clearances. Determinism as `PACK-1` |
| `PACK-4` | **Blocks in a strip.** Given a block of width `w ≤ W` and height `h`, a gap between blocks, and a target length `L`, return how many whole blocks fit, their positions, and the residual length |
| `SIMPLIFY-1` | **Bounded simplification of a closed contour.** Given a tolerance `t ≥ 0`, return a contour with fewer points whose every point is within `t` of the input; the result is closed and has no self-intersection |
| `UNION-1` | **Union of closed contours** (nonzero fill), before or after `OFFSET-1`; the result has no self-intersection |
| `PATH-1` item 4 | **Area.** The area enclosed by a set of contours, as an exact integer of twice the area |
