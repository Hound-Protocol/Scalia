//! Which way each boot points through the crawl: `cargo run -q --release -p scalia-render --example crawl_feet`.
//! Per phase and boot: toe direction (heel to toe, unit; +x his right, +y ahead, +z up), the sole's facing (the
//! boot's down, unit) and the boot's lowest sample height (cm).
use glam::Vec3;
use scalia_render::mesh::Part;
use scalia_render::pose::{params_dir, pose_rigid, Pose, HEEL_Y, TOE_Y};

fn main() {
    if std::env::var("LOW").is_ok() {
        let body = scalia_render::contact::Body::new();
        for k in 0..64 {
            let s = body.stats(&params_dir(Pose::Crawl, k as f32 / 64.0, 0.0));
            println!("{k:2}/64 boot {:+.4}", s.boot);
        }
        return;
    }
    println!("phase | left: toe dir / sole faces / low cm | right: ...");
    for k in 0..16 {
        let ph = k as f32 / 16.0;
        let mut p = params_dir(Pose::Crawl, ph, 0.0);
        if let Ok(t) = std::env::var("TOE") {
            let t: f32 = t.parse().unwrap();
            p.toe = [t, t];
        }
        let mut row = format!("{ph:.3} |");
        for (g, part) in [(-1.0f32, Part::LeftFoot), (1.0, Part::RightFoot)] {
            let at = |v: Vec3| pose_rigid(v, part, &p);
            let (heel, toe) = (at(Vec3::new(g * 0.1, HEEL_Y, 0.03)), at(Vec3::new(g * 0.1, TOE_Y, 0.03)));
            let down = (at(Vec3::new(g * 0.1, 0.0, 0.0)) - at(Vec3::new(g * 0.1, 0.0, 0.05))).normalize();
            let d = (toe - heel).normalize();
            let low = [heel, toe, at(Vec3::new(g * 0.1, TOE_Y, 0.0)), at(Vec3::new(g * 0.1, HEEL_Y, 0.0))].iter().map(|v| v.z).fold(f32::MAX, f32::min);
            // Sideways in his own terms: + out to that boot's side.
            row += &format!(" toe {:+.2},{:+.2},{:+.2} sole {:+.2},{:+.2},{:+.2} {:4.1} |", d.x * g, d.y, d.z, down.x * g, down.y, down.z, low * 100.0);
        }
        println!("{row}");
    }
}
