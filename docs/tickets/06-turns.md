# Evaluate additional lossless turns for irregular artwork

Extend per-item orientation choices with 180° and 270° where allowed. Keep the existing 0° and optional 90° behavior as the default. Assess arbitrary-angle nesting separately for vector geometry.

## Acceptance criteria

- Return an explicit orientation without silently changing the existing boolean placement contract. Respect fixed reading directions and verify repeatability across supported platforms.
- Apply the same integer transform to artwork, clearance envelope and cut outline. Test asymmetric, non-square images with transparent borders. Invert each transform and recover all visible source samples exactly.
- Compare yield and runtime on a case that improves only with a half-turn and a case where no turn helps.
- Document that arbitrary-angle raster rotation generally requires resampling. Reject it in lossless mode. For vector-only trials, specify error bounds and conservatively validate separation before accepting a placement.
