# 2026-12-17 — Arc preview renders only the curve

## User request
The user confirmed vector snapping works and asked to change arc drawing so the arc is the only geometry shown. The existing preview displayed two straight construction legs between the arc's start, selected midpoint, and end.

## Source inspection
- Arc input uses the **A** key to mark the next placed point as the circular-arc midpoint between the preceding and following vertices.
- `paint_tool_previews` already expands the three-point input into sampled arc geometry for the live cursor preview.
- A second pending-overlay pass in `paint_measurements` still rendered the raw click points as a straight polyline. This duplicate overlay was the source of the two unwanted legs.
- A trailing midpoint awaiting its endpoint is a control point, not a completed straight segment.

## Implemented
- Added `pending_arc_path_points`, which expands completed arc triples before painting the pending path.
- A trailing, unfinished arc midpoint is omitted from the static pending line; the live cursor preview continues to show the curve through that midpoint.
- Raw point handles remain visible, but the displayed path follows only the curve rather than the midpoint construction legs.
- Added two desktop regression tests: completed arc paths contain no direct start-to-midpoint or midpoint-to-endpoint legs; unfinished midpoint control points do not create a straight segment.

## Source
- Committed to `main`: `037a2d08a6292901433633897e89176da7131786`.
- Changed: `apps/plancrawler-desktop/src/app.rs`.
- Automated CI was not yet returned at the time of this note; check the commit's workflow runs before claiming CI success.
- Manual Windows verification remains useful: draw a linear arc, then an arc within Area/Volume and Perimeter, and confirm no straight control legs appear during cursor preview or after the geometry is committed.
