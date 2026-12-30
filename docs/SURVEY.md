# Survey of Existing Libraries

Status: done on 2026-12-30, before the first implementation commit, as the specification (§8) requires. Versions and activity are as of that date.

## 1. Result

No library covers `PACK-1`, `OFFSET-1` or `PATH-1` as specified, so none is wrapped whole.

- **`PACK-1`: write it here.** The nearest library, `snugly`, has 32-bit coordinates, one rotation flag for all items, no rounds or time limit, and no shelf bound.
- **`OFFSET-1`: write the corner construction here and reuse the integer boolean engine of `i_overlay`** to resolve crossings, splits and holes. `polyclip` is the reference to test against, and the replacement if `i_overlay` fails the checks of §7.
- **`UNION-1`: a thin layer over the same engine.**
- **`PATH-1` and area: write them here.**
- **`PACK-2` and `SIMPLIFY-1`: postponed.** No nesting library works on integers.

## 2. How the survey was done

- Candidates came from the Rust package registry (searches for strip, rectangle and bin packing, cutting stock, nesting, polygon offset, clipping, buffering, simplification, and travelling-salesman heuristics), from code hosting, and from the literature in §8.
- For the shortlist, the licence, release dates and contributors come from the registry and the repository. The behaviour comes from the published source, tests and documentation; for the C++, JavaScript and Python libraries, mostly from the documentation.
- **Nothing was compiled or run.** Statements about output, such as "deterministic", are what the source and its documentation show, not a measurement. §7 lists what must still be measured.

**Deterministic** below means: the same input gives the same output on every platform. A library that uses floating point can still be deterministic, if it uses only operations with one correct result (add, multiply, divide, square root) or a software maths library. Rust does not promise the same result on every platform for `sin`, `cos`, `acos` and `atan2` from its standard library.

## 3. Packing rectangles (`PACK-1`, `PACK-3`, `PACK-4`)

| Library | Covers | Licence | Deterministic | Integer-based | Verdict |
|---|---|---|---|---|---|
| `snugly` 0.2.0 (Rust) | Rectangles on a strip of fixed width, shortest length: best of a skyline packer and a fixed set of MaxRects variants. Right-angle rotation, one padding value | MIT-0 | Yes: depends only on the input; fixed order for ties | Yes, `u32` | Nearest match; not enough, see below |
| PackingSolver (C++) | Rectangles, optional guillotine cuts, "open dimension" (strip) objective, item rotation | MIT | Partly: it has a deterministic mode; the default mode runs until its time limit | Lengths `int64`; some values `double` | Not wrapped: needs a C++ build that fetches many dependencies, and unsafe bindings |
| `bin-packing` 0.9.1 (Rust) | Rectangles on sheets of fixed size: shelf, skyline, MaxRects, guillotine, with a saw gap | MIT | With a seed; not promised across platforms | Yes, `u32` (costs `f64`) | Minimises sheets and waste, not length. Its strip objective exists only in the floating-point irregular solver |
| `tex-packer-layout` 0.7.0 (Rust) | Rectangles on pages, several effort levels, groups kept on one page | MIT or Apache-2.0 | Yes, with a seed | Yes, `u32` | Minimises pages and page area, not length |
| `rectangle-pack` 0.4.2, `crunch` 0.5.3, `rect_packer` 0.2.1, `max_rects` 1.0.2, `guillotiere` 0.7.0 (Rust) | Rectangles in bins of fixed size | MIT, or MIT or Apache-2.0 | `rectangle-pack` says so; others not checked | Not checked for `max_rects` and `guillotiere`; the others yes | No strip objective. All but `guillotiere` had their last release in 2023 or earlier |
| `cut-optimizer-2d` 0.4.2 (Rust) | Rectangles on stock sheets, guillotine or nested, with a saw gap | MIT or Apache-2.0 | Not checked | Sizes yes, internal scores `f64` | No strip objective; last release 2022 |
| `rectpack` (Python) | Skyline, MaxRects, guillotine in bins | Apache-2.0 | Not checked | Not checked | Wrong language; last change 2021 |

