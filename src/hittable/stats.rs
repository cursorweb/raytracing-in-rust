use crate::hittable::{Hittable, HittableList};

pub fn print_scene_stats(world: &HittableList, width: i32, height: i32, samples: i32) {
    let stats = world.geometry_stats();
    let primary_rays = width as u64 * height as u64 * samples as u64;

    println!("Scene stats:");
    println!("  top-level objects: {}", world.len());
    println!("  total objects: {}", stats.objects);
    println!("  total triangles: {}", stats.triangles);
    println!("  primary rays: {}", primary_rays);
    println!(
        "  estimated memory: {:.2} MiB",
        stats.bytes as f64 / (1024.0 * 1024.0)
    );
}
