# True-shape strip packing (PACK-2)

## Decision and implementation plan

The core keeps the rectangle solver and provides a polygon entry point. [jagua-rs](https://github.com/JeroenGar/jagua-rs)
separates collision queries from search. Its example left-bottom-fill solver samples
positions and the authors advise against using it for production. The
[Sparrow optimizer](https://github.com/JeroenGar/sparrow) uses floating-point geometry
and timed search phases. Neither supplies our integer placements, completed-round
replay and bound against the existing rectangle search. The [optional adapter](../adapters/sparrow/README.md) uses both upstream
libraries for proposal generation. The core checks the rounded result against
the original geometry and retains a feasible baseline.

1. Validate simple rings, normalize to the bounding box and triangulate once.
   Use the same optional counterclockwise quarter turn as the rectangle API.
2. Follow Rocha (*Robust NFP generation for Nesting problems*, 2019) in
   decomposing concave shapes into convex pieces. Instead of constructing and
   merging no-fit polygons, query their interiors directly. Two triangles
   collide when the relative translation lies inside their Minkowski difference.
   Test its supporting half-planes using edge normals. Adding a square of radius
   the requested gap adds the two coordinate axes and expands each projection
   by gap times the sum of absolute normal components. This conservatively
   enforces Euclidean distance and keeps boundary contact feasible.
3. Search low positions at strip boundaries and combinations of vertex coordinate
   differences, including clearance. Liu and He's *NFP-based Nesting Algorithm
   for Irregular Shapes* motivates using contacts and a low placement score.
   Minimize top then left position, avoiding centroid arithmetic. Dean, Tu and
   Raffensperger's improved NFP construction handles two concave operands via
   sorted edges. Direct triangle queries avoid the edge stitching and internal
   boundary removal discussed by Bennell and Song (CORMSIS-05-05). In particular,
   retain exact fits in notches. This is a heuristic candidate set, not a
   complete enumeration of sloping edge contacts.
4. Compare against the same numbered rectangle rounds. Discard interrupted
   rounds, preserve input order and compute density from twice the true area.
5. Test exact fits, malformed contours, replay, overflow and independent grid
   occupancy. Measure yield on representative workloads before adopting the
   slower search by default. Consider a spatial index like jagua's if profiling
   shows that scanning placed boxes dominates.

The initial angle choices are 0 and optionally 90 degrees. Arbitrary-angle
rounding, holes, offsetting and tool paths are separate work. The square gap
can reject valid diagonal neighbours. With many vertices the contact grid
and triangle pairs can be expensive. Use a time budget for large inputs.