### `snugly` against `PACK-1`

| `PACK-1` | Met? |
|---|---|
| 1. Three clearances | Yes, by a transformation: add `d_item` to both sides of every item, make the strip `W − 2·d_edge + d_item` wide, and shift the result. This keeps a gap of `d_item` along x or along y, so the Euclidean distance is at least `d_item` |
| 2. Infeasible item named | Nearly: it gives the index of the first item that does not fit |
| 2. `may_turn` per item | No: one flag for all items |
| 3. Seed, numbered rounds, time or round limit | No |
| 4. Never longer than the shelf result | Not guaranteed: it never compares with a shelf placement and does not offer one |
| 5. Density | No, but easy to compute from the result |
| 6. 2,000 items in the caller's time limit | It takes no time limit |
| `PK-AC-10` (overflow is an error) | No: coordinates are `u32` and sums are unchecked. A sort key multiplies two `u32` sides, which overflows for a 250,000 × 100,000 item, as in the worked example of the specification (§7): a panic when overflow checks are on, a wrong sort key when they are off |
| Maintenance | First released 2026-11-13, one contributor |

## 4. Irregular nesting (`PACK-2`)

| Library | Covers | Licence | Deterministic | Integer-based | Verdict |
|---|---|---|---|---|---|
| `jagua-rs` 2.0.0 and `sparrow` 0.3.0 (Rust) | Collision detection for nesting, and a strip packing search built on it; minimum separation; discrete or continuous rotation. Its authors report state-of-the-art results (§8) | MPL-2.0 and MIT | With a seed, not promised across platforms; phases stop on time | No, floating point | Reference for a later `PACK-2` |
| `u-nesting-d2` 0.31.0 (Rust) | Polygons with holes on a sheet or strip; several search methods | MIT | Not promised | No, `f64` | Reference only |
| `bin-packing` 0.9.1, irregular part (Rust) | Curved and polygonal parts on sheets or strips, with item and edge spacing | MIT | Not promised | No, `f64` | Reference only |
| PackingSolver, irregular part (C++) | Polygons, arcs, holes, strips | MIT | As in §3 | Not checked | As in §3 |
| `libnest2d` (C++) | Polygons on sheets | LGPL-3.0 | Not checked | Not checked | The licence does not suit a crate under MIT or Apache-2.0 that is linked statically; last change 2024 |
| SVGnest (JavaScript) | Nesting of vector drawings | MIT | Not checked | Not checked | Wrong language; last change 2024 |

## 5. Offset, union and simplification (`OFFSET-1`, `UNION-1`, `SIMPLIFY-1`, area)

| Library | Covers | Licence | Deterministic | Integer-based | Verdict |
|---|---|---|---|---|---|
| `i_overlay` 9.5.0 (Rust) | Union and other boolean operations with four fill rules; offset with bevel, mitre and round corners | MIT or Apache-2.0 (its helper `i_float` is MIT) | Yes: integer construction is the default for offsets and is documented as deterministic across platforms | Yes: `i16`, `i32`, `i64`, products in a wider type | Strongest engine. Active since 2023, 8 contributors, about 8 million downloads in 90 days |
| `polyclip` 0.0.7 (Rust) | The same, plus simplification that keeps the topology, exact doubled area, exact distances | MIT | Yes: documented as bit-identical across platforms, uses a software maths library, tested on three operating systems | Coordinates `i64` within ±2^40 and exact predicates; new points computed in `f64`, then rounded | Closest to the specification's wording, but first released 2026-10-03, one contributor, version 0.0.x |
| `clipper2-rust` 2.0.4, `clipper2-rs` 0.3.2 (Rust) | Ports of Clipper2: boolean operations, offset, simplification | BSL-1.0 | Not promised for offsets: round corners use the standard library's `sin`, `cos`, `acos`, `atan2` | Coordinates `i64`; offsets computed in `f64` | Good reference to compare results with |
| `clipper2` 0.6.2 and `clipper2c-sys` 0.2.2 (Rust over C++), `geo-clipper` 0.9.0 (Rust over the older Clipper) | The same operations | MIT or Apache-2.0; ISC | Depends on the C++ build | Engine yes; `clipper2` takes `f64` | Unsafe bindings to C++ |
| `solidmesh-clipper` 0.8.19 (Rust) | Port of the older Clipper 6.4.2 | BSD-2-Clause | Not checked | Coordinates integer | No gain over the entries above |
| `knipsa` 0.3.0 (Rust) | Boolean operations, offset, triangulation | MIT or Apache-2.0 | Not promised; offset uses `atan2` and `sin_cos` | Coordinates integer or `f64` | Five months old, one contributor |
| `geo` 0.34.0 (Rust) | Buffer and boolean operations (it depends on `i_overlay`), simplification | MIT or Apache-2.0 | Not promised | No, floating-point API | Use `i_overlay` directly instead |
| `cavalier_contours` 0.9.0 (Rust) | Offset of polylines with arcs | MIT or Apache-2.0 | Not promised | No | Floating point |
| `offset-polygon` 0.1.0 (Rust) | Offset by winding numbers | MIT or Apache-2.0 | Not promised | No | One release, 2019 |

