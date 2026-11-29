//! The armpit band (torso triangles seamed to an upper arm) through the crawl: per phase and side, the worst edge
//! stretch, the longest posed edge (cm) and how many of its triangles are turned inside out (facing the other way
//! from the same triangle carried rigidly with the torso): `cargo run -q --release -p scalia-render --example armpit_report [pose id]`.
use glam::Vec3;
use scalia_render::mesh::{figure, part_of, Part};
use scalia_render::pose::{params, pose_mesh_vertex, pose_rigid, seam_of, Pose};

fn main() {
    let id: u32 = std::env::args().nth(1).map_or(32, |s| s.parse().unwrap());
    let fig = figure();
    let side = |c: f32| match seam_of(c) {
        Some((Part::LeftArm, _)) if part_of(c) == Part::Torso => Some(0),
        Some((Part::RightArm, _)) if part_of(c) == Part::Torso => Some(1),
        _ => None,
    };
    println!("phase | left band: stretch, longest cm | right band");
    let mut worst = [(0.0f32, 0.0f32); 2];
    for k in 0..32 {
        let ph = k as f32 / 32.0;
        let pp = params(Pose::from_id(id), ph);
        let mut w = [(0.0f32, 0.0f32); 2];
        let mut flip = [0usize; 2];
        for t in fig.vertices.chunks(3) {
            let Some(s) = t.iter().find_map(|v| side(v.color)) else { continue };
            let rest: Vec<Vec3> = t.iter().map(|v| Vec3::from(v.pos)).collect();
            let posed: Vec<Vec3> = t.iter().map(|v| pose_mesh_vertex(Vec3::from(v.pos), v.color, &pp)).collect();
            if std::env::var("TOP").is_ok() {
                let d = (0..3).map(|i| posed[i].distance(posed[(i + 1) % 3])).fold(0.0f32, f32::max);
                let ratio = (0..3).map(|i| posed[i].distance(posed[(i + 1) % 3]) / rest[i].distance(rest[(i + 1) % 3]).max(0.01)).fold(0.0f32, f32::max);
                if ratio > 3.5 {
                    let c = (rest[0] + rest[1] + rest[2]) / 3.0 - Vec3::new(-0.238, 0.0, 1.40);
                    let ws: Vec<String> = t.iter().map(|v| format!("{:.2}", seam_of(v.color).map_or(0.0, |x| x.1))).collect();
                    eprintln!("phase {k} side {s} x{ratio:.2} long {:.1} cm: palette {} rest from pivot out {:+.3} fwd {:+.3} up {:+.3} w {}", d * 100.0, (t[0].color.floor() as i32).rem_euclid(32), -c.x, c.y, c.z, ws.join(","));
                }
            }
            let rigid: Vec<Vec3> = rest.iter().map(|v| pose_rigid(*v, Part::Torso, &pp)).collect();
            let n = |q: &[Vec3]| (q[1] - q[0]).cross(q[2] - q[0]);
            if n(&posed).dot(n(&rigid)) < 0.0 {
                flip[s] += 1;
                if s == 0 && k == 4 && std::env::var("DETAIL").is_ok() {
                    let c = (rest[0] + rest[1] + rest[2]) / 3.0 - Vec3::new(-0.238, 0.0, 1.40);
                    let ws: Vec<String> = t.iter().map(|v| format!("{:.2}", seam_of(v.color).map_or(0.0, |x| x.1))).collect();
                    let parts: Vec<String> = t.iter().map(|v| format!("{:?}", part_of(v.color))).collect();
                    eprintln!("flip: centre from pivot out {:+.3} fwd {:+.3} up {:+.3} w {} {:?} posed/rest area {:.2}", -c.x, c.y, c.z, ws.join(","), parts, n(&posed).length() / n(&rest).length());
                }
            }
            for i in 0..3 {
                let (a, b) = (&t[i], &t[(i + 1) % 3]);
                let r = Vec3::from(a.pos).distance(Vec3::from(b.pos));
                if r < 0.01 {
                    continue;
                }
                let d = pose_mesh_vertex(Vec3::from(a.pos), a.color, &pp).distance(pose_mesh_vertex(Vec3::from(b.pos), b.color, &pp));
                w[s].0 = w[s].0.max(d / r);
                w[s].1 = w[s].1.max(d);
            }
        }
        for s in 0..2 {
            worst[s].0 = worst[s].0.max(w[s].0);
            worst[s].1 = worst[s].1.max(w[s].1);
        }
        println!("{ph:.3} | x{:4.2} {:4.1} flip {:2} | x{:4.2} {:4.1} flip {:2}", w[0].0, w[0].1 * 100.0, flip[0], w[1].0, w[1].1 * 100.0, flip[1]);
    }
    println!("worst: left x{:.2} {:.1} cm, right x{:.2} {:.1} cm", worst[0].0, worst[0].1 * 100.0, worst[1].0, worst[1].1 * 100.0);
}
