# AN-09: the rifle arm out of the vest

- **ID:** AN-09 (filed as "AN-06" in AN-04, AN-07 and AN-08; renumbered, `animation-codex.md` uses AN-06 for LOD)
- **Revision:** v1.0
- **Status:** shipped (Patch: Animations 11), in-game verdict pending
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

## Fix

`examples/arm_mesh_clip solve`: per carry, the least change to the rifle arm (shoulder, elbow, reach, abduct) and the
rifle's pitch and turn in the hand that brings the arm out of the torso mesh, with the hold the tests and the audit
require as a hard limit: stock within the shoulder pocket's room less 1 cm, left hand within 2.5 cm of the handguard
after `grip` (audit limit 3 cm), over 16 phases of each pose using the carry. Applied to pose.rs and common.wgsl (and
the drop keys regenerated).

Limit: the hand has no wrist joint (the rifle is fixed to the forearm), so the elbow cannot swing out round a fixed
grip without turning the rifle. Standing and sprinting keep 1 to 1.8 cm against the vest's pouches.

## Evidence (rifle arm into the torso mesh, deepest over the cycle)

| Pose | Alpha 0.1.53 | AN-09 |
|---|---|---|
| Stand | 3.3 cm | 1.0 cm |
| Sprint | 3.3 cm | 1.8 cm |
| Run | 1.8 cm | 0.8 cm |
| Walk / Crouch / Reload | 1.8 / 1.6 / 1.6 cm | 0 |
| Left hand off the handguard (worst, audit) | | 2.5 cm (limit 3) |

Test: `the_rifle_arm_stays_out_of_the_vest` (arms.rs). Tools: `examples/arm_mesh_clip` (report and `solve`),
`examples/arm_clip`, `carry_ik` now starts from the shipped
table (`FRESH=1` for a full search) and penalises depth.

## Next action

Player verdict. A wrist joint for the rifle hand would let the standing and sprinting holds clear fully (a rig change).
