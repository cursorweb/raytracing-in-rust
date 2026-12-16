use std::sync::Arc;

use crate::hittable::bvh_node::Aabb;
use crate::material::Material;
use crate::math::ray::Ray;
use crate::math::vec3::{self, Point3, Vec3};

pub struct GeometryStats {
    pub objects: usize,
    pub triangles: usize,
    pub bytes: usize,
}

/// A hittable is a trait that implements a function to tell you how a ray hit the object (if at all)
pub trait Hittable: Send + Sync {
    /// t_min and t_max: valid hit interval. Below t_min, too close to ray origin, probably self-intersection
    /// Outside t_max, it means some earlier object has hit it
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
    fn bounding_box(&self) -> Aabb;

    fn geometry_stats(&self) -> GeometryStats;
}

#[derive(Clone, Default)]
pub struct HitRecord {
    /// Hit point
    pub p: Point3,
    pub normal: Vec3,
    pub mat: Option<Arc<dyn Material>>,
    /// t of ray (ray r = origin + t * dir)
    pub t: f64,
    pub front_face: bool,
}

impl HitRecord {
    pub fn set_face_normal(&mut self, r: &Ray, outward_normal: Vec3) {
        self.front_face = vec3::dot(r.direction(), outward_normal) < 0.0;
        self.normal = if self.front_face {
            outward_normal
        } else {
            -outward_normal
        };
    }
}
