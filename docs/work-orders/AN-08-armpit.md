# AN-08: no sliver under a raised arm

- **ID:** AN-08
- **Revision:** v1.0
- **Status:** done. Patch: Animations 9 (Alpha 0.1.52, mesh fix: sliver gone, but the upper arm's shape changed,
  rejected) replaced by Patch: Animations 10 (Alpha 0.1.53, bake fix, mesh as before). Player: arms normal, armpit clean
- **Date:** 2026-11-29
- **Owner:** animation lane
- **Base:** main 56f946b (Alpha 0.1.51)

## Goal

Player report: "the triangle under the arm is glitching out" (crawling, seen from above). No stretched, flickering skin
under a raised arm.

## Cause (measured, `examples/armpit_report`)

The figure converter (`scripts/glb_figure.py`) swings the model's T-posed arms down to hang. The armpit skin, weighted
to the arm, folded down into the chest: two points per arm sat 11 to 15 cm in from the arm and 21 cm below the
shoulder pivot, 25 cm from it, tagged arm and stitched to two torso triangles. Raised overhead (prone, crawling, about
150 degrees) the arm swung them about half a metre and drew those torso triangles into a 30 to 37 cm sliver under the
arm, its shading changing as the arm moved. It was there since the soft seams (Patch: Animations 5); the AN-07 crawl
put it in view.

## Tried and rejected (each moves the stretch rather than removing it)

- Vest kept off the arm: its corner spiked out of the shoulder.
- Wider shoulder band (`SEAM_REACH`): worse (52 cm); a blended turn this large folds whatever the width.
- Twist spread down the upper arm: no change (the sliver comes from the arm's swing, not its twist).
- Shared armpit cut (`SHOULDER_SPLIT` 0.5 to 0.75 under the arm): the upper arm stretches past x2 (the Patch 5 wedge).
- More triangles at the armpit: a bigger fin.

## Fix

Patch 9 moved the folded points up to the armpit in the converter. The sliver went, but the arm triangles tied to
those points reshaped the upper arm (player: "arm shape changed"). Patch 10 restores the mesh (the converter's move
is now opt-in, `MOVE_ARMPIT=1`) and fixes the bake instead: under the shoulder, the torso's side of the cut follows
the arm only within `pose::ARMPIT_KEEP` (12 cm) of the pivot. The folded points stay in the chest with the torso,
the arm's skin keeps its own copy, and nothing at rest or walking changes shape. Over the shoulder, where the vest
strap rides on the arm, all of the cut still follows.

## Evidence

| Measure | Alpha 0.1.51 | Patch 10 |
|---|---|---|
| Crawl armpit band, worst stretch (left / right) | x4.77 (worst side) | x3.56 / x3.62 |
| Prone armpit band, worst stretch | x3.72 | x3.21 |
| Upper arm worst stretch (crawl / walk) | under x2 | x1.81 / x1.67 |
| Mesh | | unchanged (byte for byte) |

Tests: `only_the_shoulder_follows_the_arm` (new), `upper_arms_keep_their_shape` armpit limits tightened (prone 3.8
to 3.5, crawl 5.6 to 4.0; with the fix off it fails at x3.72 and x4.77), `cut_vertices_stay_together_so_no_seam_opens`
lets go only the folded points (at most two per arm, inside the chest). Close-ups: `scripts/anim_sheet.py` with
`FOCUS=x,y,z,r` and `STRETCH=2` (magenta: drawn out over twice its standing length).

## Next action

Player verdict on Patch 10: armpit still clean crawling and prone, arms back to their old shape walking. Then
AN-06.
