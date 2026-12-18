use std::sync::Arc;

use crate::hittable::aabb::Aabb;
use crate::hittable::{BvhNode, HitRecord, Hittable};
use crate::math::ray::Ray;

/// A hittable_list is a collection of objects
#[derive(Default)]
pub struct HittableList {
    objects: Vec<Arc<dyn Hittable>>,
    bbox: Aabb,
}

impl HittableList {
    pub fn new() -> HittableList {
        Default::default()
    }

    pub fn add(&mut self, object: Arc<dyn Hittable>) {
        self.bbox.merge(object.bounding_box());
        self.objects.push(object);
    }

    pub fn to_bvh(mut self) -> BvhNode {
        BvhNode::new(&mut self.objects)
    }

    pub fn len(&self) -> usize {
        self.objects.len()
    }
}

impl Hittable for HittableList {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut temp_rec = None;
        let mut closest_so_far = t_max;

        for object in &self.objects {
            if let Some(rec) = object.hit(ray, t_min, closest_so_far) {
                closest_so_far = rec.t;
                temp_rec = Some(rec);
            }
        }

        temp_rec
    }

    fn bounding_box(&self) -> Aabb {
        self.bbox
    }

    fn geometry_stats(&self) -> crate::hittable::GeometryStats {
        let mut stats = crate::hittable::GeometryStats {
            objects: 0,
            triangles: 0,
            bytes: size_of::<Self>() + self.objects.capacity() * size_of::<Arc<dyn Hittable>>(),
        };
        for object in &self.objects {
            let s = object.geometry_stats();
            stats.objects += s.objects;
            stats.triangles += s.triangles;
            stats.bytes += s.bytes;
        }
        stats
    }
}
