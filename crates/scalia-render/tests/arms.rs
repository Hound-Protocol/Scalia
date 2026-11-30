//! Arms clear of the body (Patch: Animations 2): the support arm never sinks into the torso in an upright pose
//! (`pose::clear_arms` swings it out), and the rifle arm, tied to the stock in the shoulder, is no worse than its
//! braced carry (forearm against the vest).
use scalia_render::contact::contact_stats;
use scalia_render::pose::Pose;

#[test]
fn the_support_arm_stays_out_of_the_torso() {
    for pose in [Pose::Stand, Pose::Walk, Pose::Run, Pose::Sprint, Pose::Crouch, Pose::CrouchWalk, Pose::StandAim, Pose::CrouchAim, Pose::Reload] {
        for dir in [0.0, std::f32::consts::FRAC_PI_2, std::f32::consts::PI] {
            let s = contact_stats(pose, dir, 16);
            assert!(s.arm_side[0] < 0.015, "{pose:?} dir {dir:.2}: the support arm sinks {:.3} m into the torso", s.arm_side[0]);
            assert!(s.arm_side[1] < 0.045, "{pose:?} dir {dir:.2}: the rifle arm sinks {:.3} m into the torso", s.arm_side[1]);
        }
    }
}

/// Worst edge stretch (posed length over rest length) over a pose's cycle: of the arm triangles (`arm`) or of the
/// torso triangles blended toward an arm (the armpit band).
fn shoulder_stretch(pose: scalia_render::pose::Pose, arm_side: bool) -> f32 {
    use glam::Vec3;
    use scalia_render::mesh::{figure, part_of, Part};
    use scalia_render::pose::{params, pose_mesh_vertex, seam_of};
    let fig = figure();
    let arm = |p: Part| matches!(p, Part::LeftArm | Part::RightArm);
    let pick = |c: f32| if arm_side { arm(part_of(c)) } else { part_of(c) == Part::Torso && seam_of(c).is_some_and(|(o, _)| arm(o)) };
    let mut worst = 0.0f32;
    for k in 0..16 {
        let pp = params(pose, k as f32 / 16.0);
        for t in fig.vertices.chunks(3).filter(|t| t.iter().any(|v| pick(v.color))) {
            for i in 0..3 {
                let (a, b) = (&t[i], &t[(i + 1) % 3]);
                let r = Vec3::from(a.pos).distance(Vec3::from(b.pos));
                if r < 0.01 {
                    continue;
                }
                let s = pose_mesh_vertex(Vec3::from(a.pos), a.color, &pp).distance(pose_mesh_vertex(Vec3::from(b.pos), b.color, &pp));
                worst = worst.max(s / r);
            }
        }
    }
    worst
}

/// The upper arm keeps its shape (Patch: Animations 5): no arm triangle is drawn out into a wedge, even with the arm
/// swung overhead in the crawl (it was x5 there); the armpit band of torso beside it stays within 5% of before
/// (the crawl's body roll, Patch: Animations 5, and its lifted reach, AN-04, open it a little more). AN-08: with the
/// armpit no longer folded into the chest, prone and crawling it opens far less (crawl x5.5 to x3.6).
#[test]
fn upper_arms_keep_their_shape() {
    use scalia_render::pose::Pose;
    let mut over = Vec::new();
    for (pose, band) in [(Pose::Walk, 2.3), (Pose::Run, 2.3), (Pose::StandAim, 2.7), (Pose::Prone, 3.5), (Pose::Crawl, 4.0)] {
        let (a, t) = (shoulder_stretch(pose, true), shoulder_stretch(pose, false));
        if a > 2.0 {
            over.push(format!("{pose:?}: upper arm stretched x{a:.2} > x2.0"));
        }
        if t > band {
            over.push(format!("{pose:?}: armpit band stretched x{t:.2} > x{band}"));
        }
    }
    assert!(over.is_empty(), "{over:?}");
}

/// AN-08: under the shoulder, only torso skin round the joint follows the arm (within `ARMPIT_KEEP` of the pivot, and its band).
/// Swinging the model's T-posed arms down had folded two armpit points per arm 21 cm into the chest, on the cut; the
/// torso there followed a raised arm (prone, crawling) about half a metre and drew a sliver under the arm. Moving those
/// points in the mesh instead was tried and rejected in game: it reshaped the upper arm.
#[test]
fn only_the_shoulder_follows_the_arm() {
    use glam::Vec3;
    use scalia_render::mesh::{figure, part_of, Part};
    use scalia_render::pose::{seam_of, ARMPIT_KEEP, SEAM_REACH, SHOULDER_X, SHOULDER_Z};
    let fig = figure();
    for (arm, x) in [(Part::LeftArm, -SHOULDER_X), (Part::RightArm, SHOULDER_X)] {
        let pivot = Vec3::new(x, 0.0, SHOULDER_Z);
        let far = fig
            .vertices
            .iter()
            .filter(|v| part_of(v.color) == Part::Torso && v.pos[2] < SHOULDER_Z && seam_of(v.color).is_some_and(|(o, _)| o == arm))
            .map(|v| Vec3::from(v.pos).distance(pivot))
            .fold(0.0f32, f32::max);
        assert!(far > 0.0 && far < ARMPIT_KEEP + SEAM_REACH[5], "{arm:?}: torso skin {far:.3} m from the shoulder follows the arm");
    }
}