The Clipper2 repository moved in 2026 to a new organisation and maintainer. The old address is archived; the project is not.

### The nearest libraries against `OFFSET-1`

| `OFFSET-1` | `i_overlay` | `polyclip` | Clipper2 ports |
|---|---|---|---|
| 1. Mitre limit as a multiple of the distance, an integer | No: an angle | A ratio, but `f64` | A ratio, but `f64` |
| 1. A corner beyond the limit is **bevelled** | No: cut at the limit | No: cut at the limit | No: squared |
| 1. Round corners with a stated maximum deviation | No: an angular step | Yes | Yes, `f64` |
| 2. List of results; outer counter-clockwise, holes clockwise | Yes (the direction is an option) | Yes | Not checked |
| 3. No self-intersection after rounding | Crossings are resolved on the integer grid; a contour may touch itself unless the `ogc` option is on | Documented and property-tested | Not promised |
| 3. Greatest deviation stated | Not found | At most half a grid diagonal for the union step | Not found |
| 4. Rectangle grown exactly | Its tests check shapes with right angles, through the floating-point adapter | A documentation example shows it | Not checked |
| 5. Invalid contour reported | No: the caller must supply a valid contour | No: it repairs the contour | Not checked |
| `PK-AC-10` (overflow is an error) | No: beyond 2^62 the result can be wrong; an optional check exists | Yes, beyond 2^40 | `clipper2-rs` yes |
| `unsafe` code inside | Yes, some | None | None |

So each of them needs a layer on top that validates the input and converts the parameters, and each treats a corner beyond the mitre limit differently from the specification.

## 6. Contour length and order (`PATH-1`)

| Library | Covers | Licence | Deterministic | Integer-based | Verdict |
|---|---|---|---|---|---|
| `tsp-ils` 0.2.0 (Rust) | Closed tour of points: 2-opt and Or-opt with restarts | Apache-2.0 | Documented only for its build without a clock | No, `f64` | Closed tour; no choice of entry point on a contour |
| `u-nesting-cutting` 0.31.0 (Rust) | Order of contours with entry points, nearest neighbour and 2-opt, inner contours first | MIT | Not promised | No, `f64` | Nearest in scope; reference for item 3 |
| `u-routing` 0.30.0, `vrp` (Rust) | Vehicle routing | MIT; Apache-2.0 | Not checked | No for `u-routing`; `vrp` not checked | Much larger problem |

No library found covers `PATH-1`: none is integer-based with a total rounded up once.

## 7. Decision

Two proposals were written independently and a third review compared them. Both made the choices of §1. The review found the construction error described under "Raw curve" and the limits listed under "To measure first".

**`PACK-1`.** Reusing `snugly` as one source of candidate layouts was considered. It would keep the 32-bit limit, it cannot be stopped between rounds, and the shelf, seed, rounds and per-item rotation would still be written here. It remains useful for comparing density.

