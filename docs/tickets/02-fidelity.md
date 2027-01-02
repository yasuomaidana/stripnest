# Protect color and physical size across mixed artwork

Define the print contract shared by decoded files and caller-provided pixels. Ship this with mixed-format import.

## Acceptance criteria

- Preflight each picture against the sheet pixel pitch. Report missing or conflicting resolution and the effective physical size. Require an explicit interpretation for unknown pitch. Never silently resize, change aspect ratio, or claim different native pitches can all be preserved on one raster.
- Preserve a common supported ICC profile in the output. Define explicit handling for untagged images. Reject incompatible profiles, unsupported CMYK, high bit depths or premultiplied samples before placement unless an explicit conversion policy is available.
- Round-trip the exported PNG and compare every nontransparent sample, including partially transparent edges, with the decoded oriented input at both supported turns. Check profile bytes and resolution metadata. Do not copy private source metadata.
- Verify that switching cut output on or off leaves the print bytes unchanged for the same layout. Report any requested conversion separately from packing.
