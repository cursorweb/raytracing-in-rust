use crate::{Point3, Ray};

/// Bounding box. Note that invariants `ax_min <= ax_max` must hold.
#[derive(Clone, Copy)]
pub struct Aabb {
    min: Point3,
    max: Point3,
}

impl Default for Aabb {
    fn default() -> Self {
        Self {
            min: Point3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
            max: Point3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
        }
    }
}

impl Aabb {
    pub fn new(min: Point3, max: Point3) -> Self {
        Self { min, max }
    }

    pub fn from_bbox(mut a: Aabb, b: Aabb) -> Self {
        a.merge(b);
        a
    }

    pub fn axis_min(&self, axis: usize) -> f64 {
        [self.min.x(), self.min.y(), self.min.z()][axis]
    }

    pub fn merge(&mut self, b: Aabb) {
        self.min = Point3::new(
            self.min.x().min(b.min.x()),
            self.min.y().min(b.min.y()),
            self.min.z().min(b.min.z()),
        );
        self.max = Point3::new(
            self.max.x().max(b.max.x()),
            self.max.y().max(b.max.y()),
            self.max.z().max(b.max.z()),
        );
    }

    /// We know that a ray is P(t) = Q + tD
    /// We want to check if hit on all the planes of the axis (since Aabb is axis-aligned)
    /// For example, hit on plane x = x0 (another plane is x = x1), satisfies x0 = Qx + t0Dx, t0 = (x0 - Qx) / Dx
    ///
    /// If Dx = 0, that's okay: Both t0 and t1 will be +inf or -inf
    /// If x0 - Qx is also 0, then that means its "grazing" the edge of the box: is the bounding box inclusive or exclusive?
    /// Either way, touching a few pixels
    pub fn hit(&self, r: &Ray, mut t_min: f64, mut t_max: f64) -> bool {
        let ray_orig = [r.origin().x(), r.origin().y(), r.origin().z()];
        let ray_dir = [r.direction().x(), r.direction().y(), r.direction().z()];
        let b_min = [self.min.x(), self.min.y(), self.min.z()];
        let b_max = [self.max.x(), self.max.y(), self.max.z()];

        for axis in 0..3 {
            // axis_d inverse
            let adinv = 1.0 / ray_dir[axis];

            // x0 = b_min, origin = Q
            let t0 = (b_min[axis] - ray_orig[axis]) * adinv;
            let t1 = (b_max[axis] - ray_orig[axis]) * adinv;

            /*
            TODO: consider replace with
            let (t0, t1) = ((b_min[axis] - ray_orig[axis]) * adinv, (b_max[axis] - ray_orig[axis]) * adinv);
            let (t_enter, t_exit) = if t0 < t1 { (t0, t1) } else { (t1, t0) };

            t_min = t_min.max(t_enter);
            t_max = t_max.min(t_exit);
            if t_max <= t_min {
                return false;
            }
            */

            if t0 < t1 {
                if t0 > t_min {
                    t_min = t0;
                }
                if t1 < t_max {
                    t_max = t1;
                }
            } else {
                if t1 > t_min {
                    t_min = t1;
                }
                if t0 < t_max {
                    t_max = t0;
                }
            }

            if t_max <= t_min {
                return false;
            }
        }

        true
    }
}
