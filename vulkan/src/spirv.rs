//! Reads which resources a compiled shader uses, so that descriptor layouts never have to be written by hand.
use ash::vk;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Slot { pub binding: u32, pub kind: vk::DescriptorType, /** view type a sampler expects */ pub view: vk::ImageViewType }

pub fn slots(w: &[u32]) -> Vec<Slot> {
    let (mut bind, mut types, mut vars) = (HashMap::new(), HashMap::new(), Vec::new());
    let mut i = 5;
    while i < w.len() {
        let (op, n) = (w[i] & 0xffff, (w[i] >> 16) as usize);
        if n == 0 { break }
        let a = &w[i + 1..i + n];
        match op {
            71 if a[1] == 33 => { bind.insert(a[0], a[2]); }
            25 => { types.insert(a[0], (25, a[2], a[4], a[6])); }           // image: dim, arrayed, sampled
            27 => { types.insert(a[0], (27, a[1], 0, 0)); }                 // sampled image
            30 => { types.insert(a[0], (30, 0, 0, 0)); }                    // struct
            32 => { types.insert(a[0], (32, a[2], a[1], 0)); }              // pointer: target, storage class
            59 => vars.push((a[1], a[0], a[2])),
            _ => {}
        }
        i += n;
    }
    let mut out: Vec<Slot> = vars.into_iter().filter_map(|(id, ptr, class)| {
        let binding = *bind.get(&id)?;
        let mut t = *types.get(&types.get(&ptr)?.1)?;
        let sampled = t.0 == 27;
        if sampled { t = *types.get(&t.1)?; }
        let view = match (t.1, t.2) { (2, _) => vk::ImageViewType::TYPE_3D, (_, 1) => vk::ImageViewType::TYPE_2D_ARRAY, _ => vk::ImageViewType::TYPE_2D };
        let kind = match (t.0, class) {
            (25, _) if sampled => vk::DescriptorType::COMBINED_IMAGE_SAMPLER,
            (25, _) => vk::DescriptorType::STORAGE_IMAGE,
            (_, 12) => vk::DescriptorType::STORAGE_BUFFER,
            _ => vk::DescriptorType::UNIFORM_BUFFER,
        };
        Some(Slot { binding, kind, view })
    }).collect();
    out.sort_by_key(|s| s.binding);
    out
}
