# Print and nesting backlog

These are planned changes. The current print API accepts decoded RGBA8 pixels and produces a PNG and an optional separate SVG. The [changelog](../../CHANGELOG.md) lists implemented behavior.

| Ticket | Deliverable | Priority |
|---|---|---|
| STRIP-15 | [Mixed PNG and JPEG input with a path for additional codecs](01-import.md) | High |
| STRIP-16 | [Color profiles, source pitch and lossless verification](02-fidelity.md) | High |
| STRIP-17 | [One outward knife distance per picture](03-distance.md) | High |
| STRIP-18 | [Registration, exclusion zones and physical calibration](04-registration.md) | Medium |
| STRIP-19 | [Film yield, throughput and peak memory](05-yield.md) | Medium |
| STRIP-20 | [Additional lossless orientations](06-turns.md) | Low |

## Delivery order

1. Define the fidelity contract alongside import. Ship mixed files only when both STRIP-15 and STRIP-16 pass. JPEG compression losses already present in a source cannot be undone.
2. Develop STRIP-17 on decoded artwork in parallel. Reuse the offset, union and simplification work (STRIP-5, STRIP-7 and STRIP-8). Only the distance is configurable. Enabling a cut file and reserving space for a cut are separate decisions.
3. Combine the contour and bounded-sheet work (STRIP-9) for STRIP-18. Verify both file origins and the physical scale before device trials.
4. Record a baseline under STRIP-19 before changing defaults. Repeat it for precise contours and the additional orientations in STRIP-20.
