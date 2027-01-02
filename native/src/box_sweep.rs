//! Axis sweep of an AABB against a box in a shared coordinate frame.
//! The caller validates finite ordered bounds, axis and displacement once.
//! Independent of voxels, GPU, and any particular physics library.
#[inline]
pub(crate) fn limit(
    lo: [f64; 3], hi: [f64; 3], obstacle_lo: [f64; 3], obstacle_hi: [f64; 3],
    axis: usize, delta: f64, allowed: f64,
) -> f64 {
    for a in 0..3 {
        if a != axis && (hi[a] <= obstacle_lo[a] || lo[a] >= obstacle_hi[a]) {
            return allowed;
        }
    }
    let min = obstacle_lo[axis];
    let max = obstacle_hi[axis];
    if hi[axis] > min && lo[axis] < max {
        return 0.;
    }
    if delta > 0. && hi[axis] <= min {
        allowed.min((min - hi[axis]).max(0.))
    } else if delta < 0. && lo[axis] >= max {
        allowed.max((max - lo[axis]).min(0.))
    } else {
        allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fractional_box_contact_and_separation() {
        let a = [0., 0., 0.];
        let b = [1., 1., 1.];
        assert_eq!(limit(a,b,[1.25,0.,0.],[1.5,1.,1.],0,2.,2.),0.25);
        assert_eq!(limit(a,b,[-0.5,0.,0.],[-0.25,1.,1.],0,-2.,-2.),-0.25);
        assert_eq!(limit(a,b,[1.25,1.,0.],[1.5,2.,1.],0,2.,2.),2.);
        assert_eq!(limit(a,b,[0.5,0.,0.],[1.5,1.,1.],0,2.,2.),0.);
        assert_eq!(limit(a,b,[1.5,0.,0.],[2.,1.,1.],0,2.,0.25),0.25);
    }
    #[test]
    fn contact_order_is_independent() {
        let a = [0.;3]; let b = [1.;3];
        let boxes = [([1.5,0.,0.],[2.,1.,1.]),([1.25,0.,0.],[1.3,1.,1.]),([1.,1.,0.],[2.,2.,1.])];
        let forward = boxes.iter().fold(2., |v,&(l,h)| limit(a,b,l,h,0,2.,v));
        let reverse = boxes.iter().rev().fold(2., |v,&(l,h)| limit(a,b,l,h,0,2.,v));
        assert_eq!(forward,0.25); assert_eq!(reverse,forward);
    }
}
