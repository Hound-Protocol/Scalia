//! AN-09: how far the rifle arm sinks into the torso as drawn, against the torso mesh itself (not the fitted
//! ellipses): `cargo run -q --release -p scalia-render --example arm_mesh_clip`. A rifle-arm point is inside when the
//! torso's triangles wind round it (generalised winding number over 0.5); its depth is the distance to the nearest
//! torso triangle. Per pose: the deepest point over its cycle, which part, and how many points are in. With `solve`:
//! for each carry, the least change to the rifle arm (shoulder, elbow, reach, abduct, and the rifle's pitch and turn in
//! the hand; its turn stays) that keeps it within 3 mm in the poses that use it, as drawn (after `grip`), with the
//! rifle held as the tests require and the left arm bent no more and sunk no deeper than before.
use glam::Vec3;
use scalia_render::contact::TorsoMesh as Torso;
use scalia_render::mesh::{figure, part_of, Part};
use scalia_render::pose::{grip, hand, held, two_handed, Side, params, pose_mesh_vertex, unpose_upper, Pose, PoseParams, RIFLE_GUARD, SHOULDER_X, SHOULDER_Z};

fn main() {
    let torso = Torso::new();
    let f = figure();
    // Rifle-arm points clear of the torso at rest, away from the shoulder (which turns into the torso, hidden by the seam).
    let pts: Vec<(Vec3, f32, Part)> = f
        .vertices
        .iter()
        .filter(|v| matches!(part_of(v.color), Part::RightArm | Part::RightForearm))
        .map(|v| (Vec3::from(v.pos), v.color, part_of(v.color)))
        .filter(|(at, _, _)| at.distance(Vec3::new(SHOULDER_X, 0.0, SHOULDER_Z)) > 0.16 && torso.depth(*at) == 0.0)
        .collect();
    let left: Vec<(Vec3, f32)> = f
        .vertices
        .iter()
        .filter(|v| matches!(part_of(v.color), Part::LeftArm | Part::LeftForearm))
        .map(|v| (Vec3::from(v.pos), v.color))
        .filter(|(at, _)| at.distance(Vec3::new(-SHOULDER_X, 0.0, SHOULDER_Z)) > 0.16 && torso.depth(*at) == 0.0)
        .collect();
    if std::env::args().nth(1).as_deref() == Some("solve") {
        let sets: [(&str, &[Pose]); 4] = [
            ("SafeHang", &[Pose::Stand]),
            ("LowReady", &[Pose::Walk, Pose::Crouch, Pose::Reload]),
            ("Collapsed", &[Pose::Sprint]),
            ("LowReadyFwd", &[Pose::Run]),
        ];
        let only = std::env::args().nth(2);
        for (name, poses) in sets.into_iter().filter(|(n, _)| only.as_deref().is_none_or(|o| o.split(',').any(|x| x == *n))) {
            let base: Vec<_> = poses.iter().flat_map(|&pose| (0..16).map(move |k| params(pose, k as f32 / 16.0))).collect();
            // The rifle's stock, handguard and muzzle (rest frame), where they are in each base pose.
            let keys = [Vec3::new(0.238, -0.17, 0.887), RIFLE_GUARD, Vec3::new(0.238, 0.654, 0.86)];
            let apply = |p: &PoseParams, d: [f32; 6]| {
                let mut q = *p;
                q.shoulder[1] += d[0];
                q.elbow[1] += d[1];
                q.reach[1] += d[2];
                q.abduct[1] += d[3];
                q.rifle += d[4];
                // The rifle's turn in the hand stays: several poses turn the chest by it (`p.twist = -p.rifle_yaw`), and
                // changing it twisted the torso and pulled the left arm apart re-gripping (Patch 11, rejected).
                let _ = d[5];
                q
            };
            // The hold as the tests require it (pose.rs tests): the stock in the shoulder pocket (4 cm standing, 7.5 on
            // the move), the left hand on the handguard after `grip` (anim_audit: 3 cm; kept to 2.5), the stock 1 cm inside.
            let _ = keys;
            let room = if poses.iter().any(|p| matches!(p, Pose::Walk | Pose::Run | Pose::Sprint)) { 0.075 } else { 0.04 };
            let base_pose: Vec<Pose> = poses.iter().flat_map(|&pose| std::iter::repeat_n(pose, 16)).collect();
            // How far `grip` has to bend the left arm to reach the handguard, and how deep the left arm sits in the torso,
            // as drawn (after `grip`): neither may grow (Patch 11 bent the left arm apart).
            let held_left = |q: &PoseParams, pose: Pose| {
                let g = grip(q, two_handed(pose));
                let bend = (g.shoulder[0] - q.shoulder[0]).abs() + (g.elbow[0] - q.elbow[0]).abs() + (g.reach[0] - q.reach[0]).abs() + (g.abduct[0] - q.abduct[0]).abs();
                let deep = left.iter().map(|(v, c)| torso.depth(unpose_upper(pose_mesh_vertex(*v, *c, &g), &g))).fold(0.0f32, f32::max);
                (g, bend, deep)
            };
            let left0: Vec<(f32, f32)> = base.iter().zip(&base_pose).map(|(p, pose)| { let (_, b, d) = held_left(p, *pose); (b, d) }).collect();
            let moved = |d: [f32; 6]| base.iter().zip(&base_pose).zip(&left0).map(|((p, pose), (b0, d0))| {
                let q = apply(p, d);
                let stock = held(Vec3::new(0.238, -0.171, 0.887), &q).distance(Vec3::new(0.17, 0.12, 1.36));
                let (g, bend, deep) = held_left(&q, *pose);
                let guard = (hand(&g, Side::Left) - held(RIFLE_GUARD, &g)).length();
                (stock - (room - 0.01)).max(0.0) + (guard - 0.025).max(0.0) + 0.1 * (bend - b0 - 0.05).max(0.0) + (deep - d0 - 0.003).max(0.0)
            }).fold(0.0f32, f32::max);
            let clip = |d: [f32; 6]| {
                let (mut worst, mut sum) = (0.0f32, 0.0f32);
                for (p, pose) in base.iter().zip(&base_pose) {
                    let q = grip(&apply(p, d), two_handed(*pose));
                    for (v, c, _) in &pts {
                        let w = unpose_upper(pose_mesh_vertex(*v, *c, &q), &q);
                        let e = torso.depth(w);
                        worst = worst.max(e);
                        sum += e;
                    }
                }
                (worst, sum)
            };
            let cost = |d: [f32; 6]| {
                let (w, s) = clip(d);
                300.0 * (w - 0.003).max(0.0) + 2.0 * s + 5000.0 * moved(d) + d.iter().map(|v| v.abs()).sum::<f32>()
            };
            let before = clip([0.0; 6]).0;
            let mut best = [0.0f32; 6];
            let mut bc = cost(best);
            // Coordinate search with steps halving, then random kicks round the best (joints that must move together
            // stall a coordinate search), searched down again.
            let mut seed: u64 = 0x2545f4914f6cdd1d;
            let mut rnd = || {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                (seed % 100_000) as f32 / 100_000.0 - 0.5
            };
            for round in 0..4 {
            if round > 0 {
                for _ in 0..40 {
                    let c: [f32; 6] = std::array::from_fn(|k| if k == 5 { 0.0 } else { best[k] + rnd() * 0.12 });
                    let s = cost(c);
                    if s < bc {
                        best = c;
                        bc = s;
                    }
                }
            }
            let mut step = 0.08;
            while step > 0.004 {
                let mut better = false;
                for k in 0..5 {
                    for sgn in [1.0, -1.0] {
                        let mut c = best;
                        c[k] += sgn * step;
                        let s = cost(c);
                        if s < bc {
                            best = c;
                            bc = s;
                            better = true;
                        }
                    }
                }
                if !better {
                    step *= 0.5;
                }
            }
            }
            println!("{name}: deepest {:.1} -> {:.1} cm, hold over by {:.1} cm, with shoulder {:+.3} elbow {:+.3} reach {:+.3} abduct {:+.3} rifle {:+.3} turn {:+.3}", before * 100.0, clip(best).0 * 100.0, moved(best) * 100.0, best[0], best[1], best[2], best[3], best[4], best[5]);
        }
        return;
    }
    for pose in [Pose::Stand, Pose::Walk, Pose::Run, Pose::Sprint, Pose::Crouch, Pose::Reload, Pose::StandAim] {
        let (mut worst, mut at, mut part, mut count) = (0.0f32, 0.0f32, Part::RightArm, 0usize);
        for k in 0..8 {
            let p = params(pose, k as f32 / 8.0);
            for (v, c, pt) in &pts {
                let d = torso.depth(unpose_upper(pose_mesh_vertex(*v, *c, &p), &p));
                if d > 0.003 {
                    count += 1;
                }
                if d > worst {
                    (worst, at, part) = (d, k as f32 / 8.0, *pt);
                }
            }
        }
        println!("{pose:?}: deepest {:.1} cm ({part:?} at phase {at:.2}), {count} point-phases over 3 mm", worst * 100.0);
    }
}
