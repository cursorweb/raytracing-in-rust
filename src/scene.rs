//! Build the default camera and world for the demo scene.

use std::sync::Arc;

use rustx::config::{ASPECT_RATIO, SHOW_AXES};
use rustx::hittable::{HittableList, Photo, Sphere, add_axes};
use rustx::material::{Dielectric, Lambertian};
use rustx::math::color::Color;
use rustx::math::utils;
use rustx::math::vec3::Point3;
use rustx::render::camera::Camera;
use rustx::stl_util;

pub fn create_scene() -> (HittableList, Camera) {
    fastrand::seed(67);
    let cam = create_camera();
    let mut world = HittableList::new();

    let water_mat = Arc::new(Dielectric::new(1.33, Color::new(0.6, 0.8, 1.0)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        water_mat,
    )));

    let sand_mat = Arc::new(Lambertian::new(Color::new(1.0, 1.0, 0.5)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -99.0, 0.0),
        100.0,
        sand_mat,
    )));

    world.add(Box::new(Photo::new(
        "stl_folder/cs128h.png",
        Point3::new(0.0, 6.0, 6.4),
        12.800,
        1.700,
        cam.u(),
        cam.v(),
        Arc::new(Lambertian::new(Color::new(0.0, 0.0, 0.0))),
    )));

    let dragon = stl_util::models::dragon(Point3::new(0.0, 1.0, 0.0));
    world.add(dragon);

    let whale = stl_util::models::whale(Point3::new(15.0, 3.0, -3.0));
    world.add(whale);

    for a in -11..11 {
        for b in -11..11 {
            let choose = utils::random_double();
            let center = Point3::new(
                a as f64 + 0.9 * utils::random_double(),
                0.2,
                b as f64 + 0.9 * utils::random_double(),
            );

            if (center - Point3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose < 0.8 {
                    let grass = stl_util::models::grass(center);
                    world.add(grass);
                } else if choose < 0.99 {
                    let rock = stl_util::models::rock(center);
                    world.add(rock);
                } else {
                    let tree = stl_util::models::tree(center);
                    world.add(tree);
                }
            }
        }
    }

    if SHOW_AXES {
        add_axes(&mut world, 0.2, 5.0);
    }

    (world, cam)
}

fn create_camera() -> Camera {
    let lookfrom = Point3::new(15.0 * 3.0, 3.0, 3.0 * 3.0);
    let lookat = Point3::new(0.0, 0.0, 0.0);
    let vup = Point3::new(0.0, 1.0, 0.0);
    let dist_to_focus = 30.0;
    let aperture = 0.1;

    Camera::new(
        lookfrom,
        lookat,
        vup,
        20.0,
        ASPECT_RATIO,
        aperture,
        dist_to_focus,
    )
}
