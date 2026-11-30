//! Where the rifle arm sinks into the torso: `cargo run -q --release -p scalia-render --example arm_clip [pose id] [phase]`.
//! The deepest right-arm points (as `Body::stats` counts them): part, rest height, depth (cm), and where on the torso.
use glam::Vec3;
use scalia_render::contact::{Body, SHOULDER_CLEAR};
use scalia_render::mesh::{figure, part_of, Part};
use scalia_render::pose::{params, pose_mesh_vertex, unpose_upper, Pose, SHOULDER_X, SHOULDER_Z};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let pose = Pose::from_id(a.get(1).map_or(0, |s| s.parse().unwrap()));
    let phase: f32 = a.get(2).map_or(0.0, |s| s.parse().unwrap());
    let p = params(pose, phase);
    let body = Body::new();
    let mut hits: Vec<(f32, Part, Vec3, Vec3)> = Vec::new();
    for v in &figure().vertices {
        let part = part_of(v.color);
        if !matches!(part, Part::RightArm | Part::RightForearm) {
            continue;
        }
        let at = Vec3::from(v.pos);
        if body.depth_in_torso(at) > 0.0 || at.distance(Vec3::new(SHOULDER_X, 0.0, SHOULDER_Z)) <= SHOULDER_CLEAR || at.z >= SHOULDER_Z {
            continue;
        }
        let w = unpose_upper(pose_mesh_vertex(at, v.color, &p), &p);
        let d = body.depth_in_torso(w);
        if d > 0.005 {
            hits.push((d, part, at, w));
        }
    }
    hits.sort_by(|a, b| b.0.total_cmp(&a.0));
    hits.dedup_by(|a, b| a.2.distance(b.2) < 1e-4);
    println!("{pose:?}@{phase}: {} right-arm points inside the torso", hits.len());
    for (d, part, at, w) in hits.iter().take(8) {
        println!("  {:4.1} cm {part:?} rest z {:.2} x {:+.2} y {:+.2} -> in torso frame x {:+.2} y {:+.2} z {:.2}", d * 100.0, at.z, at.x, at.y, w.x, w.y, w.z);
    }
    println!("  shoulder {:.2} elbow {:.2} reach {:.2} abduct {:.2} rifle {:.2} twist {:.2}", p.shoulder[1], p.elbow[1], p.reach[1], p.abduct[1], p.rifle, p.twist);
}
