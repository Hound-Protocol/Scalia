# AN-08: no sliver under a raised arm

- **ID:** AN-08
- **Revision:** v1.0
- **Status:** shipped (Patch: Animations 9), in-game verdict pending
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

In the converter, upper-arm points that end up inside the chest (more than `CHEST_IN` 6 cm in from the shoulder line,
more than `ARMPIT_DROP` 5 cm below it) are moved up to the armpit's apex. Hidden at rest, so standing looks the same;
the arm's cut now runs round the shoulder within 10.5 cm under the arm (15 cm over it, where the vest strap rides).

## Evidence

| Measure | Alpha 0.1.51 | AN-08 |
|---|---|---|
| Arm cut, farthest from the pivot under the arm | 24.7 / 25.1 cm | 10.5 cm |
| Crawl armpit band, worst stretch / longest edge | x4.77 / 37.5 cm | x3.62 / 26.1 cm |
| Prone armpit band, worst stretch | x3.72 | x3.21 |
| Inside-out armpit triangles over a crawl cycle | ~800 | ~620 |
| Upper arm worst stretch (crawl / walk) | under x2 | x1.80 / x1.67 |

Tests: `the_arms_cut_runs_round_the_shoulder` (new; fails on the old mesh at 24.7 cm), `upper_arms_keep_their_shape`
armpit band limits tightened (prone 3.8 to 3.5, crawl 5.6 to 4.0). Close-ups: `scripts/anim_sheet.py` with
`FOCUS=x,y,z,r` and `STRETCH=2` (magenta: drawn out over twice its standing length).

Watch: walking, a small dark wedge now shows on the inside of the arm seen from the front at chest height.

## Next action

Player verdict on the crawl and prone arms, and a look at walking arms. Then AN-06.
