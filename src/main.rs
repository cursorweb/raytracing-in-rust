use std::time::Instant;

use clap::Parser;

use rustx::{
    config::{Args, IMAGE_HEIGHT, IMAGE_WIDTH},
    render::renderer::render,
};

mod scene;

use scene::create_scene;

fn main() {
    let args = Args::parse();

    let (world, cam) = create_scene();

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
