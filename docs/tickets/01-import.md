# Decode mixed PNG and JPEG batches at native resolution

Add an optional in-memory decoder ahead of the existing RGBA8 renderer. Keep decoded-pixel callers and the geometry-only build independent of codecs.

## Acceptance criteria

- Recognize PNG and JPEG by content. Report unsupported, corrupt, oversized and ambiguous multi-frame input by index. Bound decoded dimensions, total bytes and frame count before allocation. Never silently select a frame.
- Preserve PNG alpha, including alpha 1. Treat JPEG as opaque across the whole image, including white backgrounds. Decode it once, with no further lossy encoding. Apply all eight EXIF orientations once by pixel permutation before measuring or tracing.
- Keep native dimensions and source resolution metadata. Hand off profiles, unknown resolution, unsupported sample depths and color models to the fidelity policy. Reject unsupported conversions explicitly.
- Test mixed jobs, duplicate filenames, misleading extensions, indexed transparency, grayscale, truncated bytes and oversized headers. Compare the placed pixels to the oriented decoded samples.
- Document an adapter boundary and a support matrix for later WebP, TIFF and other formats. Require the same fixtures before enabling each codec. No network or filesystem access in the library.
