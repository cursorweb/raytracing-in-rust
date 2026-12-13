//! A small CPU path tracer written in Rust.
//!
//! The crate is split into a few focused modules:
//!
//! - [`math`]: vectors, rays, colors and small numeric helpers.
//! - [`hittable`]: geometry that a ray can intersect (spheres, triangles, meshes).
//! - [`material`]: surface scattering models.
//! - [`render`]: the camera, scene setup and the render loop.
//! - [`stl_util`]: loading and transforming STL models.
//! - [`config`]: compile-time defaults and command line arguments.

pub mod config;
pub mod hittable;
pub mod material;
pub mod math;
pub mod render;
pub mod stl_util;

pub use math::color::Color;
pub use math::ray::Ray;
pub use math::vec3::{Point3, Vec3};
