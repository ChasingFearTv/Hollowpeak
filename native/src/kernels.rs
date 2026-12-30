//! Loaded by the isolated Java adapter. The pure kernels share no JVM state.
mod noise;
mod column_prep;
mod terrain_finish;
mod terrain_material;

mod density_field;
mod ground_chunk;
// Reject mixed bridge/DLL versions before an incompatible buffer layout is used.
#[unsafe(no_mangle)]
extern "C" fn kernel_abi() -> i32 { 44 }
// Java adapter owns the compact lattice buffer. No expanded chunk-sized field array.
#[unsafe(no_mangle)]
unsafe extern "C" fn compact_columns(seed:i32,x:i32,z:i32,h:i32,out:*mut [f64;4]) {
    let h=h as usize;
    let nodes=unsafe{std::slice::from_raw_parts_mut(out,density_field::LATTICE_NODES*h)};
    noise::Noise::new(seed).lattice(x,z,h,nodes);
}
#[unsafe(no_mangle)]
unsafe extern "C" fn column_fields(ci:i32,h:i32,nodes:*const [f64;4],out:*mut f64) {
    let h=h as usize;
    unsafe { density_field::interpolate(std::slice::from_raw_parts(nodes,density_field::LATTICE_NODES*h),h,ci as usize,std::slice::from_raw_parts_mut(out,4*h)); }
}

// hp.Mesher.spread, with the same six-neighbour order and padded 64x512x64 region.
const N: usize = 64 * 64 * 512;
fn flood(r: &[u16], op: &[u8], a: &mut [u8], queue: &mut std::collections::VecDeque<i32>) {
    while let Some(i) = queue.pop_front() {
        let i = i as usize;
        let l = a[i].saturating_sub(1);
        if l == 0 {
            continue;
        }
        let mut push = |j: usize| {
            if a[j] < l && op[r[j] as usize] == 0 {
                a[j] = l;
                queue.push_back(j as i32)
            }
        };
        if i % 512 < 511 {
            push(i + 1)
        }
        if i % 512 > 0 {
            push(i - 1)
        }
        if i / 512 % 64 > 0 {
            push(i - 512)
        }
        if i / 512 % 64 < 63 {
            push(i + 512)
        }
        if i >= 32768 {
            push(i - 32768)
        }
        if i < N - 32768 {
            push(i + 32768)
        }
    }
}

// Mesher.light. The isolated adapter checks extents and pins disjoint arrays.
#[unsafe(no_mangle)]
unsafe extern "C" fn illuminate(
    region: *const u16,
    tables: *const u8,
    sky: *mut u8,
    warm: *mut u8,
    cool: *mut u8,
    top: *mut i32,
    low: *mut i32,
) {
    let (r, t, sky, warm, cool, top, low) = unsafe {
        use std::slice::{from_raw_parts as read, from_raw_parts_mut as write};
        (
            read(region, N),
            read(tables, 65536 + 768),
            write(sky, N),
            write(warm, N),
            write(cool, N),
            write(top, 4096),
            write(low, 4096),
        )
    };
    let (opaque, t) = t.split_at(65536);
    let (attenuation, emit) = t.split_at(256);
    let solid = |i: usize| opaque[r[i] as usize] != 0;
    let mut sources = Vec::new();
    sky.fill(0);
    for c in 0usize..4096 {
        let base = c * 512;
        let mut y = 512;
        while y > 0 && r[base + y - 1] == 0 {
            y -= 1
        }
        top[c] = y as i32 - 1;
        sky[base + y..base + 512].fill(15);
        let mut value = 15u8;
        while y > 0 {
            let i = base + y - 1;
            if solid(i) {
                break;
            }
            value = value.saturating_sub(attenuation[r[i] as u8 as usize]);
            if value == 0 {
                break;
            }
            sky[i] = value;
            y -= 1;
        }
        low[c] = y as i32;
        // Java q is the highest remaining cell, y is one past it.
        while y > 129 {
            while y > 129 && solid(base + y - 1) {
                y -= 1
            }
            let end = y;
            while y > 89 && !solid(base + y - 1) {
                y -= 1
            }
            if end - y >= 26 {
                sky[base + y..base + end].fill(11)
            }
        }
        for off in (0..=top[c]).rev() {
            let i = base + off as usize;
            let id = r[i] as u8 as usize;
            if id > 15 && (emit[id] | emit[256 + id]) != 0 {
                sources.push((i, id))
            }
        }
    }
    let mut seeds = std::collections::VecDeque::new();
    for c in 0usize..4096 {
        let x = c % 64;
        let z = c / 64;
        let mut neighbors = [0; 4];
        let mut n = 0;
        for (ok, other) in [
            (x > 0, c.wrapping_sub(1)),
            (x < 63, c + 1),
            (z > 0, c.wrapping_sub(64)),
            (z < 63, c + 64),
        ] {
            if ok {
                neighbors[n] = other;
                n += 1;
            }
        }
        let neighbors = &neighbors[..n];
        let end = neighbors.iter().map(|&j| top[j]).max().unwrap();
        for y in low[c]..=end {
            let i = c * 512 + y as usize;
            let v = sky[i].saturating_sub(1);
            if v > 0
                && neighbors.iter().any(|j| {
                    let b = j * 512 + y as usize;
                    sky[b] < v && !solid(b)
                })
            {
                seeds.push_back(i as i32)
            }
        }
    }
    flood(r, opaque, sky, &mut seeds);
    for (dst, strength) in [(warm, &emit[..256]), (cool, &emit[256..])] {
        dst.fill(0);
        seeds.clear();
        for &(i, id) in &sources {
            if strength[id] != 0 {
                dst[i] = strength[id];
                seeds.push_back(i as i32)
            }
        }
        flood(r, opaque, dst, &mut seeds)
    }
}

