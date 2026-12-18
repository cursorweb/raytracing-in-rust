use std::sync::Arc;

use crate::{Ray, hittable::Hittable, math::utils};

use super::{GeometryStats, HitRecord, aabb::Aabb};

pub struct BvhNode {
    left: Arc<dyn Hittable>,
    right: Arc<dyn Hittable>,
    bbox: Aabb,
}

impl BvhNode {
    pub fn new(objects: &mut [Arc<dyn Hittable>]) -> Self {
        let (left, right) = if objects.len() == 1 {
            (objects[0].clone(), objects[0].clone())
        } else if objects.len() == 2 {
            (objects[0].clone(), objects[1].clone())
        } else {
            let axis = utils::random_int_range(0, 2);
            objects.sort_by(|a, b| {
                a.bounding_box()
                    .axis_min(axis)
                    .total_cmp(&b.bounding_box().axis_min(axis))
            });

            let mid = objects.len() / 2;
            let (lo, hi) = objects.split_at_mut(mid);
            let left: Arc<dyn Hittable> = Arc::new(BvhNode::new(lo));
            let right: Arc<dyn Hittable> = Arc::new(BvhNode::new(hi));
            (left, right)
        };

        Self {
            left: left.clone(),
            right: right.clone(),
            bbox: Aabb::from_bbox(left.bounding_box(), right.bounding_box()),
        }
    }
}

impl Hittable for BvhNode {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        if !self.bbox.hit(ray, t_min, t_max) {
            return None;
        }

        let hit_left = self.left.hit(ray, t_min, t_max);
        let t_limit = hit_left.as_ref().map_or(t_max, |h| h.t);
        let hit_right = self.right.hit(ray, t_min, t_limit);

        hit_right.or(hit_left) // right is closer if it hit
    }

    fn bounding_box(&self) -> Aabb {
        self.bbox
    }

    fn geometry_stats(&self) -> GeometryStats {
        todo!()
    }
}
