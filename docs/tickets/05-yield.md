# Benchmark film usage and memory on irregular print batches

Measure whether finer outlines and faster collision rejection improve actual printable yield. Use redistributable synthetic fixtures and a reproducible runner.

## Acceptance criteria

- Compare bounding boxes, current stepped envelopes and traced contours on identical artwork. Cover dense logos, sparse islands, photographic rectangles, mixed repeats and interlocking shapes. Vary margins, gaps, registration space and end waste.
- Report length, nontransparent coverage over the full roll, protected density, unused area, elapsed time and peak memory. Compare equal-round and equal-time results separately. Replay the recorded seed and completed rounds and independently validate each result.
- Profile vertex matching, triangle tests and full-canvas allocation. Evaluate spatial indexing and tiled or streamed PNG output under an explicit memory budget. Require sample-identical output for rendering changes.
- Publish baseline data and regression thresholds before changing defaults. Include a batch where fine outlines provide no gain and count the cost of preprocessing separately.