thread_local! {
 static FIELD:std::cell::RefCell<Option<(i32,noise::Noise)>>=const{std::cell::RefCell::new(None)};
}
// Gen.generate, up to the separate floating island union. Kernels.java pins
// buffers for the call and checks the column, field and output dimensions.
#[unsafe(no_mangle)]
unsafe extern "C" fn compact_density(
    seed: i32,
    x: i32,
    z: i32,
    ci: i32,
    h: i32,
    count: i32,
    fields: *const f64,
    params: *const f64,
    nchs: i32,
    chasms: *const f64,
    out: *mut f64,
    ext: *mut u8,
) {
    let (h,count)=(h as usize,count as usize);
    let mut f=[0.;4*density_field::MAX_NY];
    let f=&mut f[..4*h];
    let nodes=unsafe{std::slice::from_raw_parts(fields.cast::<[f64;4]>(),density_field::LATTICE_NODES*h)};
    density_field::interpolate(nodes,h,ci as usize,f);
    FIELD.with_borrow_mut(|cache| {
        if cache.as_ref().map(|v|v.0)!=Some(seed){*cache=Some((seed,noise::Noise::new(seed)));}
        unsafe{density_field::fill(&cache.as_ref().unwrap().1,x,z,h,f,&*params.cast::<[f64;9]>(),
            std::slice::from_raw_parts(chasms.cast::<[f64;3]>(),nchs as usize),
            std::slice::from_raw_parts_mut(out,count),std::slice::from_raw_parts_mut(ext,count));}
    });
}

// One complete terrestrial chunk, with caller-owned outputs. Java validates all
// buffer extents before entering the ABI. This uses the same pure functions as
// the island fallback, not a second density/material algorithm.
thread_local! {
    static GROUND:std::cell::RefCell<ground_chunk::Scratch>=std::cell::RefCell::new(ground_chunk::Scratch::default());
}
#[unsafe(no_mangle)]
unsafe extern "C" fn ground_chunk_stage(seed:i32,x:i32,z:i32,yg:i32,ny:i32,nchs:i32,
    params:*const [f64;20],flow:*const [f64;2],hold:*const i32,chs:*const [f64;3],t:*mut u16,d:*mut i8,
    map:*mut u8,walls:*mut i32,mat:*const i32,tint:*mut u8,bio:*mut u8,level:*mut i16,
    fx:*mut i8,fz:*mut i8,foam:*mut u8,count:*mut i32) {
    GROUND.with_borrow_mut(|scratch| unsafe {
        use std::slice::{from_raw_parts as read,from_raw_parts_mut as write};
        *count=scratch.generate(ground_chunk::Input{seed,origin:[x,z],top:yg as usize,ny:ny as usize,
            columns:read(params,1024),flow:read(flow,1024),hold:read(hold,1024),chasms:read(chs,nchs as usize),mat:read(mat,768)},
            ground_chunk::Output{cells:write(t,524288),density:write(d,524288),map:write(map,3072),walls:write(walls,8192),
            tint:write(tint,3072),bio:write(bio,1024),level:write(level,1024),flow_x:write(fx,1024),flow_z:write(fz,1024),foam:write(foam,1024)}) as i32;
    });
}

