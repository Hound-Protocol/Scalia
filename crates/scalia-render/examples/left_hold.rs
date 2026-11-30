//! The support (left) arm as drawn, per pose: how far `grip` bends it from the carry to reach the handguard (rad,
//! summed over its joints), how far its elbow is from where the carry puts it (cm), and how deep it sinks into the
//! torso mesh (cm): `cargo run -q --release -p scalia-render --example left_hold`.
use glam::Vec3;
use scalia_render::contact::TorsoMesh;
use scalia_render::mesh::{figure, part_of, Part};
use scalia_render::pose::{elbow, grip, params, pose_mesh_vertex, two_handed, unpose_upper, Pose, Side, SHOULDER_X, SHOULDER_Z};

fn main() {
    let torso = TorsoMesh::new();
    let left: Vec<(Vec3, f32)> = figure()
        .vertices
        .iter()
        .filter(|v| matches!(part_of(v.color), Part::LeftArm | Part::LeftForearm))
        .map(|v| (Vec3::from(v.pos), v.color))
        .filter(|(at, _)| at.distance(Vec3::new(-SHOULDER_X, 0.0, SHOULDER_Z)) > 0.16 && torso.depth(*at) == 0.0)
        .collect();
    for pose in [Pose::Stand, Pose::Walk, Pose::Run, Pose::Sprint, Pose::Crouch, Pose::Reload] {
        let (mut bend, mut moved, mut deep) = (0.0f32, 0.0f32, 0.0f32);
        for k in 0..16 {
            let q = params(pose, k as f32 / 16.0);
            let g = grip(&q, two_handed(pose));
            bend = bend.max((g.shoulder[0] - q.shoulder[0]).abs() + (g.elbow[0] - q.elbow[0]).abs() + (g.reach[0] - q.reach[0]).abs() + (g.abduct[0] - q.abduct[0]).abs());
            moved = moved.max(elbow(&g, Side::Left).distance(elbow(&q, Side::Left)));
            deep = deep.max(left.iter().map(|(v, c)| torso.depth(unpose_upper(pose_mesh_vertex(*v, *c, &g), &g))).fold(0.0f32, f32::max));
        }
        println!("{pose:?}: grip bends the left arm {bend:.2} rad, elbow moved {:.1} cm, in torso {:.1} cm, chest twist {:.2}", moved * 100.0, deep * 100.0, params(pose, 0.0).twist);
    }
}
