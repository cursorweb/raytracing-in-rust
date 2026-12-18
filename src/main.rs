use std::time::Instant;

use clap::Parser;

use rustx::{
    config::{Args, IMAGE_HEIGHT, IMAGE_WIDTH},
    hittable::print_scene_stats,
    render::renderer::render,
};

mod scene;

use scene::create_scene;

fn main() {
    let args = Args::parse();

    let scene_start = Instant::now();
    let (world, cam) = create_scene();

    if args.stats {
        println!("Scene build: {}ms", scene_start.elapsed().as_millis());
        print_scene_stats(&world, IMAGE_WIDTH, IMAGE_HEIGHT, args.samples);
    }

    let world = world.to_bvh();

    // Render to image.png
    let start = Instant::now();
    let image = render(
        &world,
        &cam,
        IMAGE_WIDTH,
        IMAGE_HEIGHT,
        args.samples,
        args.maxdepth,
    );

    image.save(&args.out).unwrap();
    let end = Instant::now().duration_since(start);
    println!("Time taken: {}s", (end.as_micros() / 1000) as f64 / 1000.0);
}