// Fixed-size buffers are validated in Kernels.java. No ownership crosses the ABI.
#[unsafe(no_mangle)]
unsafe extern "C" fn ore_stage(t: *mut u16, walls: *const i32, count: i32, seed: i32, flags: i32) {
    unsafe {
        terrain_finish::ores(std::slice::from_raw_parts_mut(t, terrain_finish::VOX),
            std::slice::from_raw_parts(walls, count as usize), seed, flags as u32);
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn seal_stage(t: *mut u16, d: *mut i8, level: *const i16, water: *const f64, kind: *const u8) {
    unsafe {
        terrain_finish::seal_banks(std::slice::from_raw_parts_mut(t, terrain_finish::VOX),
            std::slice::from_raw_parts_mut(d, terrain_finish::VOX), std::slice::from_raw_parts(level, 1024),
            std::slice::from_raw_parts(water, 34*34*2), std::slice::from_raw_parts(kind, 256));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn pack_stage(t: *const u16, d: *const i8, out: *mut u8, length: *mut i32) {
    unsafe {
        *length = terrain_finish::pack(std::slice::from_raw_parts(t, terrain_finish::VOX),
            std::slice::from_raw_parts(d, terrain_finish::VOX), std::slice::from_raw_parts_mut(out, terrain_finish::PACK_CAPACITY)) as i32;
    }
}

// Per-column scratch is checked and owned by the Java adapter. No retained pointers.
#[unsafe(no_mangle)]
unsafe extern "C" fn classify_stage(seed:i32,x:i32,z:i32,yg:i32,ytop:i32,p:*const f64,
    raw:*const f64,ext:*const u8,t:*mut u16,d:*mut i8,map:*mut u8,walls:*mut i32,
    mat:*const i32,count:*mut i32,islands:*const [f64;7]) {
    unsafe {
        FIELD.with_borrow_mut(|cache| {
            if cache.as_ref().map(|v|v.0)!=Some(seed) {*cache=Some((seed,noise::Noise::new(seed)));}
            *count=terrain_material::classify(&cache.as_ref().unwrap().1,f64::from(x),f64::from(z),
                yg as usize,ytop as usize,&*p.cast::<[f64;20]>(),std::slice::from_raw_parts(raw,514),
                std::slice::from_raw_parts(ext,514),std::slice::from_raw_parts_mut(t,512),
                std::slice::from_raw_parts_mut(d,512),std::slice::from_raw_parts_mut(map,3),
                std::slice::from_raw_parts_mut(walls,512),std::slice::from_raw_parts(mat,768),seed,std::slice::from_raw_parts(islands,512)) as i32;
        });
    }
}

// CP05 pure base-land and mesh preparation. Java validates all extents and
// pins disjoint arrays. The base-land backend is still a qualification option.
mod terrain_base;
mod column_grid;
mod drainage;
mod drainage_cache;
mod river_profile;
mod river_segments;
mod springs;
mod world_hash;
mod mesh_stage;
mod ground;
mod cube;
mod river;
thread_local! {
    static BASE_LAND:std::cell::RefCell<Option<(i32,terrain_base::BaseLand)>>=const{std::cell::RefCell::new(None)};
}
#[unsafe(no_mangle)]
// frontier: 0 Classic, 1 Frontier, 2 Ecology. Ecology receives the blended tree
// cover without local variation; Kernels.climate finishes it with Java's rules.
unsafe extern "C" fn base_land(seed:i32,x:f64,z:f64,style:i32,frontier:i32,out:*mut f64) {
    BASE_LAND.with_borrow_mut(|cache| {
        if cache.as_ref().map(|v|v.0)!=Some(seed){*cache=Some((seed,terrain_base::BaseLand::new(seed)));}
        let land=&mut cache.as_mut().unwrap().1;
        let mut a=land.land(x,z,style as usize,frontier!=0);
        if frontier==2 {a[12]=land.trees;}
        unsafe{*out.cast::<[f64;14]>()=a;}
    });
}
// Java validates the fixed output window, row slices and segment layout.
#[unsafe(no_mangle)]
unsafe extern "C" fn base_land_grid(seed:i32,x:i32,z:i32,style:i32,frontier:i32,out:*mut [[f64;14];column_grid::COUNT]) {
    BASE_LAND.with_borrow_mut(|cache| {
        if cache.as_ref().map(|v|v.0)!=Some(seed){*cache=Some((seed,terrain_base::BaseLand::new(seed)));}
        column_grid::base(&mut cache.as_mut().unwrap().1,[x,z],style as usize,frontier,unsafe{&mut *out});
    });
}
#[derive(Default)]
struct DrainageState { search: drainage::Search, heights: drainage_cache::HeightCache }
thread_local! {
    static DRAINAGE: std::cell::RefCell<DrainageState> = std::cell::RefCell::new(DrainageState::default());
}
#[unsafe(no_mangle)]
unsafe extern "C" fn drainage_height_block(seed:i32,bx:i32,bz:i32,style:i32,frontier:i32,out:*mut [f32;column_grid::DRAIN_COUNT]) {
    BASE_LAND.with_borrow_mut(|cache| {
        if cache.as_ref().map(|v|v.0)!=Some(seed){*cache=Some((seed,terrain_base::BaseLand::new(seed)));}
        DRAINAGE.with_borrow_mut(|d| {
            let block=d.heights.block(&mut cache.as_mut().unwrap().1,(seed,style as usize,frontier!=0),[bx,bz]);
            unsafe { (*out).copy_from_slice(block); }
        });
    });
}
// Same prepared-height provider as drainage_height_block, no JNI callbacks or retained pointers.
#[unsafe(no_mangle)]
unsafe extern "C" fn drainage_search(seed:i32,x:i32,z:i32,style:i32,frontier:i32,out:*mut [i32;drainage::WORDS]) {
    BASE_LAND.with_borrow_mut(|cache| {
        if cache.as_ref().map(|v|v.0)!=Some(seed){*cache=Some((seed,terrain_base::BaseLand::new(seed)));}
        let land=&mut cache.as_mut().unwrap().1;
        DRAINAGE.with_borrow_mut(|state| {
            let DrainageState {search,heights}=state;
            search.run([x,z], |p| heights.height(land,(seed,style as usize,frontier!=0),p),unsafe{&mut *out});
        });
    });
}
#[unsafe(no_mangle)]
unsafe extern "C" fn spring_candidates(seed:i32,gx:i32,gz:i32,style:i32,frontier:i32,out:*mut [i32;springs::WORDS]) {
    BASE_LAND.with_borrow_mut(|cache| {
        if cache.as_ref().map(|v|v.0)!=Some(seed){*cache=Some((seed,terrain_base::BaseLand::new(seed)));}
        springs::select(&mut cache.as_mut().unwrap().1,seed,gx,gz,style as usize,frontier!=0,unsafe{&mut *out});
    });
}
#[unsafe(no_mangle)]
unsafe extern "C" fn river_shape_grid(seed:i32,x:i32,z:i32,start:i32,count:i32,segments:i32,
                                      tile:*const river::Segment,base:*const [f64;14],out:*mut [f64;10]) {
    let (tile,base,out)=unsafe{(
        std::slice::from_raw_parts(tile,segments as usize),
        std::slice::from_raw_parts(base,count as usize),
        std::slice::from_raw_parts_mut(out,count as usize))};
    FIELD.with_borrow_mut(|cache| {
        if cache.as_ref().map(|v|v.0)!=Some(seed){*cache=Some((seed,noise::Noise::new(seed)));}
        column_grid::rivers(&cache.as_ref().unwrap().1,[x,z],start as usize,base,tile,out);
    });
}
#[unsafe(no_mangle)]
unsafe extern "C" fn mesh_density(r:*const u16,rd:*const i8,kind:*const u8,full:*const u8,ymax:i32,ed:*mut f32) {
    unsafe {use std::slice::{from_raw_parts as read,from_raw_parts_mut as write};
        mesh_stage::density_window(read(r,mesh_stage::REGION),read(rd,mesh_stage::REGION),read(kind,65536),read(full,65536),ymax as usize,write(ed,mesh_stage::WINDOW));}
}
#[unsafe(no_mangle)]
unsafe extern "C" fn mesh_light(r:*const u16,op:*const u8,sky:*const u8,warm:*const u8,cool:*const u8,top:*const i32,out:*mut u16) {
    unsafe{use std::slice::{from_raw_parts as read,from_raw_parts_mut as write};let n=mesh_stage::REGION;
        mesh_stage::packed_light(read(r,n),read(op,65536),read(sky,n),read(warm,n),read(cool,n),read(top,4096),write(out,mesh_stage::LIGHT));}
}
#[unsafe(no_mangle)]
unsafe extern "C" fn mesh_vertices(r:*const u16,rd:*const i8,kind:*const u8,ed:*const f32,ymax:i32,ids:*mut i32,out:*mut f64,count:*mut i32) {
    unsafe{use std::slice::{from_raw_parts as read,from_raw_parts_mut as write};let n=mesh_stage::REGION;let cap=mesh_stage::CAPACITY;
        *count=mesh_stage::surface_vertices(read(r,n),read(rd,n),read(kind,65536),read(ed,mesh_stage::WINDOW),ymax as usize,write(ids,cap),write(out,cap*6)).map_or(-1,|n|n as i32);}
}

mod trees;
mod grove;
mod plants;
mod outcrops;
mod islands;
// The Java adapter pins 4096 ordered x,y,z,block tuples. On overflow
// discard the whole result and let Gen use its original implementation.
#[unsafe(no_mangle)]
unsafe extern "C" fn grow_tree(kind:i32,seed:i32,x:i32,y:i32,z:i32,output:*mut i32,length:*mut i32,density:*mut f64){
    let buf=unsafe { std::slice::from_raw_parts_mut(output.cast::<[i32;4]>(),4096) };
    let mut len=0;
    if (0..18).contains(&kind){
        trees::grow(kind,seed,&mut |[x,y,z],id|{
            if let Some(row)=buf.get_mut(len){*row=[x,y,z,id]}
            len+=1;
        });
    }
    if (18..=21).contains(&kind){
        let values=unsafe {std::slice::from_raw_parts_mut(density,4096)};
        outcrops::draw(kind,seed,[x,y,z],|[a,b,c],id,d|{
            if let Some(row)=buf.get_mut(len){*row=[a,b,c,id];values[len]=d;}
            len+=1;
        });
    }
    unsafe { *length=if len>buf.len()||len==0{-1}else{len as i32}; }
}

mod mesh_output;
// Java pins the nine distinct chunk arrays, canonical tables and output arrays.
// No JVM-owned pointer is retained after either call. Empty mesh arrays are
// handled without constructing a slice from a possibly null pointer.
#[unsafe(no_mangle)]
unsafe extern "C" fn resolve_output(
    a0:*const u16,a1:*const u16,a2:*const u16,a3:*const u16,a4:*const u16,a5:*const u16,a6:*const u16,a7:*const u16,a8:*const u16,
    v:*mut u32,nv:i32,l:*mut u32,nl:i32,mapping:*const u8,ground:*const u8,status:*mut i32,
) {
    unsafe {
        let area=[a0,a1,a2,a3,a4,a5,a6,a7,a8].map(|p|std::slice::from_raw_parts(p,mesh_output::CELLS));
        let v=if nv==0 {&mut []}else{std::slice::from_raw_parts_mut(v,nv as usize)};
        let l=if nl==0 {&mut []}else{std::slice::from_raw_parts_mut(l,nl as usize)};
        *status=i32::from(mesh_output::resolve(&area,v,l,&*mapping.cast::<[u8;144]>(),&*ground.cast::<[u8;256]>()));
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn instance_output(
    a0:*const u16,a1:*const u16,a2:*const u16,a3:*const u16,a4:*const u16,a5:*const u16,a6:*const u16,a7:*const u16,a8:*const u16,
    light:*const u16,flags:*const u8,full:*const u8,tops:*const f32,turns:*const u32,x:i32,z:i32,out:*mut u32,cap:i32,count:*mut i32,
) {
    unsafe {
        let area=[a0,a1,a2,a3,a4,a5,a6,a7,a8].map(|p|std::slice::from_raw_parts(p,mesh_output::CELLS));
        *count=mesh_output::instances(&area,std::slice::from_raw_parts(light,mesh_output::CELLS),std::slice::from_raw_parts(flags,65536),
            std::slice::from_raw_parts(full,65536),&*tops.cast::<[f32;256]>(),&*turns.cast::<[u32;4]>(),[x,z],std::slice::from_raw_parts_mut(out,cap as usize)) as i32;
    }
}

mod mesh_detail;
// SAFETY: Java checks array lengths and disjointness; no pointer survives a call.
#[unsafe(no_mangle)]
unsafe extern "C" fn mesh_grass(cx:i32, cz:i32, cubic:i32, packed:*const u32, coords:*const f32, vertices:i32, patches:*const u32, patch_words:i32, out:*mut u32, capacity:i32) -> i32 {
    if vertices <= 0 || patch_words <= 0 || capacity < 0 { return -1; }
    let (v,f,p,o) = unsafe {
        (std::slice::from_raw_parts(packed,vertices as usize*7),std::slice::from_raw_parts(coords,vertices as usize*6),
         std::slice::from_raw_parts(patches,patch_words as usize),std::slice::from_raw_parts_mut(out,capacity as usize))
    };
    mesh_detail::grass(cx,cz,cubic!=0,v,f,p,o).map_or(-1,|n|n as i32)
}
#[unsafe(no_mangle)]
unsafe extern "C" fn mesh_shuffle_leaves(cx:i32,cz:i32,words:*mut u32,count:i32) -> i32 {
    if count <= 0 {return -1;}
    i32::from(mesh_detail::shuffle_leaves(cx,cz,unsafe{std::slice::from_raw_parts_mut(words,count as usize)}))
}
#[unsafe(no_mangle)]
unsafe extern "C" fn mesh_water_tile(tile:i32,blocks:*const u16,level:*const i16,fx:*const i8,fz:*const i8,foam:*const u8,lv:*mut f32,ox:*mut f32,oz:*mut f32,of:*mut f32) -> i32 {
    if !(0..9).contains(&tile) {return -1;}
    unsafe {
        use std::slice::{from_raw_parts as read,from_raw_parts_mut as write};
        i32::from(mesh_detail::water_tile(tile as usize,read(blocks,524288),read(level,1024),read(fx,1024),read(fz,1024),read(foam,1024),[write(lv,4096),write(ox,4096),write(oz,4096),write(of,4096)]))
    }
}

mod water_mesh;
// SAFETY: Kernels.java validates fixed extents and owns distinct output arrays.
#[unsafe(no_mangle)]
unsafe extern "C" fn mesh_water_surfaces(cubic:i32, blocks:*const u16, density:*const i8, kind:*const u8, top:*const i32, lv:*const f32, fx:*const f32, fz:*const f32, foam:*const f32, surfaces:*mut f64, fluid:*mut u8) -> i32 {
    unsafe {
        use std::slice::{from_raw_parts as read,from_raw_parts_mut as write};
        i32::from(water_mesh::prepare(cubic!=0,read(blocks,N),read(density,N),read(kind,65536),read(top,4096),[read(lv,4096),read(fx,4096),read(fz,4096),read(foam,4096)],write(surfaces,water_mesh::SURFACE_WORDS),write(fluid,512)))
    }
}

mod mesh_finish;
// All counts are words, not bytes. The Java adapter checks extents before
// pinning arrays. Zero-length Java arrays need no pointer dereference.
unsafe fn finish_read<'a>(p: *const u32, n: usize) -> &'a [u32] {
    if n == 0 { &[] } else { unsafe { std::slice::from_raw_parts(p, n) } }
}
unsafe fn finish_write<'a>(p: *mut u32, n: usize) -> &'a mut [u32] {
    if n == 0 { &mut [] } else { unsafe { std::slice::from_raw_parts_mut(p, n) } }
}
fn finish_extents(v: i32, s: i32, c: i32, w: i32) -> Option<[usize; 4]> {
    let lengths = [v,s,c,w];
    if lengths.iter().any(|&x| x < 0 || x as usize > 2 * mesh_finish::MAX_WIRE_WORDS) { return None; }
    let n = lengths.map(|x| x as usize);
    (n[0].is_multiple_of(7) && n[1..].iter().all(|x| x.is_multiple_of(3))).then_some(n)
}
// SAFETY: each pointer refers to a distinct, live array with the checked
// extent. Inputs are read-only; Java retains ownership of all scratch/output.
#[unsafe(no_mangle)]
unsafe extern "C" fn mesh_finish_plan(shallow: i32, v: *const u32, vn: i32, s: *const u32, sn: i32, c: *const u32, cn: i32, w: *const u32, wn: i32, maps: *mut u32, counts: *mut u32) -> i32 {
    let Some(n) = finish_extents(vn,sn,cn,wn) else { return 0; };
    unsafe {
        let Some(plan) = mesh_finish::plan(shallow != 0, finish_read(v,n[0]), [finish_read(s,n[1]),finish_read(c,n[2]),finish_read(w,n[3])],finish_write(maps,2*(n[0]/7))) else { return 0; };
        finish_write(counts,4).copy_from_slice(&plan);
    }
    1
}
#[unsafe(no_mangle)]
unsafe extern "C" fn mesh_finish_emit(shallow: i32, v: *const u32, vn: i32, s: *const u32, sn: i32, c: *const u32, cn: i32, w: *const u32, wn: i32, maps: *const u32, counts: *const u32, dv: *mut u32, di: *mut u32, ev: *mut u32, ei: *mut u32) -> i32 {
    let Some(n) = finish_extents(vn,sn,cn,wn) else { return 0; };
    unsafe {
        let p: [u32;4] = finish_read(counts,4).try_into().unwrap();
        let q = p.map(|x| x as usize);
        // Check derived lengths before constructing output slices.
        let max = mesh_finish::MAX_WIRE_WORDS;
        if q[0] > max/7 || q[2] > max/7 || q[1] > max || q[3] > max || q[1]+n[2]+n[3] > max { return 0; }
        i32::from(mesh_finish::emit(shallow != 0,finish_read(v,n[0]),[finish_read(s,n[1]),finish_read(c,n[2]),finish_read(w,n[3])],finish_read(maps,2*(n[0]/7)),p,[finish_write(dv,q[0]*7),finish_write(ev,q[2]*7)],[finish_write(di,q[1]+n[2]+n[3]),finish_write(ei,q[3])]))
    }
}

mod water_emit;
// SAFETY: Java validates fixed array extents and disjoint mutable buffers.
#[unsafe(no_mangle)]
unsafe extern "C" fn mesh_water_emit(blocks:*const u16, opaque:*const u8, sky:*const u8, warm:*const u8, cool:*const u8, surfaces:*const f64, words:*mut u32, coords:*mut f32, last:*mut f64) -> i32 {
    unsafe {
        use std::slice::{from_raw_parts as read, from_raw_parts_mut as write};
        i32::from(water_emit::emit(read(blocks,N),read(opaque,65536),[read(sky,N),read(warm,N),read(cool,N)],read(surfaces,16384),write(words,water_emit::WORDS),write(coords,water_emit::COORDS),write(last,water_emit::LIGHTS)))
    }
}

// The Java adapter validates finite, disjoint arrays and the node count before pinning.
#[unsafe(no_mangle)]
unsafe extern "C" fn river_profile_plan(seed:i32,count:i32,ids:*const i64,len:*const f64,level:*mut f64,great:*mut f64,wide:*mut f64,along:*mut f64) {
    let n=count as usize;
    if n==0 || n>river_profile::MAX_NODES { return; }
    unsafe { river_profile::plan(seed,std::slice::from_raw_parts(ids,n),std::slice::from_raw_parts(len,n),std::slice::from_raw_parts_mut(level,n),std::slice::from_raw_parts_mut(great,n),std::slice::from_raw_parts_mut(wide,n),std::slice::from_raw_parts_mut(along,n)); }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn river_segment_emit(edges:i32,cap:i32,input:*const f64,out:*mut i32) {
    let n=edges as usize;let c=cap as usize;
    if n>river_segments::MAX_EDGES || c>river_segments::MAX_SEGMENTS || input.is_null() || out.is_null() {return;}
    unsafe {river_segments::emit(std::slice::from_raw_parts(input,n*river_segments::INPUT),std::slice::from_raw_parts_mut(out,1+c*river_segments::OUTPUT));}
}
