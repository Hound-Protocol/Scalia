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

/// AN-08: each upper arm's cut from the torso runs round the shoulder joint, within 12 cm of its pivot. The converter
/// had folded the T-pose armpit 21 cm down into the chest (`scripts/glb_figure.py` ARMPIT_DROP); raised overhead
/// (prone, crawling) the arm hurled those points about half a metre and drew the torso into a sliver under the arm.
#[test]
fn the_arms_cut_runs_round_the_shoulder() {
    use glam::Vec3;
    use scalia_render::mesh::{figure, part_of, Part};
    use scalia_render::pose::{SHOULDER_X, SHOULDER_Z};
    let fig = figure();
    for (arm, x) in [(Part::LeftArm, -SHOULDER_X), (Part::RightArm, SHOULDER_X)] {
        let at = |q: Part| -> Vec<Vec3> { fig.vertices.iter().filter(|v| part_of(v.color) == q).map(|v| Vec3::from(v.pos)).collect() };
        let (a, t) = (at(arm), at(Part::Torso));
        let pivot = Vec3::new(x, 0.0, SHOULDER_Z);
        let cut: Vec<Vec3> = a.iter().filter(|p| t.iter().any(|q| q.distance(**p) < 1e-4)).copied().collect();
        let far = |below: bool| cut.iter().filter(|p| !below || p.z < SHOULDER_Z).map(|p| p.distance(pivot)).fold(0.0f32, f32::max);
        // Under the shoulder (the armpit) within 12 cm; over it the plate carrier's strap rides on the arm, to 16.
        assert!(!cut.is_empty() && far(true) < 0.12, "{arm:?}: the cut reaches {:.3} m from the shoulder under the arm", far(true));
        assert!(far(false) < 0.16, "{arm:?}: the cut reaches {:.3} m from the shoulder", far(false));
    }
}
