use crate::{memory::{Memory, Span}, spirv, text::*};
use ash::{khr, vk};
use std::collections::{HashMap, HashSet, VecDeque};

const COLOR: vk::ImageAspectFlags = vk::ImageAspectFlags::COLOR;
const DEPTH: vk::ImageAspectFlags = vk::ImageAspectFlags::DEPTH;
const GENERAL: vk::ImageLayout = vk::ImageLayout::GENERAL;
const CHUNK: u64 = 16 << 20;
/// Uploads of one batch before it is sent early, in bytes.
const MOST_WAITING: u64 = 256 << 20;
const STAMPS: u32 = 1024;

#[derive(Clone, Copy)] struct Buffer { raw: vk::Buffer, mem: Option<Span> }
#[derive(Clone, Copy, PartialEq, Eq, Hash)] struct Sampling { min: u32, mag: u32, wrap: [u32; 3], aniso: u32, compare: u32, func: u32 }
struct Texture { target: u32, raw: vk::Image, mem: Option<Span>, format: vk::Format, size: [u32; 3], levels: u32, samples: u32, view: vk::ImageView, parts: HashMap<(u32, u32, bool), vk::ImageView>, how: Sampling, sampler: vk::Sampler }
#[derive(Clone, Default, PartialEq)] struct Target { color: Vec<(i32, u32)>, depth: Option<(i32, u32)> }
struct Program { name: String, stages: Vec<(vk::ShaderStageFlags, vk::ShaderModule)>, slots: Vec<spirv::Slot>, set: vk::DescriptorSetLayout, layout: vk::PipelineLayout, compute: vk::Pipeline, drawing: HashMap<Drawing, vk::Pipeline>, loose: Vec<u8>, loose_at: Option<(u64, vk::Buffer, u64)> }
#[derive(Clone, PartialEq, Eq, Hash)] struct Drawing { color: Vec<vk::Format>, depth: vk::Format, samples: u32, blend: Option<[u32; 4]>, clamp: bool }
#[derive(Clone, Copy, PartialEq)] enum Phase { None, Draw, Compute, Copy }
enum Old { Buffer(Buffer), Image(vk::Image, Option<Span>, Vec<vk::ImageView>) }
struct Chunk { raw: vk::Buffer, mem: Span, size: u64 }
struct Batch { pool: vk::CommandPool, cmd: vk::CommandBuffer, sets: Vec<vk::DescriptorPool>, set_now: usize, value: u64, chunks: Vec<Chunk>, old: Vec<Old>, acquire: vk::Semaphore }
struct Swap { raw: vk::SwapchainKHR, images: Vec<vk::Image>, ready: Vec<vk::Semaphore>, size: vk::Extent2D }

pub struct Device {
    _entry: ash::Entry, instance: ash::Instance, gpu: vk::PhysicalDevice, dev: ash::Device, queue: vk::Queue, family: u32, name: String, driver: String, video: u64, period: f64,
    surface_fn: khr::surface::Instance, surface: vk::SurfaceKHR, swap_fn: khr::swapchain::Device, chain: Option<Swap>, vsync: bool, stale: bool, hidden: bool,
    mem: Memory, spirv: std::path::PathBuf, known: String, null_ok: bool, cache: vk::PipelineCache, align: u64,
    buffers: Vec<Option<Buffer>>, textures: Vec<Option<Texture>>, targets: Vec<Option<Target>>, programs: Vec<Option<Program>>, samplers: HashMap<Sampling, vk::Sampler>, spare: Vec<Vec<usize>>,
    now: Batch, flying: VecDeque<Batch>, idle: Vec<Batch>, timeline: vk::Semaphore, seen: u64, chunks: Vec<Chunk>, chunk: Option<Chunk>, chunk_at: u64,
    stamps: vk::QueryPool, stamp_batch: Vec<u64>, /** where the processor waits, in nanoseconds: next window picture, submit, show, graphics card, new pipelines; then frames, sets, draws, barriers */ pub spent: [u64; 9],
    // what is set right now
    phase: Phase, drawing: bool, touched: HashSet<(u8, i32)>, program: i32, target: i32, last_target: i32, back: i32, viewport: [i32; 4], blend_on: bool, blend: [u32; 4], depth_test: bool, depth_func: u32, depth_write: bool, cull: bool, clamp: bool, offset_on: bool, offset: (f32, f32),
    units: [i32; 64], images: [(i32, u32); 8], storage: [(i32, u64, u64); 32], frame_block: (i32, u64, u64), elements: i32, indirect: i32, counts: i32, dirty: bool, set: vk::DescriptorSet, set_of: i32, bound: (vk::Pipeline, vk::DescriptorSet), index_bound: vk::Buffer,
}

