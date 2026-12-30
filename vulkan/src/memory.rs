//! Sub-allocates video memory from large blocks. Buffers and pictures live in separate blocks.
use ash::vk;

const BLOCK: u64 = 64 << 20;

#[derive(Clone, Copy)]
pub struct Span { pub mem: vk::DeviceMemory, pub at: u64, pub size: u64, pub ptr: *mut u8, block: usize }

struct Block { mem: vk::DeviceMemory, size: u64, kind: u32, image: bool, ptr: *mut u8, free: Vec<(u64, u64)>, own: bool }

pub struct Memory { props: vk::PhysicalDeviceMemoryProperties, blocks: Vec<Option<Block>>, pub used: u64 }

impl Memory {
    pub fn new(props: vk::PhysicalDeviceMemoryProperties) -> Self { Memory { props, blocks: Vec::new(), used: 0 } }

    fn kind(&self, bits: u32, want: vk::MemoryPropertyFlags) -> Option<u32> {
        (0..self.props.memory_type_count).find(|&i| bits >> i & 1 != 0 && self.props.memory_types[i as usize].property_flags.contains(want))
    }

    /// None when the graphics card has no room left.
    pub fn take(&mut self, dev: &ash::Device, req: vk::MemoryRequirements, host: bool, image: bool) -> Option<Span> {
        use vk::MemoryPropertyFlags as F;
        let kind = if host { self.kind(req.memory_type_bits, F::HOST_VISIBLE | F::HOST_COHERENT)? }
            else { self.kind(req.memory_type_bits, F::DEVICE_LOCAL).or_else(|| self.kind(req.memory_type_bits, F::empty()))? };
        let align = req.alignment.max(256);
        let size = req.size.div_ceil(256) * 256;
        self.used += size;
        if size < BLOCK / 2 {
            for (n, b) in self.blocks.iter_mut().enumerate() {
                let Some(b) = b else { continue };
                if b.kind != kind || b.image != image || b.own { continue }
                if let Some(at) = carve(&mut b.free, size, align) { return Some(b.span(n, at, size)) }
            }
        }
        let own = size >= BLOCK / 2;
        let bytes = if own { size } else { BLOCK };
        let info = vk::MemoryAllocateInfo::default().allocation_size(bytes).memory_type_index(kind);
        let Ok(mem) = (unsafe { dev.allocate_memory(&info, None) }) else { self.used -= size; return None };
        let ptr = if host { unsafe { dev.map_memory(mem, 0, vk::WHOLE_SIZE, vk::MemoryMapFlags::empty()).expect("map memory") as *mut u8 } } else { std::ptr::null_mut() };
        let mut b = Block { mem, size: bytes, kind, image, ptr, free: vec![(0, bytes)], own };
        let at = carve(&mut b.free, size, align)?;
        let n = self.blocks.iter().position(|b| b.is_none()).unwrap_or_else(|| { self.blocks.push(None); self.blocks.len() - 1 });
        let s = b.span(n, at, size);
        self.blocks[n] = Some(b);
        Some(s)
    }

    pub fn give(&mut self, dev: &ash::Device, s: Span) {
        self.used -= s.size;
        let b = self.blocks[s.block].as_mut().expect("block");
        let i = b.free.partition_point(|f| f.0 < s.at);
        b.free.insert(i, (s.at, s.size));
        if i + 1 < b.free.len() && b.free[i].0 + b.free[i].1 == b.free[i + 1].0 { b.free[i].1 += b.free[i + 1].1; b.free.remove(i + 1); }
        if i > 0 && b.free[i - 1].0 + b.free[i - 1].1 == b.free[i].0 { b.free[i - 1].1 += b.free[i].1; b.free.remove(i); }
        if b.free.len() == 1 && b.free[0].1 == b.size { unsafe { dev.free_memory(b.mem, None) }; self.blocks[s.block] = None; }
    }
}

impl Block {
    fn span(&self, block: usize, at: u64, size: u64) -> Span {
        Span { mem: self.mem, at, size, ptr: if self.ptr.is_null() { self.ptr } else { unsafe { self.ptr.add(at as usize) } }, block }
    }
}

fn carve(free: &mut Vec<(u64, u64)>, size: u64, align: u64) -> Option<u64> {
    for i in 0..free.len() {
        let (o, n) = free[i];
        let at = o.div_ceil(align) * align;
        if at + size > o + n { continue }
        free.remove(i);
        if at + size < o + n { free.insert(i, (at + size, o + n - at - size)); }
        if at > o { free.insert(i, (o, at - o)); }
        return Some(at);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::carve;
    #[test] fn carving_keeps_every_byte() {
        let mut f = vec![(0, 1000)];
        assert_eq!(carve(&mut f, 100, 1), Some(0));
        assert_eq!(carve(&mut f, 100, 256), Some(256));
        assert_eq!(f, vec![(100, 156), (356, 644)]);
        assert_eq!(carve(&mut f, 700, 1), None);
    }
}
