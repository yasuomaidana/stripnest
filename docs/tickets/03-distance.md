# Place the knife path at a specified distance from the artwork

Expose one customization in the first print API for contours, a nonnegative outward distance per picture. Keep the output switch independent. Do not expose uploaded paths, manual nodes, inward cuts or style controls in this milestone.

## Acceptance criteria

- Trace the union of nonzero-alpha pixel cells at original resolution. A fully opaque photograph uses its outer image boundary. Include faint edge pixels and exclude transparent padding. Reject empty artwork. Document how islands and holes are handled, with an explicit error for unsupported topology.
- Accept a distance in integer micrometres. Zero follows the visible boundary. Use the shared offset primitive with a fixed round join, publish a maximum geometric error and round the packing envelope outward. Preserve the distance in physical coordinates through turns and export.
- Keep distance, inter-item gap, edge allowance and registration space separate. Reserve the outer envelope before placing anything. Apply the gap once between envelopes. Disabling SVG export alone must leave that reservation unchanged.
- Test a concave silhouette, thin strokes, a diagonal, disconnected islands, a narrow bay that closes, a fully opaque JPEG and two resolutions. Independently check containment, distance within tolerance, no self-crossings, no clipping and print-to-cut registration.
- Compare against the current stepped envelope. Its pixel margin is a conservative packing allowance and cannot guarantee a constant-distance cut.

Build on the existing offset, union and bounded simplification work. The first distance implementation can take already decoded pixels.