fn slot<T>(v: &mut Vec<Option<T>>, spare: &mut Vec<usize>, x: T) -> i32 { if let Some(i) = spare.pop() { v[i] = Some(x); i as i32 } else { v.push(Some(x)); v.len() as i32 - 1 } }
fn err<T>(what: &'static str) -> impl Fn(T) -> String where T: std::fmt::Debug { move |e| format!("{what}: {e:?}") }

impl Device {
    pub unsafe fn new(hwnd: isize, w: u32, h: u32, spirv: &str) -> Result<Device, String> { unsafe {
        let entry = ash::Entry::load().map_err(err("Vulkan is not installed"))?;
        let app = vk::ApplicationInfo::default().application_name(c"Hollowpeak").api_version(vk::API_VERSION_1_3);
        let ext = [khr::surface::NAME.as_ptr(), khr::win32_surface::NAME.as_ptr()];
        let check = c"VK_LAYER_KHRONOS_validation"; let has = std::env::var_os("HP_VK_CHECK").is_some() && entry.enumerate_instance_layer_properties().unwrap_or_default().iter().any(|l| l.layer_name_as_c_str() == Ok(check));
        let layers = if has { vec![check.as_ptr()] } else { vec![] };
        let instance = entry.create_instance(&vk::InstanceCreateInfo::default().application_info(&app).enabled_extension_names(&ext).enabled_layer_names(&layers), None).map_err(err("Vulkan 1.3 could not be started"))?;
        let surface_fn = khr::surface::Instance::new(&entry, &instance);
        let surface = khr::win32_surface::Instance::new(&entry, &instance).create_win32_surface(&vk::Win32SurfaceCreateInfoKHR::default().hwnd(hwnd), None).map_err(err("window"))?;
        // the strongest graphics card that can show pictures in this window
        let mut best: Option<(i64, vk::PhysicalDevice, u32)> = None; let mut why = String::from("no graphics card supports Vulkan 1.3");
        for g in instance.enumerate_physical_devices().map_err(err("graphics cards"))? {
            let p = instance.get_physical_device_properties(g); let name = p.device_name_as_c_str().unwrap_or(c"?").to_string_lossy().into_owned();
            if p.api_version < vk::API_VERSION_1_3 { continue }
            let Some(f) = instance.get_physical_device_queue_family_properties(g).iter().enumerate().position(|(i, q)| q.queue_flags.contains(vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE) && surface_fn.get_physical_device_surface_support(g, i as u32, surface).unwrap_or(false)) else { why = format!("{name} cannot show pictures in this window"); continue };
            let m = instance.get_physical_device_memory_properties(g); let room = m.memory_heaps[..m.memory_heap_count as usize].iter().filter(|h| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL)).map(|h| h.size).max().unwrap_or(0);
            let score = (room >> 20) as i64 + if p.device_type == vk::PhysicalDeviceType::DISCRETE_GPU { 1 << 30 } else { 0 };
            if best.is_none_or(|b| score > b.0) { best = Some((score, g, f as u32)) }
        }
        let (_, gpu, family) = best.ok_or(why)?;
        let props = instance.get_physical_device_properties(gpu); let name = props.device_name_as_c_str().unwrap_or(c"?").to_string_lossy().into_owned();
        let mut drv = vk::PhysicalDeviceDriverProperties::default(); let mut floats = vk::PhysicalDeviceFloatControlsProperties::default(); instance.get_physical_device_properties2(gpu, &mut vk::PhysicalDeviceProperties2::default().push_next(&mut drv).push_next(&mut floats)); if floats.shader_signed_zero_inf_nan_preserve_float32 == 0 { return Err(format!("{name} lacks shaderSignedZeroInfNanPreserveFloat32")) }
        let driver = format!("{} {}", drv.driver_name_as_c_str().unwrap_or(c"").to_string_lossy(), drv.driver_info_as_c_str().unwrap_or(c"").to_string_lossy());
        // features
        let known: Vec<_> = instance.enumerate_device_extension_properties(gpu).unwrap_or_default().iter().filter_map(|e| e.extension_name_as_c_str().ok().map(|c| c.to_owned())).collect();
        let mut have_null = vk::PhysicalDeviceRobustness2FeaturesEXT::default(); let mut h11 = vk::PhysicalDeviceVulkan11Features::default(); let mut h12 = vk::PhysicalDeviceVulkan12Features::default(); let mut h13 = vk::PhysicalDeviceVulkan13Features::default();
        let null_ext = known.iter().any(|k| k.as_c_str() == ash::ext::robustness2::NAME);
        let mut q = vk::PhysicalDeviceFeatures2::default().push_next(&mut h11).push_next(&mut h12).push_next(&mut h13); if null_ext { q = q.push_next(&mut have_null); }
        instance.get_physical_device_features2(gpu, &mut q); let hf = q.features;
        for (ok, n) in [(hf.multi_draw_indirect, "multiDrawIndirect"), (hf.draw_indirect_first_instance, "drawIndirectFirstInstance"), (hf.shader_cull_distance, "shaderCullDistance"), (hf.depth_clamp, "depthClamp"), (hf.sampler_anisotropy, "samplerAnisotropy"), (hf.texture_compression_bc, "textureCompressionBC"), (hf.vertex_pipeline_stores_and_atomics, "vertexPipelineStoresAndAtomics"), (hf.fragment_stores_and_atomics, "fragmentStoresAndAtomics"), (hf.shader_storage_image_extended_formats, "shaderStorageImageExtendedFormats"),
            (h11.shader_draw_parameters, "shaderDrawParameters"), (h12.draw_indirect_count, "drawIndirectCount"), (h12.timeline_semaphore, "timelineSemaphore"), (h12.host_query_reset, "hostQueryReset"), (h13.dynamic_rendering, "dynamicRendering"), (h13.synchronization2, "synchronization2"), (have_null.null_descriptor, "nullDescriptor")] { if ok == 0 { return Err(format!("{name} lacks {n}")) } }
        let f = vk::PhysicalDeviceFeatures::default().multi_draw_indirect(true).draw_indirect_first_instance(true).shader_cull_distance(true).depth_clamp(true).sampler_anisotropy(true).texture_compression_bc(true).vertex_pipeline_stores_and_atomics(true).fragment_stores_and_atomics(true).shader_storage_image_extended_formats(true).independent_blend(true);
        let mut f11 = vk::PhysicalDeviceVulkan11Features::default().shader_draw_parameters(true); let mut f12 = vk::PhysicalDeviceVulkan12Features::default().draw_indirect_count(true).timeline_semaphore(true).host_query_reset(true);
        let mut f13 = vk::PhysicalDeviceVulkan13Features::default().dynamic_rendering(true).synchronization2(true).shader_demote_to_helper_invocation(h13.shader_demote_to_helper_invocation != 0).maintenance4(h13.maintenance4 != 0); let mut fnull = vk::PhysicalDeviceRobustness2FeaturesEXT::default().null_descriptor(true);
        let ext = [khr::swapchain::NAME.as_ptr(), ash::ext::robustness2::NAME.as_ptr()]; let prio = [1.0]; let queues = [vk::DeviceQueueCreateInfo::default().queue_family_index(family).queue_priorities(&prio)];
        let dev = instance.create_device(gpu, &vk::DeviceCreateInfo::default().queue_create_infos(&queues).enabled_extension_names(&ext).enabled_features(&f).push_next(&mut f11).push_next(&mut f12).push_next(&mut f13).push_next(&mut fnull), None).map_err(err("graphics card"))?;
        let queue = dev.get_device_queue(family, 0); let swap_fn = khr::swapchain::Device::new(&instance, &dev); let mp = instance.get_physical_device_memory_properties(gpu);
        let video = mp.memory_heaps[..mp.memory_heap_count as usize].iter().filter(|h| h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL)).map(|h| h.size).max().unwrap_or(0);
        let mut kind = vk::SemaphoreTypeCreateInfo::default().semaphore_type(vk::SemaphoreType::TIMELINE); let timeline = dev.create_semaphore(&vk::SemaphoreCreateInfo::default().push_next(&mut kind), None).map_err(err("semaphore"))?;
        let stamps = dev.create_query_pool(&vk::QueryPoolCreateInfo::default().query_type(vk::QueryType::TIMESTAMP).query_count(STAMPS), None).map_err(err("timers"))?; dev.reset_query_pool(stamps, 0, STAMPS);
        let cache = dev.create_pipeline_cache(&vk::PipelineCacheCreateInfo::default(), None).map_err(err("pipeline cache"))?;
        let now = Self::batch(&dev, family, 1);
        let mut s = Device { _entry: entry, gpu, queue, family, name, driver, video, period: props.limits.timestamp_period as f64, surface_fn, surface, swap_fn, chain: None, vsync: true, stale: true, hidden: false, mem: Memory::new(mp), spirv: spirv.into(), known: std::fs::read_to_string(std::path::Path::new(spirv).join("pipelines.txt")).unwrap_or_default(), null_ok: true, cache, align: props.limits.min_storage_buffer_offset_alignment.max(props.limits.min_uniform_buffer_offset_alignment).max(16),
            instance, dev, buffers: vec![None], textures: vec![None], targets: vec![None], programs: vec![None], samplers: HashMap::new(), spare: vec![vec![]; 4], now, flying: VecDeque::new(), idle: vec![], timeline, seen: 0, chunks: vec![], chunk: None, chunk_at: 0, stamps, stamp_batch: vec![u64::MAX; STAMPS as usize], spent: [0; 9],
            phase: Phase::None, drawing: false, touched: HashSet::new(), program: 0, target: 0, last_target: -1, back: 0, viewport: [0, 0, w as i32, h as i32], blend_on: false, blend: [1, 0, 1, 0], depth_test: false, depth_func: 0x201, depth_write: true, cull: false, clamp: false, offset_on: false, offset: (0., 0.),
            units: [0; 64], images: [(0, 0); 8], storage: [(0, 0, 0); 32], frame_block: (0, 0, 0), elements: 0, indirect: 0, counts: 0, dirty: true, set: vk::DescriptorSet::null(), set_of: 0, bound: Default::default(), index_bound: vk::Buffer::null() };
        s.back_size(w, h);
        Ok(s)
    } }
    pub fn about(&self, what: i32) -> String { match what { 0 => self.name.clone(), 1 => "Vulkan 1.3".into(), _ => self.driver.clone() } }
    pub fn number(&self, what: i32) -> i64 { match what { 0 => (self.video >> 10) as i64, 1 => self.align as i64, 2 => (self.mem.used >> 10) as i64, _ => self.spent.get(what as usize - 3).copied().unwrap_or(0) as i64 } }

    // ---- batches of commands
    fn batch(dev: &ash::Device, family: u32, value: u64) -> Batch { unsafe {
        let pool = dev.create_command_pool(&vk::CommandPoolCreateInfo::default().queue_family_index(family), None).expect("command pool");
        let cmd = dev.allocate_command_buffers(&vk::CommandBufferAllocateInfo::default().command_pool(pool).command_buffer_count(1)).expect("commands")[0];
        dev.begin_command_buffer(cmd, &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT)).expect("commands");
        Batch { pool, cmd, sets: vec![], set_now: 0, value, chunks: vec![], old: vec![], acquire: dev.create_semaphore(&vk::SemaphoreCreateInfo::default(), None).expect("semaphore") }
    } }
    fn submit(&mut self, wait: bool, signal: vk::Semaphore) { unsafe {
        self.end_draw(); self.phase = Phase::None; self.last_target = -1;
        if let Some(c) = self.chunk.take() { self.now.chunks.push(c); } self.chunk_at = 0;
        self.dev.end_command_buffer(self.now.cmd).expect("commands");
        let all = vk::PipelineStageFlags2::ALL_COMMANDS; let waits = [vk::SemaphoreSubmitInfo::default().semaphore(self.now.acquire).stage_mask(all)];
        let mut sig = vec![vk::SemaphoreSubmitInfo::default().semaphore(self.timeline).value(self.now.value).stage_mask(all)]; if signal != vk::Semaphore::null() { sig.push(vk::SemaphoreSubmitInfo::default().semaphore(signal).stage_mask(all)); }
        let cmds = [vk::CommandBufferSubmitInfo::default().command_buffer(self.now.cmd)]; let info = vk::SubmitInfo2::default().command_buffer_infos(&cmds).signal_semaphore_infos(&sig).wait_semaphore_infos(if wait { &waits } else { &[] });
        self.dev.queue_submit2(self.queue, &[info], vk::Fence::null()).expect("the graphics card stopped responding");
        let next = self.now.value + 1; self.collect();
        let b = if let Some(mut b) = self.idle.pop() { self.dev.reset_command_pool(b.pool, vk::CommandPoolResetFlags::empty()).expect("command pool"); for p in &b.sets { self.dev.reset_descriptor_pool(*p, vk::DescriptorPoolResetFlags::empty()).expect("sets"); } b.set_now = 0; b.value = next;
            self.dev.begin_command_buffer(b.cmd, &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT)).expect("commands"); b } else { Self::batch(&self.dev, self.family, next) };
        self.flying.push_back(std::mem::replace(&mut self.now, b)); self.dirty = true; self.bound = Default::default(); self.index_bound = vk::Buffer::null(); self.touched.clear();
        for p in self.programs.iter_mut().flatten() { p.loose_at = None; }
        self.full_barrier();
    } }
    /// Takes back everything the graphics card has finished with.
    fn collect(&mut self) { unsafe {
        self.seen = self.dev.get_semaphore_counter_value(self.timeline).expect("the graphics card stopped responding");
        while self.flying.front().is_some_and(|b| b.value <= self.seen) { let mut b = self.flying.pop_front().unwrap(); for c in b.chunks.drain(..) { if c.size == CHUNK && self.chunks.len() < 12 { self.chunks.push(c) } else { self.dev.destroy_buffer(c.raw, None); self.mem.give(&self.dev, c.mem); } } let old = std::mem::take(&mut b.old); for o in old { self.destroy(o); } self.idle.push(b); }
    } }
    fn destroy(&mut self, o: Old) { unsafe { match o {
        Old::Buffer(b) => { self.dev.destroy_buffer(b.raw, None); if let Some(m) = b.mem { self.mem.give(&self.dev, m); } }
        Old::Image(i, m, v) => { for v in v { self.dev.destroy_image_view(v, None); } self.dev.destroy_image(i, None); if let Some(m) = m { self.mem.give(&self.dev, m); } } } } }
    pub fn fence(&mut self) -> i64 { self.now.value as i64 }
    pub fn wait(&mut self, f: u64, flush: bool, nanos: u64) -> bool { if f <= self.seen { return true } if f >= self.now.value { if !flush { return false } self.submit(false, vk::Semaphore::null()); } if nanos == 0 { self.collect(); return f <= self.seen } let (s, v) = ([self.timeline], [f]); let ok = unsafe { self.dev.wait_semaphores(&vk::SemaphoreWaitInfo::default().semaphores(&s).values(&v), nanos) }.is_ok(); self.collect(); ok }
    pub fn finish(&mut self) { let v = self.now.value; self.wait(v, true, u64::MAX); }

    // ---- order of work
    fn full_barrier(&mut self) { let all = vk::PipelineStageFlags2::ALL_COMMANDS; let m = [vk::MemoryBarrier2::default().src_stage_mask(all).src_access_mask(vk::AccessFlags2::MEMORY_WRITE).dst_stage_mask(all).dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE)]; unsafe { self.dev.cmd_pipeline_barrier2(self.now.cmd, &vk::DependencyInfo::default().memory_barriers(&m)) }; self.touched.clear(); }
    fn end_draw(&mut self) { if self.drawing { unsafe { self.dev.cmd_end_rendering(self.now.cmd) }; self.drawing = false; } }
    pub fn barrier(&mut self) { self.spent[8] += 1; self.end_draw(); self.full_barrier(); }
    /// OpenGL keeps drawing, copying and computing in order by itself, except for what shaders store. So does this.
    fn enter(&mut self, p: Phase) { if self.phase != p || p == Phase::Draw && self.last_target != self.target { if self.phase != Phase::None { self.barrier(); } self.phase = p; } }
    fn copy_of(&mut self, what: &[(u8, i32)]) { self.enter(Phase::Copy); if what.iter().any(|w| self.touched.contains(w)) { self.full_barrier(); } self.touched.extend(what); }

    // ---- buffers
    fn raw_buffer(&mut self, bytes: u64, host: bool) -> Option<(vk::Buffer, Span)> { unsafe {
        use vk::BufferUsageFlags as U; let info = vk::BufferCreateInfo::default().size(bytes.max(4)).usage(U::TRANSFER_SRC | U::TRANSFER_DST | U::STORAGE_BUFFER | U::UNIFORM_BUFFER | U::INDEX_BUFFER | U::INDIRECT_BUFFER);
        let raw = self.dev.create_buffer(&info, None).ok()?; let req = self.dev.get_buffer_memory_requirements(raw);
        let Some(m) = self.mem.take(&self.dev, req, host, false) else { self.dev.destroy_buffer(raw, None); return None }; self.dev.bind_buffer_memory(raw, m.mem, m.at).expect("buffer memory"); Some((raw, m))
    } }
    pub fn buffer(&mut self) -> i32 { slot(&mut self.buffers, &mut self.spare[0], Buffer { raw: vk::Buffer::null(), mem: None }) }
    pub fn buffer_storage(&mut self, b: i32, bytes: u64, v: *const u8, host: bool) -> bool {
        let Some((raw, mem)) = self.raw_buffer(bytes, host || !v.is_null()) else { eprintln!("vulkan: no room for a buffer of {} MB", bytes >> 20); return false };
        if !v.is_null() { unsafe { std::ptr::copy_nonoverlapping(v, mem.ptr, bytes as usize) } } self.buffers[b as usize] = Some(Buffer { raw, mem: Some(mem) }); true
    }
    fn buf(&self, b: i32) -> Buffer { self.buffers.get(b as usize).copied().flatten().unwrap_or(Buffer { raw: vk::Buffer::null(), mem: None }) }
    pub fn buffer_map(&mut self, b: i32) -> *mut u8 { self.buf(b).mem.map_or(std::ptr::null_mut(), |m| m.ptr) }
    /// Many uploads in one frame, such as a big explosion or a building placed at once: sends what there is and takes its memory back before more is needed. Not while drawing.
    fn relieve(&mut self) { if self.now.chunks.iter().map(|c| c.size).sum::<u64>() >= MOST_WAITING { self.finish(); } }
    /// Room for data on its way to the graphics card, kept until this batch is done.
    fn staging(&mut self, bytes: u64) -> (vk::Buffer, u64, *mut u8) {
        let bytes = bytes.div_ceil(256) * 256;
        if bytes > CHUNK { let (raw, mem) = self.raw_buffer(bytes, true).expect("upload memory"); self.now.chunks.push(Chunk { raw, mem, size: bytes }); return (raw, 0, mem.ptr) }
        if self.chunk.is_none() || self.chunk_at + bytes > CHUNK { if let Some(c) = self.chunk.take() { self.now.chunks.push(c); } let c = self.chunks.pop().unwrap_or_else(|| { let (raw, mem) = self.raw_buffer(CHUNK, true).expect("upload memory"); Chunk { raw, mem, size: CHUNK } }); self.chunk = Some(c); self.chunk_at = 0; }
        let c = self.chunk.as_ref().unwrap(); let at = self.chunk_at; self.chunk_at += bytes; (c.raw, at, unsafe { c.mem.ptr.add(at as usize) })
    }
    pub fn buffer_put(&mut self, b: i32, at: u64, v: &[u8]) { if v.is_empty() { return } self.relieve(); let to = self.buf(b); let (raw, from, p) = self.staging(v.len() as u64); unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), p, v.len()) }; self.copy_of(&[(0, b)]); unsafe { self.dev.cmd_copy_buffer(self.now.cmd, raw, to.raw, &[vk::BufferCopy { src_offset: from, dst_offset: at, size: v.len() as u64 }]) } }
    pub fn buffer_copy(&mut self, a: i32, b: i32, from: u64, to: u64, bytes: u64) { if bytes == 0 { return } let (x, y) = (self.buf(a), self.buf(b)); if x.raw == vk::Buffer::null() || y.raw == vk::Buffer::null() { return }
        // uploads go to separate parts of the big heaps, so only a part written before in this row of copies needs to wait
        self.copy_of(&[]); if self.touched.contains(&(0, a)) || self.touched.contains(&(0, b)) { self.full_barrier(); } self.touched.insert((1, b)); unsafe { self.dev.cmd_copy_buffer(self.now.cmd, x.raw, y.raw, &[vk::BufferCopy { src_offset: from, dst_offset: to, size: bytes }]) } }
    pub fn buffer_clear(&mut self, b: i32, at: u64, bytes: i64) { let x = self.buf(b); if x.raw == vk::Buffer::null() { return } self.copy_of(&[(0, b), (1, b)]); unsafe { self.dev.cmd_fill_buffer(self.now.cmd, x.raw, at, if bytes < 0 { vk::WHOLE_SIZE } else { bytes as u64 }, 0) } }
    pub fn buffer_delete(&mut self, b: i32) { if b <= 0 { return } if let Some(x) = self.buffers.get_mut(b as usize).and_then(|x| x.take()) { self.now.old.push(Old::Buffer(x)); self.spare[0].push(b as usize); for s in &mut self.storage { if s.0 == b { s.0 = 0 } } for s in [&mut self.elements, &mut self.indirect, &mut self.counts, &mut self.frame_block.0] { if *s == b { *s = 0 } } self.touched.retain(|t| t.0 > 1 || t.1 != b); self.dirty = true; } }
    pub fn bind_buffer(&mut self, target: u32, at: i32, b: i32, from: u64, bytes: i64) { let n = if bytes < 0 { vk::WHOLE_SIZE } else { bytes as u64 }; match target {
        0x90D2 => { let v = (b, from, n); if self.storage[at as usize] != v { self.storage[at as usize] = v; self.dirty = true; } } 0x8A11 => { let v = (b, from, n); if self.frame_block != v { self.frame_block = v; self.dirty = true; } }
        0x8893 => self.elements = b, 0x8F3F => self.indirect = b, 0x80EE => self.counts = b, _ => panic!("buffer target 0x{target:x}") } }

    // ---- pictures
    pub fn texture(&mut self, target: u32) -> i32 { let how = Sampling { min: 0x2702, mag: 0x2601, wrap: [0x2901; 3], aniso: 1, compare: 0, func: 0x203 }; slot(&mut self.textures, &mut self.spare[1], Texture { target, raw: vk::Image::null(), mem: None, format: vk::Format::UNDEFINED, size: [0; 3], levels: 0, samples: 1, view: vk::ImageView::null(), parts: HashMap::new(), how, sampler: vk::Sampler::null() }) }
    fn tex(&self, t: i32) -> &Texture { self.textures[t as usize].as_ref().expect("picture") }
    pub fn texture_storage(&mut self, t: i32, fmt: u32, w: u32, h: u32, z: u32, levels: u32, samples: u32) { unsafe {
        let f = format(fmt); let target = self.tex(t).target; let solid = target == 0x806F; let deep = is_depth(f); let layers = if solid { 1 } else { z };
        use vk::ImageUsageFlags as U; let mut u = U::TRANSFER_SRC | U::TRANSFER_DST; if samples == 1 { u |= U::SAMPLED; }
        let can = self.instance.get_physical_device_format_properties(self.gpu, f).optimal_tiling_features; if samples == 1 && !deep && can.contains(vk::FormatFeatureFlags::STORAGE_IMAGE) { u |= U::STORAGE; } if deep { u |= U::DEPTH_STENCIL_ATTACHMENT; } else if !solid && can.contains(vk::FormatFeatureFlags::COLOR_ATTACHMENT) { u |= U::COLOR_ATTACHMENT; }
        let info = vk::ImageCreateInfo::default().image_type(if solid { vk::ImageType::TYPE_3D } else { vk::ImageType::TYPE_2D }).format(f).extent(vk::Extent3D { width: w, height: h, depth: if solid { z } else { 1 } }).mip_levels(levels).array_layers(layers).samples(vk::SampleCountFlags::from_raw(samples)).usage(u);
        let raw = self.dev.create_image(&info, None).expect("picture"); let req = self.dev.get_image_memory_requirements(raw); let mem = self.mem.take(&self.dev, req, false, true).expect("Cannot allocate graphics memory for a picture"); self.dev.bind_image_memory(raw, mem.mem, mem.at).expect("picture memory");
        let aspect = if deep { DEPTH } else { COLOR }; let kind = match target { 0x806F => vk::ImageViewType::TYPE_3D, 0x8C1A => vk::ImageViewType::TYPE_2D_ARRAY, _ => vk::ImageViewType::TYPE_2D };
        let view = self.dev.create_image_view(&vk::ImageViewCreateInfo::default().image(raw).view_type(kind).format(f).subresource_range(vk::ImageSubresourceRange { aspect_mask: aspect, base_mip_level: 0, level_count: levels, base_array_layer: 0, layer_count: layers }), None).expect("view");
        self.enter(Phase::Copy); let all = vk::PipelineStageFlags2::ALL_COMMANDS; let b = [vk::ImageMemoryBarrier2::default().image(raw).src_stage_mask(all).dst_stage_mask(all).dst_access_mask(vk::AccessFlags2::MEMORY_READ | vk::AccessFlags2::MEMORY_WRITE).old_layout(vk::ImageLayout::UNDEFINED).new_layout(GENERAL).src_queue_family_index(vk::QUEUE_FAMILY_IGNORED).dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED).subresource_range(vk::ImageSubresourceRange { aspect_mask: aspect, base_mip_level: 0, level_count: levels, base_array_layer: 0, layer_count: layers })];
        self.dev.cmd_pipeline_barrier2(self.now.cmd, &vk::DependencyInfo::default().image_memory_barriers(&b));
        let x = self.textures[t as usize].as_mut().unwrap(); x.raw = raw; x.mem = Some(mem); x.format = f; x.size = [w, h, z]; x.levels = levels; x.samples = samples; x.view = view; self.dirty = true;
    } }
    pub fn texture_param(&mut self, t: i32, name: u32, v: f32) { let Some(x) = self.textures[t as usize].as_mut() else { return }; let n = v as u32; let h = &mut x.how; match name { 0x2801 => h.min = n, 0x2800 => h.mag = n, 0x2802 => h.wrap[0] = n, 0x2803 => h.wrap[1] = n, 0x8072 => h.wrap[2] = n, 0x84FE => h.aniso = n, 0x884C => h.compare = n, 0x884D => h.func = n, _ => panic!("picture setting 0x{name:x}") } x.sampler = vk::Sampler::null(); self.dirty = true; }
    fn sampler(&mut self, t: i32) -> vk::Sampler {
        let x = self.tex(t); if x.sampler != vk::Sampler::null() { return x.sampler } let h = x.how; let dev = &self.dev;
        let s = *self.samplers.entry(h).or_insert_with(|| { let near = |v: u32| if v & 1 == 0 { vk::Filter::NEAREST } else { vk::Filter::LINEAR }; let wrap = |v: u32| match v { 0x812F => vk::SamplerAddressMode::CLAMP_TO_EDGE, 0x812D => vk::SamplerAddressMode::CLAMP_TO_BORDER, _ => vk::SamplerAddressMode::REPEAT }; let mips = h.min >= 0x2700;
            let i = vk::SamplerCreateInfo::default().min_filter(near(h.min)).mag_filter(near(h.mag)).mipmap_mode(if h.min >= 0x2702 { vk::SamplerMipmapMode::LINEAR } else { vk::SamplerMipmapMode::NEAREST }).address_mode_u(wrap(h.wrap[0])).address_mode_v(wrap(h.wrap[1])).address_mode_w(wrap(h.wrap[2])).max_lod(if mips { vk::LOD_CLAMP_NONE } else { 0. }).anisotropy_enable(h.aniso > 1).max_anisotropy(h.aniso.clamp(1, 16) as f32).compare_enable(h.compare != 0).compare_op(compare(h.func)).border_color(vk::BorderColor::FLOAT_TRANSPARENT_BLACK);
            unsafe { dev.create_sampler(&i, None) }.expect("sampler") }); self.textures[t as usize].as_mut().unwrap().sampler = s; s
    }
    fn part(&mut self, t: i32, level: u32, layer: u32, whole: bool) -> vk::ImageView { let dev = &self.dev; let x = self.textures[t as usize].as_mut().expect("picture"); let (raw, f, target, z) = (x.raw, x.format, x.target, x.size[2]); *x.parts.entry((level, layer, whole)).or_insert_with(|| { let kind = if !whole { vk::ImageViewType::TYPE_2D } else { match target { 0x806F => vk::ImageViewType::TYPE_3D, 0x8C1A => vk::ImageViewType::TYPE_2D_ARRAY, _ => vk::ImageViewType::TYPE_2D } };
        unsafe { dev.create_image_view(&vk::ImageViewCreateInfo::default().image(raw).view_type(kind).format(f).subresource_range(vk::ImageSubresourceRange { aspect_mask: if is_depth(f) { DEPTH } else { COLOR }, base_mip_level: level, level_count: 1, base_array_layer: layer, layer_count: if whole && target == 0x8C1A { z } else { 1 } }), None) }.expect("view") }) }
    pub unsafe fn texture_put(&mut self, t: i32, level: u32, at: [i32; 3], n: [u32; 3], fmt: u32, kind: u32, align: usize, v: *const u8) {
        let (raw, f, solid) = { let x = self.tex(t); (x.raw, x.format, x.target == 0x806F) }; if n.contains(&0) { return } self.relieve(); let (w, h, z) = (n[0] as usize, n[1] as usize, n[2] as usize); let packed = is_packed(f); let (from, to, h) = if packed { let r = w.div_ceil(4) * 16; (r, r, h.div_ceil(4)) } else { ((w * given(fmt, kind)).div_ceil(align) * align, w * texel(f), h) }; let (b, o, p) = self.staging((to * h * z) as u64);
        unsafe { if packed || from == to && !(fmt == BGRA || kind == USHORT_4444 || kind == FLOAT && f != vk::Format::R32_SFLOAT) { std::ptr::copy_nonoverlapping(v, p, to * h * z) } else { for r in 0..h * z { row(v.add(r * from), p.add(r * to), w, fmt, kind, f) } } }
        self.copy_of(&[(2, t)]); let c = [vk::BufferImageCopy::default().buffer_offset(o).image_subresource(vk::ImageSubresourceLayers { aspect_mask: COLOR, mip_level: level, base_array_layer: if solid { 0 } else { at[2] as u32 }, layer_count: if solid { 1 } else { n[2] } }).image_offset(vk::Offset3D { x: at[0], y: at[1], z: if solid { at[2] } else { 0 } }).image_extent(vk::Extent3D { width: n[0], height: n[1], depth: if solid { n[2] } else { 1 } })];
        unsafe { self.dev.cmd_copy_buffer_to_image(self.now.cmd, b, raw, GENERAL, &c) }
    }
    pub unsafe fn texture_clear(&mut self, t: i32, level: u32, fmt: u32, kind: u32, v: *const u8) { let (raw, f) = { let x = self.tex(t); (x.raw, x.format) }; let mut c = unsafe { color(fmt, kind, v) }; if v.is_null() { c = if is_whole(f) { vk::ClearColorValue { uint32: [0; 4] } } else { vk::ClearColorValue { float32: [0.; 4] } } } self.copy_of(&[(2, t)]);
        let r = [vk::ImageSubresourceRange { aspect_mask: COLOR, base_mip_level: level, level_count: 1, base_array_layer: 0, layer_count: vk::REMAINING_ARRAY_LAYERS }]; unsafe { self.dev.cmd_clear_color_image(self.now.cmd, raw, GENERAL, &c, &r) } }
    pub fn texture_mips(&mut self, t: i32) { let x = self.tex(t); let (raw, levels, s, solid) = (x.raw, x.levels, x.size, x.target == 0x806F); let layers = if solid { 1 } else { s[2] }; self.copy_of(&[(2, t)]); let at = |l: u32| [vk::Offset3D::default(), vk::Offset3D { x: (s[0] >> l).max(1) as i32, y: (s[1] >> l).max(1) as i32, z: if solid { (s[2] >> l).max(1) as i32 } else { 1 } }]; let sub = |l| vk::ImageSubresourceLayers { aspect_mask: COLOR, mip_level: l, base_array_layer: 0, layer_count: layers };
        for l in 1..levels { self.full_barrier(); let b = [vk::ImageBlit { src_subresource: sub(l - 1), src_offsets: at(l - 1), dst_subresource: sub(l), dst_offsets: at(l) }]; unsafe { self.dev.cmd_blit_image(self.now.cmd, raw, GENERAL, raw, GENERAL, &b, vk::Filter::LINEAR) } } self.touched.insert((2, t)); }
    pub fn texture_copy(&mut self, a: i32, b: i32, w: u32, h: u32) { let (x, y) = (self.tex(a), self.tex(b)); let (p, q) = (x.raw, y.raw); let s = vk::ImageSubresourceLayers { aspect_mask: if is_depth(x.format) { DEPTH } else { COLOR }, mip_level: 0, base_array_layer: 0, layer_count: 1 }; self.copy_of(&[(2, a), (2, b)]); unsafe { self.dev.cmd_copy_image(self.now.cmd, p, GENERAL, q, GENERAL, &[vk::ImageCopy { src_subresource: s, dst_subresource: s, extent: vk::Extent3D { width: w, height: h, depth: 1 }, ..Default::default() }]) } }
    /// The first level as 8-bit RGBA, first row at the bottom. Picture 0 is what the window shows.
    pub unsafe fn texture_read(&mut self, t: i32, v: *mut u8) { let t = if t == 0 { self.back } else { t }; let x = self.tex(t); let (raw, s) = (x.raw, x.size); let bytes = s[0] as u64 * s[1] as u64 * 4; assert_eq!(texel(x.format), 4); let (b, mem) = self.raw_buffer(bytes, true).expect("read memory"); self.copy_of(&[(2, t)]);
        let c = [vk::BufferImageCopy::default().image_subresource(vk::ImageSubresourceLayers { aspect_mask: COLOR, mip_level: 0, base_array_layer: 0, layer_count: 1 }).image_extent(vk::Extent3D { width: s[0], height: s[1], depth: 1 })]; unsafe { self.dev.cmd_copy_image_to_buffer(self.now.cmd, raw, GENERAL, b, &c); self.full_barrier(); self.finish(); std::ptr::copy_nonoverlapping(mem.ptr, v, bytes as usize); self.dev.destroy_buffer(b, None); } self.mem.give(&self.dev, mem); }
    pub fn texture_delete(&mut self, t: i32) { if t <= 0 { return } if let Some(x) = self.textures.get_mut(t as usize).and_then(|x| x.take()) { if x.raw != vk::Image::null() { let mut v: Vec<_> = x.parts.into_values().collect(); v.push(x.view); self.now.old.push(Old::Image(x.raw, x.mem, v)); } self.spare[1].push(t as usize); for u in &mut self.units { if *u == t { *u = 0 } } for u in &mut self.images { if u.0 == t { u.0 = 0 } } self.touched.remove(&(2, t)); self.dirty = true; } }
    pub fn bind_texture(&mut self, at: usize, t: i32) { if self.units[at] != t { self.units[at] = t; self.dirty = true; } }
    pub fn bind_image(&mut self, at: usize, t: i32, level: u32) { if self.images[at] != (t, level) { self.images[at] = (t, level); self.dirty = true; } }

    // ---- where drawing goes
    pub fn target(&mut self) -> i32 { slot(&mut self.targets, &mut self.spare[2], Target::default()) }
    pub fn target_part(&mut self, f: i32, part: u32, t: i32, layer: u32) { let x = self.targets[f as usize].as_mut().expect("target"); if part == 0x8D00 { x.depth = Some((t, layer)); } else { let i = (part - 0x8CE0) as usize; if x.color.len() <= i { x.color.resize(i + 1, (0, 0)); } x.color[i] = (t, layer); } if self.last_target == f { self.last_target = -1; } }
    pub fn target_delete(&mut self, f: i32) { if f <= 0 { return } if self.targets.get_mut(f as usize).and_then(|x| x.take()).is_some() { self.spare[2].push(f as usize); if self.last_target == f { self.barrier(); self.phase = Phase::None; self.last_target = -1; } if self.target == f { self.target = 0; } } }
    pub fn bind_target(&mut self, f: i32) { self.target = f; }
    fn back_size(&mut self, w: u32, h: u32) { if self.back != 0 { let s = self.tex(self.back).size; if s[0] == w && s[1] == h { return } let b = self.back; self.barrier(); self.phase = Phase::None; self.last_target = -1; self.texture_delete(b); } self.back = self.texture(0x0DE1); let b = self.back; self.texture_storage(b, 0x8058, w, h, 1, 1, 1); let zero = [0u8; 4]; unsafe { self.texture_clear(b, 0, RGBA, UBYTE, zero.as_ptr()) }; self.targets[0] = Some(Target { color: vec![(b, 0)], depth: None }); }
    pub fn viewport(&mut self, x: i32, y: i32, w: i32, h: i32) { if self.target == 0 && x == 0 && y == 0 && w > 0 && h > 0 { self.back_size(w as u32, h as u32); } self.viewport = [x, y, w, h]; }
    fn begin_draw(&mut self) { self.enter(Phase::Draw); self.last_target = self.target; if self.drawing { return } let t = self.targets[self.target as usize].clone().expect("target"); let mut size = [u32::MAX; 2]; let mut color = vec![];
        for &(c, l) in &t.color { let s = self.tex(c).size; size = [size[0].min(s[0]), size[1].min(s[1])]; let v = self.part(c, 0, l, false); color.push(vk::RenderingAttachmentInfo::default().image_view(v).image_layout(GENERAL).load_op(vk::AttachmentLoadOp::LOAD).store_op(vk::AttachmentStoreOp::STORE)); }
        let mut depth = vk::RenderingAttachmentInfo::default(); if let Some((d, l)) = t.depth { let s = self.tex(d).size; size = [size[0].min(s[0]), size[1].min(s[1])]; let v = self.part(d, 0, l, false); depth = depth.image_view(v).image_layout(GENERAL).load_op(vk::AttachmentLoadOp::LOAD).store_op(vk::AttachmentStoreOp::STORE); }
        let area = vk::Rect2D { offset: Default::default(), extent: vk::Extent2D { width: size[0], height: size[1] } }; let mut i = vk::RenderingInfo::default().render_area(area).layer_count(1).color_attachments(&color); if t.depth.is_some() { i = i.depth_attachment(&depth); }
        unsafe { self.dev.cmd_begin_rendering(self.now.cmd, &i); self.dev.cmd_set_scissor(self.now.cmd, 0, &[area]); } self.drawing = true; self.bound = Default::default(); }
    /// color: -1 leaves the colours alone, -2 clears all of them, otherwise which one.
    pub fn clear(&mut self, depth: bool, color: i32, z: f32, rgba: [f32; 4]) { self.begin_draw(); let t = self.targets[self.target as usize].clone().unwrap(); let mut a = vec![]; if color != -1 { for i in 0..t.color.len() as u32 { if color == -2 || color == i as i32 { a.push(vk::ClearAttachment { aspect_mask: COLOR, color_attachment: i, clear_value: vk::ClearValue { color: vk::ClearColorValue { float32: rgba } } }); } } }
        let mut s: Option<[u32; 2]> = None; for &(c, _) in t.color.iter().chain(&t.depth) { let x = self.tex(c).size; s = Some(match s { None => [x[0], x[1]], Some([w, h]) => [x[0].min(w), x[1].min(h)] }); } if depth && self.depth_write && t.depth.is_some() { a.push(vk::ClearAttachment { aspect_mask: DEPTH, color_attachment: 0, clear_value: vk::ClearValue { depth_stencil: vk::ClearDepthStencilValue { depth: z, stencil: 0 } } }); }
        if let (Some(s), false) = (s, a.is_empty()) { let r = [vk::ClearRect { rect: vk::Rect2D { offset: Default::default(), extent: vk::Extent2D { width: s[0], height: s[1] } }, base_array_layer: 0, layer_count: 1 }]; unsafe { self.dev.cmd_clear_attachments(self.now.cmd, &a, &r) } } }
    pub fn resolve(&mut self, a: i32, b: i32) { let (x, y) = (self.targets[a as usize].as_ref().unwrap().color[0].0, self.targets[b as usize].as_ref().unwrap().color[0].0); let s = self.tex(x).size; let (p, q) = (self.tex(x).raw, self.tex(y).raw); self.copy_of(&[(2, x), (2, y)]); let l = vk::ImageSubresourceLayers { aspect_mask: COLOR, mip_level: 0, base_array_layer: 0, layer_count: 1 }; unsafe { self.dev.cmd_resolve_image(self.now.cmd, p, GENERAL, q, GENERAL, &[vk::ImageResolve { src_subresource: l, dst_subresource: l, extent: vk::Extent3D { width: s[0], height: s[1], depth: 1 }, ..Default::default() }]) } }
    pub fn enable(&mut self, cap: u32, on: bool) { match cap { 0x0BE2 => self.blend_on = on, 0x0B71 => self.depth_test = on, 0x0B44 => self.cull = on, 0x864F => self.clamp = on, 0x8037 => self.offset_on = on, _ => {} } }
    pub fn depth(&mut self, func: u32, write: i32) { if func != 0 { self.depth_func = func } if write >= 0 { self.depth_write = write != 0 } }
    pub fn offset(&mut self, slope: f32, units: f32) { self.offset = (slope, units) }
    pub fn blend(&mut self, f: [u32; 4]) { self.blend = f }

    // ---- programs
    pub fn program(&mut self, name: &str, compute: bool) -> Result<i32, String> {
        let kinds: &[(&str, vk::ShaderStageFlags)] = if compute { &[("comp", vk::ShaderStageFlags::COMPUTE)] } else { &[("vert", vk::ShaderStageFlags::VERTEX), ("frag", vk::ShaderStageFlags::FRAGMENT)] }; let mut stages = vec![]; let mut all: Vec<(spirv::Slot, vk::ShaderStageFlags)> = vec![];
        for &(ext, stage) in kinds { let p = self.spirv.join(format!("{name}.{ext}.spv")); let b = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?; let w: Vec<u32> = b.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
            for s in spirv::slots(&w) { if let Some(x) = all.iter_mut().find(|x| x.0.binding == s.binding) { x.1 |= stage; if x.0 != s { return Err(format!("binding {} means two things", s.binding)) } } else { all.push((s, stage)); } }
            stages.push((stage, unsafe { self.dev.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&w), None) }.map_err(err("shader"))?)); }
        let b: Vec<_> = all.iter().map(|(s, st)| vk::DescriptorSetLayoutBinding::default().binding(s.binding).descriptor_type(s.kind).descriptor_count(1).stage_flags(*st)).collect();
        let set = unsafe { self.dev.create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(&b), None) }.map_err(err("layout"))?; let sets = [set]; let layout = unsafe { self.dev.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().set_layouts(&sets), None) }.map_err(err("layout"))?;
        let mut pipe = vk::Pipeline::null(); if compute { let st = vk::PipelineShaderStageCreateInfo::default().stage(stages[0].0).module(stages[0].1).name(c"main"); pipe = unsafe { self.dev.create_compute_pipelines(self.cache, &[vk::ComputePipelineCreateInfo::default().stage(st).layout(layout)], None) }.map_err(|e| format!("pipeline {:?}", e.1))?[0]; }
        let p = Program { name: name.into(), stages, slots: all.iter().map(|x| x.0).collect(), set, layout, compute: pipe, drawing: HashMap::new(), loose: vec![0; 1024], loose_at: None }; let id = slot(&mut self.programs, &mut self.spare[3], p);
        // the combinations the game is known to draw with are built now, not in the middle of play
        for l in self.known.clone().lines() { let v: Vec<&str> = l.split('|').collect(); if v.len() == 6 && v[0] == name { let nums = |s: &str| s.split(',').filter(|x| !x.is_empty()).map(|x| x.parse::<i32>().unwrap_or(0)).collect::<Vec<_>>(); let b = nums(v[4]);
            let key = Drawing { color: nums(v[1]).into_iter().map(vk::Format::from_raw).collect(), depth: vk::Format::from_raw(nums(v[2])[0]), samples: nums(v[3])[0] as u32, blend: (b.len() == 4).then(|| [b[0] as u32, b[1] as u32, b[2] as u32, b[3] as u32]), clamp: v[5] == "1" }; self.pipeline(id, key); } }
        Ok(id)
    }
    pub fn use_program(&mut self, p: i32) { self.program = p }
    pub fn uniform(&mut self, p: i32, at: usize, v: &[u8]) { if let Some(p) = self.programs.get_mut(p as usize).and_then(|p| p.as_mut()) { let to = &mut p.loose[at..at + v.len()]; if to != v { to.copy_from_slice(v); p.loose_at = None; } } }
    fn drawing(&self, t: &Target) -> Drawing { Drawing { color: t.color.iter().map(|c| self.tex(c.0).format).collect(), depth: t.depth.map_or(vk::Format::UNDEFINED, |d| self.tex(d.0).format), samples: t.color.first().or(t.depth.as_ref()).map_or(1, |c| self.tex(c.0).samples), blend: self.blend_on.then_some(self.blend), clamp: self.clamp } }
    fn pipeline(&mut self, id: i32, key: Drawing) -> vk::Pipeline {
        let p = self.programs[id as usize].as_mut().expect("program"); if let Some(&v) = p.drawing.get(&key) { return v }
        let stages: Vec<_> = p.stages.iter().map(|s| vk::PipelineShaderStageCreateInfo::default().stage(s.0).module(s.1).name(c"main")).collect(); let vi = vk::PipelineVertexInputStateCreateInfo::default(); let ia = vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_LIST); let vp = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
        // rows count upwards as in OpenGL, which turns Vulkan's idea of clockwise around
        let rs = vk::PipelineRasterizationStateCreateInfo::default().polygon_mode(vk::PolygonMode::FILL).front_face(vk::FrontFace::CLOCKWISE).line_width(1.).depth_clamp_enable(key.clamp); let ms = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::from_raw(key.samples)); let ds = vk::PipelineDepthStencilStateCreateInfo::default();
        let b = key.blend.unwrap_or([1, 0, 1, 0]); let att = vk::PipelineColorBlendAttachmentState { blend_enable: key.blend.is_some() as u32, src_color_blend_factor: factor(b[0]), dst_color_blend_factor: factor(b[1]), color_blend_op: vk::BlendOp::ADD, src_alpha_blend_factor: factor(b[2]), dst_alpha_blend_factor: factor(b[3]), alpha_blend_op: vk::BlendOp::ADD, color_write_mask: vk::ColorComponentFlags::RGBA }; let atts = vec![att; key.color.len()]; let cb = vk::PipelineColorBlendStateCreateInfo::default().attachments(&atts);
        use vk::DynamicState as S; let dy = [S::VIEWPORT, S::SCISSOR, S::CULL_MODE, S::DEPTH_TEST_ENABLE, S::DEPTH_WRITE_ENABLE, S::DEPTH_COMPARE_OP, S::DEPTH_BIAS_ENABLE, S::DEPTH_BIAS]; let dy = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dy); let mut re = vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&key.color).depth_attachment_format(key.depth);
        let i = vk::GraphicsPipelineCreateInfo::default().stages(&stages).vertex_input_state(&vi).input_assembly_state(&ia).viewport_state(&vp).rasterization_state(&rs).multisample_state(&ms).depth_stencil_state(&ds).color_blend_state(&cb).dynamic_state(&dy).layout(p.layout).push_next(&mut re);
        let t = std::time::Instant::now(); let v = unsafe { self.dev.create_graphics_pipelines(self.cache, &[i], None) }.expect("pipeline")[0]; self.spent[4] += t.elapsed().as_nanos() as u64; p.drawing.insert(key, v); v
    }
    /// Collects whatever is bound for the current program into a descriptor set.
    fn resources(&mut self) { unsafe {
        let id = self.program as usize; let loose = self.programs[id].as_ref().expect("program").slots.iter().any(|s| s.binding == 1);
        if loose && self.programs[id].as_ref().unwrap().loose_at.is_none() { let (b, at, p) = self.staging(1024); let x = self.programs[id].as_mut().unwrap(); std::ptr::copy_nonoverlapping(x.loose.as_ptr(), p, 1024); x.loose_at = Some((self.now.value, b, at)); self.dirty = true; }
        if !self.dirty && self.set_of == self.program { return }
        let slots = self.programs[id].as_ref().unwrap().slots.clone(); let lay = [self.programs[id].as_ref().unwrap().set]; let at = self.programs[id].as_ref().unwrap().loose_at;
        let set = loop {
            if self.now.set_now == self.now.sets.len() { use vk::DescriptorType as T; let n = |ty, descriptor_count| vk::DescriptorPoolSize { ty, descriptor_count }; let s = [n(T::UNIFORM_BUFFER, 1024), n(T::STORAGE_BUFFER, 4096), n(T::STORAGE_IMAGE, 1024), n(T::COMBINED_IMAGE_SAMPLER, 16384)]; self.now.sets.push(self.dev.create_descriptor_pool(&vk::DescriptorPoolCreateInfo::default().max_sets(512).pool_sizes(&s), None).expect("sets")); }
            match self.dev.allocate_descriptor_sets(&vk::DescriptorSetAllocateInfo::default().descriptor_pool(self.now.sets[self.now.set_now]).set_layouts(&lay)) { Ok(s) => break s[0], Err(_) => self.now.set_now += 1 }
        };
        let mut bi = Vec::with_capacity(slots.len()); let mut ii = Vec::with_capacity(slots.len());
        for s in &slots { let (mut b, mut i) = (vk::DescriptorBufferInfo { buffer: vk::Buffer::null(), offset: 0, range: vk::WHOLE_SIZE }, vk::DescriptorImageInfo::default()); match s.binding {
            1 => { let (_, raw, o) = at.unwrap(); b = vk::DescriptorBufferInfo { buffer: raw, offset: o, range: 1024 } }
            0 | 10..=29 => { let (id, o, n) = if s.binding == 0 { self.frame_block } else { self.storage[s.binding as usize - 10] }; let x = self.buf(id); if x.raw != vk::Buffer::null() { b = vk::DescriptorBufferInfo { buffer: x.raw, offset: o, range: n } } }
            30..=39 => { let (t, l) = self.images[s.binding as usize - 30]; if t != 0 { i.image_view = self.part(t, l, 0, true); i.image_layout = GENERAL; } }
            k => { let t = self.units[k as usize - 40]; let fits = t != 0 && match self.tex(t).target { 0x806F => vk::ImageViewType::TYPE_3D, 0x8C1A => vk::ImageViewType::TYPE_2D_ARRAY, _ => vk::ImageViewType::TYPE_2D } == s.view; if fits { i.image_view = self.tex(t).view; i.sampler = self.sampler(t); } else { i.sampler = self.any_sampler(); } i.image_layout = GENERAL; } } bi.push([b]); ii.push([i]); }
        let w: Vec<_> = slots.iter().enumerate().map(|(k, s)| { let w = vk::WriteDescriptorSet::default().dst_set(set).dst_binding(s.binding).descriptor_type(s.kind); if s.kind == vk::DescriptorType::UNIFORM_BUFFER || s.kind == vk::DescriptorType::STORAGE_BUFFER { w.buffer_info(&bi[k]) } else { w.image_info(&ii[k]) } }).collect();
        self.dev.update_descriptor_sets(&w, &[]); self.spent[6] += 1; self.set = set; self.set_of = self.program; self.dirty = false;
    } }
    fn any_sampler(&mut self) -> vk::Sampler { let b = self.back; debug_assert!(self.null_ok); self.sampler(b) }

    // ---- work
    pub fn dispatch(&mut self, x: u32, y: u32, z: u32) { if x == 0 || y == 0 || z == 0 { return } self.enter(Phase::Compute); self.resources(); let p = self.programs[self.program as usize].as_ref().unwrap(); let at = vk::PipelineBindPoint::COMPUTE; unsafe { self.dev.cmd_bind_pipeline(self.now.cmd, at, p.compute); self.dev.cmd_bind_descriptor_sets(self.now.cmd, at, p.layout, 0, &[self.set], &[]); self.dev.cmd_dispatch(self.now.cmd, x, y, z); } }
    fn ready(&mut self) { self.spent[7] += 1; self.begin_draw(); self.resources(); let t = self.targets[self.target as usize].clone().unwrap(); let key = self.drawing(&t); let pipe = self.pipeline(self.program, key); let c = self.now.cmd; let at = vk::PipelineBindPoint::GRAPHICS; let layout = self.programs[self.program as usize].as_ref().unwrap().layout; unsafe {
        if self.bound.0 != pipe { self.dev.cmd_bind_pipeline(c, at, pipe); } if self.bound != (pipe, self.set) { self.dev.cmd_bind_descriptor_sets(c, at, layout, 0, &[self.set], &[]); self.bound = (pipe, self.set); }
        let v = self.viewport; self.dev.cmd_set_viewport(c, 0, &[vk::Viewport { x: v[0] as f32, y: v[1] as f32, width: v[2].max(1) as f32, height: v[3].max(1) as f32, min_depth: 0., max_depth: 1. }]); let deep = self.depth_test && t.depth.is_some(); self.dev.cmd_set_cull_mode(c, if self.cull { vk::CullModeFlags::BACK } else { vk::CullModeFlags::NONE });
        self.dev.cmd_set_depth_test_enable(c, deep); self.dev.cmd_set_depth_write_enable(c, deep && self.depth_write); self.dev.cmd_set_depth_compare_op(c, compare(self.depth_func)); self.dev.cmd_set_depth_bias_enable(c, self.offset_on); self.dev.cmd_set_depth_bias(c, self.offset.1, 0., self.offset.0); } }
    pub fn draw(&mut self, first: u32, count: u32) { self.ready(); unsafe { self.dev.cmd_draw(self.now.cmd, count, 1, first, 0) } }
    pub fn draw_many(&mut self, indexed: bool, at: u64, count_at: i64, most: u32, stride: u32) { if most == 0 { return } self.ready(); let c = self.now.cmd; let (cmds, counts) = (self.buf(self.indirect).raw, self.buf(self.counts).raw); unsafe {
        if indexed { let i = self.buf(self.elements).raw; self.dev.cmd_bind_index_buffer(c, i, 0, vk::IndexType::UINT32); }
        match (indexed, count_at >= 0) { (true, true) => self.dev.cmd_draw_indexed_indirect_count(c, cmds, at, counts, count_at as u64, most, stride), (true, false) => self.dev.cmd_draw_indexed_indirect(c, cmds, at, most, stride), (false, true) => self.dev.cmd_draw_indirect_count(c, cmds, at, counts, count_at as u64, most, stride), (false, false) => self.dev.cmd_draw_indirect(c, cmds, at, most, stride) } } }

    // ---- time
    pub fn stamp(&mut self, q: u32) { self.end_draw(); if self.phase == Phase::Draw { self.barrier(); self.phase = Phase::None; } unsafe { if self.stamp_batch[q as usize] != u64::MAX && self.stamp_batch[q as usize] > self.seen { self.collect(); if self.stamp_batch[q as usize] > self.seen { return } } self.dev.reset_query_pool(self.stamps, q, 1); self.dev.cmd_write_timestamp2(self.now.cmd, vk::PipelineStageFlags2::ALL_COMMANDS, self.stamps, q) } self.stamp_batch[q as usize] = self.now.value; }
    pub fn stamp_value(&mut self, q: u32) -> Option<i64> { let b = self.stamp_batch[q as usize]; if b == u64::MAX || b > self.seen { return None } let mut v = [0u64]; unsafe { self.dev.get_query_pool_results(self.stamps, q, &mut v, vk::QueryResultFlags::TYPE_64) }.ok()?; Some((v[0] as f64 * self.period) as i64) }

    // ---- the window
    pub fn hide(&mut self) { self.hidden = true }
    pub fn unit(&self, i: i32) -> i32 { self.units[i as usize] }
    pub fn texture_size(&self, t: i32, side: usize) -> i32 { self.textures.get(t as usize).and_then(|t| t.as_ref()).map_or(0, |t| t.size[side] as i32) }
    pub fn vsync(&mut self, on: bool) { if on != self.vsync { self.vsync = on; self.stale = true; } }
    fn chain(&mut self) -> bool { unsafe {
        self.stale = false; self.dev.device_wait_idle().ok(); let caps = match self.surface_fn.get_physical_device_surface_capabilities(self.gpu, self.surface) { Ok(c) => c, Err(_) => return false }; let size = caps.current_extent; if size.width == 0 || size.height == 0 { self.stale = true; return false }
        let old = self.chain.take(); let have = self.surface_fn.get_physical_device_surface_formats(self.gpu, self.surface).unwrap_or_default(); let f = have.iter().find(|f| matches!(f.format, vk::Format::B8G8R8A8_UNORM | vk::Format::R8G8B8A8_UNORM)).or(have.first()).copied().expect("window colours");
        let modes = self.surface_fn.get_physical_device_surface_present_modes(self.gpu, self.surface).unwrap_or_default(); let mode = if self.vsync { vk::PresentModeKHR::FIFO } else { *[vk::PresentModeKHR::MAILBOX, vk::PresentModeKHR::IMMEDIATE].iter().find(|m| modes.contains(m)).unwrap_or(&vk::PresentModeKHR::FIFO) };
        let n = (caps.min_image_count + 1).min(if caps.max_image_count == 0 { u32::MAX } else { caps.max_image_count }); let i = vk::SwapchainCreateInfoKHR::default().surface(self.surface).min_image_count(n).image_format(f.format).image_color_space(f.color_space).image_extent(size).image_array_layers(1).image_usage(vk::ImageUsageFlags::TRANSFER_DST).pre_transform(caps.current_transform).composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE).present_mode(mode).clipped(true).old_swapchain(old.as_ref().map_or(vk::SwapchainKHR::null(), |o| o.raw));
        let made = self.swap_fn.create_swapchain(&i, None); if let Some(o) = old { for s in o.ready { self.dev.destroy_semaphore(s, None); } self.swap_fn.destroy_swapchain(o.raw, None); } let Ok(raw) = made else { self.stale = true; return false }; let images = self.swap_fn.get_swapchain_images(raw).expect("window pictures"); let ready = images.iter().map(|_| self.dev.create_semaphore(&vk::SemaphoreCreateInfo::default(), None).expect("semaphore")).collect(); self.chain = Some(Swap { raw, images, ready, size }); true
    } }
    pub fn swap(&mut self) { unsafe {
        self.barrier(); self.phase = Phase::None;
        if self.hidden { self.submit(false, vk::Semaphore::null()); self.spent[5] += 1; self.pace(); return }
        if (self.stale || self.chain.is_none()) && !self.chain() { self.submit(false, vk::Semaphore::null()); self.pace(); return }
        let (raw, size) = { let c = self.chain.as_ref().unwrap(); (c.raw, c.size) };
        let t = std::time::Instant::now(); let got = self.swap_fn.acquire_next_image(raw, 1_000_000_000, self.now.acquire, vk::Fence::null()); self.spent[0] += t.elapsed().as_nanos() as u64; self.spent[5] += 1;
        let k = match got.or_else(|e| Err::<(u32, bool), _>(e)) { Ok((k, worse)) => { self.stale |= worse; k as usize } Err(_) => { self.stale = true; self.submit(false, vk::Semaphore::null()); self.pace(); return } };
        let (img, ready) = { let c = self.chain.as_ref().unwrap(); (c.images[k], c.ready[k]) }; let all = vk::PipelineStageFlags2::ALL_COMMANDS; let r = vk::ImageSubresourceRange { aspect_mask: COLOR, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1 }; let turn = |a, b| vk::ImageMemoryBarrier2::default().image(img).src_stage_mask(all).src_access_mask(vk::AccessFlags2::MEMORY_WRITE).dst_stage_mask(all).dst_access_mask(vk::AccessFlags2::MEMORY_WRITE | vk::AccessFlags2::MEMORY_READ).old_layout(a).new_layout(b).src_queue_family_index(vk::QUEUE_FAMILY_IGNORED).dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED).subresource_range(r);
        let b = [turn(vk::ImageLayout::UNDEFINED, GENERAL)]; self.dev.cmd_pipeline_barrier2(self.now.cmd, &vk::DependencyInfo::default().image_memory_barriers(&b)); let l = vk::ImageSubresourceLayers { aspect_mask: COLOR, mip_level: 0, base_array_layer: 0, layer_count: 1 }; let (from, s) = { let x = self.tex(self.back); (x.raw, x.size) };
        let o = |x: i32, y: i32, z| vk::Offset3D { x, y, z }; let blit = [vk::ImageBlit { src_subresource: l, src_offsets: [o(0, s[1] as i32, 0), o(s[0] as i32, 0, 1)], dst_subresource: l, dst_offsets: [o(0, 0, 0), o(size.width as i32, size.height as i32, 1)] }]; self.dev.cmd_blit_image(self.now.cmd, from, GENERAL, img, GENERAL, &blit, vk::Filter::NEAREST);
        let b = [turn(GENERAL, vk::ImageLayout::PRESENT_SRC_KHR)]; self.dev.cmd_pipeline_barrier2(self.now.cmd, &vk::DependencyInfo::default().image_memory_barriers(&b)); let t = std::time::Instant::now(); self.submit(true, ready); self.spent[1] += t.elapsed().as_nanos() as u64; let t = std::time::Instant::now();
        let (w, c, n) = ([ready], [raw], [k as u32]); match self.swap_fn.queue_present(self.queue, &vk::PresentInfoKHR::default().wait_semaphores(&w).swapchains(&c).image_indices(&n)) { Ok(false) => {} _ => self.stale = true } self.spent[2] += t.elapsed().as_nanos() as u64; self.pace();
    } }
    /// Never more than two frames ahead of the graphics card.
    fn pace(&mut self) { let v = self.now.value; let t = std::time::Instant::now(); if v > 3 { self.wait(v - 3, false, 2_000_000_000); } self.spent[3] += t.elapsed().as_nanos() as u64; }
    /// With HP_VK_PIPELINES set, writes what was drawn with, in the form of vulkan/shaders/pipelines.txt.
    fn learn(&self) { let Some(to) = std::env::var_os("HP_VK_PIPELINES") else { return }; let j = |v: Vec<i32>| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","); let mut l: Vec<String> = self.programs.iter().flatten().flat_map(|p| p.drawing.keys().map(move |k| format!("{}|{}|{}|{}|{}|{}", p.name, j(k.color.iter().map(|c| c.as_raw()).collect()), k.depth.as_raw(), k.samples, j(k.blend.map_or(vec![], |b| b.iter().map(|x| *x as i32).collect())), k.clamp as i32))).collect(); l.sort(); std::fs::write(to, l.join("\n") + "\n").ok(); }
    pub fn stop(&mut self) { self.learn(); unsafe { self.end_draw(); self.dev.device_wait_idle().ok(); if let Some(c) = self.chain.take() { for s in c.ready { self.dev.destroy_semaphore(s, None); } self.swap_fn.destroy_swapchain(c.raw, None); } self.surface_fn.destroy_surface(self.surface, None); /* the driver frees the rest with the process */ } }
}
