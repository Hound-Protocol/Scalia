# AN-09: the rifle arm out of the vest

- **ID:** AN-09 (filed as "AN-06" in AN-04, AN-07 and AN-08; renumbered, `animation-codex.md` uses AN-06 for LOD)
- **Revision:** v1.0
- **Status:** Patch: Animations 11 (Alpha 0.1.54) rejected in game (left arm broken in two and in the torso, torso
  turned too much); fixed forward in Patch: Animations 12. Verdict on 12 pending
- **Date:** 2026-11-30
- **Owner:** animation lane
- **Base:** main ee76ab3 (Alpha 0.1.53)

## Goal

Player: the rifle-arm forearm sits in the vest, standing still and running or sprinting. Keep the rifle arm out of the
torso without changing the rifle's hold.

## Cause (measured)

The carries were solved by `examples/carry_ik` against a stand-in torso (banded ellipses shrunk to 90%, counting
points), and the contact tests measure with `Body` (ellipses fitted to each 3 cm slice's bounding box, snapped to the
nearest slice), which bulges at the pouches and jumps between slices. Against the torso's own triangles
(`contact::TorsoMesh`, generalised winding number) the right wrist sank 3.3 cm standing (`SafeHang`) and sprinting
(`Collapsed`), 1.8 to 2.0 cm running (`LowReadyFwd`) and walking (`LowReady`), 1.6 cm crouching and reloading.

## Patch 11 (rejected)

`arm_mesh_clip solve` re-solved four carries for the rifle arm, the rifle's pitch and its turn in the hand, holding
the stock and the left hand's reach to the handguard. It cleared walk, crouch, reload and run and halved standing and
sprinting, but the solver raised the rifle's turn in the hand (walk 0.74 to 0.89) and moved the handguard: several
poses turn the chest by that turn (`p.twist = -p.rifle_yaw`), and standing `grip` then bent the left arm 0.86 rad
(0.32 before) and sank it 4.5 cm into the torso (1.2). The checks measured the left hand on the handguard, not the
arm that reaches it.

## Fix (Patch 12)

The solver now leaves the rifle's turn alone, measures the arms as drawn (after `grip`), and lets the left arm bend no
further and sink no deeper than before. Within that, only the standing carry (`SafeHang`) can move (3.3 to 1.6 cm);
the others stay as in 0.1.53. The rifle hand has no wrist joint, so the elbow cannot swing out round a fixed grip
without turning the rifle: a wrist joint is what would clear the rest.

## Evidence (rifle arm into the torso mesh, deepest over the cycle)

| Pose | 0.1.53 | 0.1.54 (rejected) | Patch 12 |
|---|---|---|---|
| Stand | 3.3 cm | 1.0 cm | 1.6 cm |
| Sprint | 3.3 cm | 1.8 cm | 3.3 cm |
| Run / Walk / Crouch | 1.8 / 1.8 / 1.6 cm | 0.8 / 0 / 0 | as 0.1.53 |
| Left arm standing: grip bend, in torso | 0.32 rad, 1.2 cm | 0.86 rad, 4.5 cm | 0.37 rad, 1.5 cm |

Tests: `the_rifle_arm_stays_out_of_the_vest` (depths held), `the_support_arm_keeps_its_hold` (new; fails on 0.1.54).
Tools: `examples/arm_mesh_clip` (report, `solve`), `examples/left_hold`, `examples/arm_clip`; `contact::TorsoMesh`.

Found on the way: the left (support) arm itself sits 3 to 5 cm in the torso walking, running and sprinting, in
0.1.53 too (`left_hold`).

## Next action

Player verdict on Patch 12. Then decide: a wrist joint for the rifle hand (rig change in pose.rs and common.wgsl)
to clear the rifle arm, and the left arm's own clipping.
