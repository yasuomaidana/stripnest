# Verify registration and reserve machine exclusion zones

Support machines with fixed unprintable or uncuttable rectangles, including registration zones inside a sheet. Extend the bounded-strip work to check protected envelopes against these zones.

## Acceptance criteria

- Express zones in the sheet coordinate system. Validate bounds, preserve input ordering and account for clearance. Include a case where avoiding a zone changes which pieces fit.
- Generate the PNG and optional SVG from one immutable placement plan with a shared physical origin, dimensions and orientation. Test all four combinations of marks and cuts. No knife strokes in the print file and no artwork or cuttable marks in the cutting file.
- Verify after independent import that marks remain outside all artwork and that knife paths align with rotated artwork including transparent borders. Include an asymmetric calibration sheet and detect automatic cropping, scaling and mirroring.
- Document a physical print-and-cut check with a measured tolerance, device settings and results before claiming compatibility with a cutter. Report unusable area separately from ink coverage.