/// AN-09 (player: "the rifle forearm sits in the vest", standing and running): the rifle arm against the torso's own
/// triangles, as drawn. Standing it sank 3.3 cm and now 1.6. The hand has no wrist of its own (the rifle is fixed to the
/// forearm), so with the rifle held as before (its turn in the hand turns the chest, and the left hand must keep its
/// grip without bending further, `the_support_arm_keeps_its_hold`) the other carries cannot move: these are their
/// depths, held so they get no worse. A wrist joint for the rifle hand would clear them.
#[test]
fn the_rifle_arm_stays_out_of_the_vest() {
    use glam::Vec3;
    use scalia_render::contact::TorsoMesh;
    use scalia_render::mesh::{figure, part_of, Part};
    use scalia_render::pose::{params, pose_mesh_vertex, unpose_upper, Pose, SHOULDER_X, SHOULDER_Z};
    let torso = TorsoMesh::new();
    let pts: Vec<(Vec3, f32)> = figure()
        .vertices
        .iter()
        .filter(|v| matches!(part_of(v.color), Part::RightArm | Part::RightForearm))
        .map(|v| (Vec3::from(v.pos), v.color))
        .filter(|(at, _)| at.distance(Vec3::new(SHOULDER_X, 0.0, SHOULDER_Z)) > 0.16 && torso.depth(*at) == 0.0)
        .collect();
    let mut over = Vec::new();
    for (pose, most) in [(Pose::Stand, 0.017), (Pose::Sprint, 0.034), (Pose::Walk, 0.019), (Pose::Run, 0.019), (Pose::Crouch, 0.017), (Pose::Reload, 0.017)] {
        for k in 0..8 {
            let p = params(pose, k as f32 / 8.0);
            let deepest = pts.iter().map(|(v, c)| torso.depth(unpose_upper(pose_mesh_vertex(*v, *c, &p), &p))).fold(0.0f32, f32::max);
            if deepest > most {
                over.push(format!("{pose:?} {k}/8: {:.1} cm", deepest * 100.0));
            }
        }
    }
    assert!(over.is_empty(), "the rifle arm sinks into the vest: {over:?}");
}

/// AN-09: the support arm keeps its hold as drawn (after `grip`): `grip` bends it no further from the carry to reach the
/// handguard, and it sinks no deeper into the torso mesh, than in Alpha 0.1.53. Patch: Animations 11 moved the rifle
/// and turned it in the hand; standing, `grip` then bent the left arm 0.86 rad (0.32 before) and sank it 4.5 cm into the
/// torso (1.2): the arm looked broken in two.
#[test]
fn the_support_arm_keeps_its_hold() {
    use glam::Vec3;
    use scalia_render::contact::TorsoMesh;
    use scalia_render::mesh::{figure, part_of, Part};
    use scalia_render::pose::{grip, params, pose_mesh_vertex, two_handed, unpose_upper, Pose, SHOULDER_X, SHOULDER_Z};
    let torso = TorsoMesh::new();
    let left: Vec<(Vec3, f32)> = figure()
        .vertices
        .iter()
        .filter(|v| matches!(part_of(v.color), Part::LeftArm | Part::LeftForearm))
        .map(|v| (Vec3::from(v.pos), v.color))
        .filter(|(at, _)| at.distance(Vec3::new(-SHOULDER_X, 0.0, SHOULDER_Z)) > 0.16 && torso.depth(*at) == 0.0)
        .collect();
    // (pose, most bend in rad, deepest in m): Alpha 0.1.53 with a little room.
    for (pose, most_bend, most_deep) in [(Pose::Stand, 0.4, 0.016), (Pose::Walk, 0.62, 0.036), (Pose::Run, 1.0, 0.036), (Pose::Sprint, 1.2, 0.054), (Pose::Crouch, 0.18, 0.031)] {
        for k in 0..8 {
            let q = params(pose, k as f32 / 8.0);
            let g = grip(&q, two_handed(pose));
            let bend = (g.shoulder[0] - q.shoulder[0]).abs() + (g.elbow[0] - q.elbow[0]).abs() + (g.reach[0] - q.reach[0]).abs() + (g.abduct[0] - q.abduct[0]).abs();
            let deep = left.iter().map(|(v, c)| torso.depth(unpose_upper(pose_mesh_vertex(*v, *c, &g), &g))).fold(0.0f32, f32::max);
            assert!(bend <= most_bend, "{pose:?} {k}/8: grip bends the left arm {bend:.2} rad");
            assert!(deep <= most_deep, "{pose:?} {k}/8: the left arm sinks {:.1} cm into the torso", deep * 100.0);
        }
    }
}