**`OFFSET-1`.** The hard part is resolving crossings on an integer grid, and that is the part reused. Building the corners here gives the bevel beyond the mitre limit, the limit as a ratio, and round corners by maximum deviation. `i_overlay` was preferred to `polyclip` for its age, number of contributors, use and coordinate range. The cost is some `unsafe` code inside a dependency and frequent major versions, so it stays behind an internal interface. Its exact version should be part of what "determinism is per version" means.

**Raw curve.** Move each edge by the distance, join the corners, and keep the regions with a positive winding number. Where two moved edges overlap instead of leaving a gap, the curve must pass through the original corner. Intersecting the two moved edges there is wrong: a 100 × 100 square moved inward by 60 would give (60, 60), (40, 60), (40, 40), (60, 40), which still runs counter-clockwise and so would be returned as a 20 × 20 square. The correct result is empty (`PK-AC-05`).

**Alternative.** If the specification allowed a corner beyond the mitre limit to be cut at the limit, as `i_overlay` and `polyclip` do, their own offset functions could be wrapped with much less code. This would change what callers get, so it is not assumed here.

### To measure first

Nothing below is proven by reading the source. The implementation should start with these checks:

1. The greatest deviation of the `i_overlay` result on dense, nearly parallel and long edges. Its snapping distance can grow between repair passes and no total bound was found, while `OFFSET-1` item 3 requires a stated one. If no bound can be defended, use `polyclip`'s boolean engine, which documents one and has the same fill rule.
2. `PK-AC-11` with an independent checker. The `ogc` option of `i_overlay`, off by default, is needed so that a contour does not pass twice through one point.
3. An inward offset just beyond the inradius is empty, and a small outward offset of a convex contour contains it.
4. The same bytes on two platforms, in debug and release builds.
5. `i_overlay` against `polyclip` on the same raw curves, within ±2^40.
6. `PACK-1`: time of the first round for 2,000 items, and density compared with `snugly`.

### To settle in the specification before `OFFSET-1`

- The unit of the integer mitre limit: √2 is not an integer.
- The meaning of a maximum deviation of 0 for round corners.
- The allowed coordinate range: the engine is safe within ±2^62, while the specification allows any 64-bit result.
- Whether two contours of one result may touch at a point.

## 8. Published methods

Packing rectangles on a strip is strongly NP-hard. Unless P = NP, no polynomial-time method guarantees a length below 3/2 of the optimum. The bounds below are for items that may not be turned; `h_max` is the height of the tallest item.

| Method | Guarantee or use | Source |
|---|---|---|
| Next-fit decreasing height: the shelf of `PACK-1` item 4 | At most 2 × optimum + `h_max`; `O(n log n)` | Coffman, Garey, Johnson, Tarjan, *SIAM J. Comput.* 9(4), 1980 |
| First-fit decreasing height: as above, but an item may go back to an earlier row | At most 1.7 × optimum + `h_max` | Same |
| Steinberg; Reverse-fit | At most 2 × optimum | Steinberg, *SIAM J. Comput.* 26(2), 1997; Schiermeyer, ESA 1994 |
| Best fit: at each step, choose the item that suits the free place best | A heuristic; `O(n log n)` time and linear space are possible | Burke, Kendall, Whitwell, *Operations Research* 52(4), 2004; Imahori, Yagiura, *Computers & Operations Research* 37(2), 2010 |
| Skyline with a fitness score, and tabu search over the item order | Its authors report better results than earlier methods on the standard test sets | Wei, Oon, Zhu, Lim, *European J. of Operational Research* 215(2), 2011 |
| Irregular shapes: no-fit polygons and other geometry | Background for `PACK-2` | Bennell, Oliveira, *European J. of Operational Research* 184(2), 2008 |
| Irregular strip packing: the search behind `sparrow` | Background for `PACK-2` | "An open-source heuristic to reboot 2D nesting research", arXiv 2509.13329, 2025 |
| Offset by winding numbers: build one raw curve of moved edges and corner joins, then keep the regions with the right winding number | `O((n + k) log n)` for `k` crossings; handles several polygons and holes | Chen, McMains, "Polygon offsetting by computing winding numbers", 2005 |
