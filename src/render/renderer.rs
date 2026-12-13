//! The render loop and per-ray color computation.

use image::{Rgb, RgbImage};
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;

use crate::hittable::Hittable;
use crate::math::color::{self, Color};
use crate::math::ray::Ray;
use crate::math::utils;
use crate::math::vec3;
use crate::render::camera::Camera;

/// Trace a single ray and return the color it accumulates.
pub fn ray_color(r: &Ray, world: &dyn Hittable, depth: i32) -> Color {
    // If we've exceeded the ray bounce limit, no more light is gathered
    if depth <= 0 {
        return Color::new(0.0, 0.0, 0.0);
    }

    if let Some(hit_rec) = world.hit(r, 0.001, utils::INFINITY) {
        if let Some(scatter_rec) = hit_rec.mat.as_ref().unwrap().scatter(r, &hit_rec) {
            return scatter_rec.attenuation * ray_color(&scatter_rec.scattered, world, depth - 1);
        }
        return Color::new(0.0, 0.0, 0.0);
    }

    let unit_direction = vec3::unit_vector(r.direction());
    let t = 0.5 * (unit_direction.y() + 1.0);
    (1.0 - t) * Color::new(0.8, 0.8, 1.0) + t * Color::new(0.5, 0.7, 1.0)
}

/// Render `world` from `cam` into an in-memory RGB image.
pub fn render(
    world: &dyn Hittable,
    cam: &Camera,
    width: i32,
    height: i32,
    samples: i32,
    max_depth: i32,
) -> RgbImage {
    let bar = ProgressBar::new(height as u64);
    bar.set_style(
        ProgressStyle::with_template(
            "[{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})",
        )
        .unwrap()
        .progress_chars("##-"),
    );

    let mut image = RgbImage::new(width as u32, height as u32);

    for y in (0..height).rev() {
        let pixel_colors: Vec<_> = (0..width)
            .into_par_iter()
            .map(|x| {
                let mut pixel_color = Color::new(0.0, 0.0, 0.0);
                for _ in 0..samples {
                    let u = (x as f64 + utils::random_double()) / (width - 1) as f64;
                    let v = (y as f64 + utils::random_double()) / (height - 1) as f64;
                    let r = cam.get_ray(u, v);
                    pixel_color += ray_color(&r, world, max_depth);
                }
                (x, pixel_color)
            })
            .collect();

        for (x, pixel_color) in pixel_colors {
            image.put_pixel(
                x as u32,
                (height - y - 1) as u32,
                Rgb(color::color_to_array(pixel_color, samples)),
            );
        }

        bar.inc(1);
    }

    bar.finish();
    image
}
