//! Loaded by the isolated Java adapter. The pure kernels share no JVM state.
mod noise;
mod column_prep;
mod terrain_finish;
mod terrain_material;

// SAFETY: Kernels.java checks all buffer sizes and pins distinct arrays for the call.
#[unsafe(no_mangle)]
unsafe extern "C" fn columns(seed: i32, x: i32, z: i32, h: i32, out: *mut f64) {
    let h = h as usize;
    let dst = unsafe { std::slice::from_raw_parts_mut(out, 1024 * 4 * h) };
    let mut nodes = vec![[0.; 4]; 81 * h];
    noise::Noise::new(seed).lattice(x, z, h, &mut nodes);
    for (c, column) in dst.chunks_exact_mut(4 * h).enumerate() {
        let (x, z) = (c % 32, c / 32);
        let u = ((x % 4) as f64 + 0.5) / 4.;
        let v = ((z % 4) as f64 + 0.5) / 4.;
        let b = (x / 4 + z / 4 * 9) * h;
        for k in 0..h {
            let i = b + k;
            for q in 0..4 {
                column[q * h + k] = nodes[i][q] * ((1. - u) * (1. - v))
                    + nodes[i + h][q] * (u * (1. - v))
                    + nodes[i + 9 * h][q] * ((1. - u) * v)
                    + nodes[i + 10 * h][q] * (u * v);
            }
        }
    }
}

// hp.Mesher.spread, with the same six-neighbour order and padded 64x512x64 region.
const N: usize = 64 * 64 * 512;
fn flood(r: &[u16], op: &[u8], a: &mut [u8], seeds: &[i32]) {
    let mut queue = std::collections::VecDeque::from(seeds.to_vec());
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
    let mut seeds = Vec::new();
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
                seeds.push(i as i32)
            }
        }
    }
    flood(r, opaque, sky, &seeds);
    for (dst, strength) in [(warm, &emit[..256]), (cool, &emit[256..])] {
        dst.fill(0);
        seeds.clear();
        for &(i, id) in &sources {
            if strength[id] != 0 {
                dst[i] = strength[id];
                seeds.push(i as i32)
            }
        }
        flood(r, opaque, dst, &seeds)
    }
}

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn crag(n: &noise::Noise, x: f64, y: f64, z: f64) -> f64 {
    let a = n.n3(x * 0.105, y * 0.022, z * 0.105).abs();
    let b = n.n3(x * 0.21 + 40., y * 0.060, z * 0.21).abs();
    let w = n.n3(x * 0.019, y * 0.013, z * 0.019 + 70.);
    let ly = (y + 9. * w) * (0.135 + 0.02 * w);
    let f = ly - ly.floor();
    let on = ss(-0.12, 0.30, n.n3(x * 0.027 + 140., y * 0.031, z * 0.027));
    (0.30 - a.min(0.42)) * 3.4 + (0.20 - b.min(0.32)) * 1.5 + (ss(0., 0.22, f) - f) * 1.5 * on
}
thread_local! {
 static FIELD:std::cell::RefCell<Option<(i32,noise::Noise)>>=const{std::cell::RefCell::new(None)};
}
// Gen.generate, up to the separate floating island union. Kernels.java pins
// buffers for the call and checks the column, field and output dimensions.
#[unsafe(no_mangle)]
unsafe extern "C" fn density(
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
    let (h, count) = (h as usize, count as usize);
    let f = unsafe { std::slice::from_raw_parts(fields.add(ci as usize * 4 * h), 4 * h) };
    let [
        height,
        amplitude,
        inv,
        rough,
        open,
        tight,
        heart,
        halls,
        hold,
    ] = unsafe { *params.cast::<[f64; 9]>() };
    let chs = unsafe { std::slice::from_raw_parts(chasms, nchs as usize * 3) };
    let out = unsafe { std::slice::from_raw_parts_mut(out, count) };
    let ext = unsafe { std::slice::from_raw_parts_mut(ext, count) };
    let (x, z) = (x as f64, z as f64);
    FIELD.with_borrow_mut(|cache| {
        if cache.as_ref().map(|v| v.0) != Some(seed) {
            *cache = Some((seed, noise::Noise::new(seed)))
        }
        let n = &cache.as_ref().unwrap().1;
        for i in 0..count {
            let y = i as f64 + 0.5;
            let t = ((i & 3) as f64 + 0.5) / 4.;
            let sample = |q: usize| {
                let k = q * h + (i >> 2);
                f[k] + (f[k + 1] - f[k]) * t
            };
            let dep = height - y;
            let mut d = (dep + amplitude * sample(0)) * inv;
            if rough > 0.05 && d > -3. && d < 3. {
                d += crag(n, x, y, z) * rough
            }
            ext[i] = u8::from(d <= 0.);
            if d > 0. {
                let att = if open != 0. {
                    1.
                } else if tight != 0. {
                    ss(7., 17., dep)
                } else {
                    ss(3., 12., dep)
                };
                let (a, b) = (sample(1), sample(2));
                let dc =
                    ((a * a + b * b).sqrt() - 0.125 * att * ss(3., 8., y)) * 21. + (1. - att) * 8.;
                let thr = 0.40
                    + (1. - ss(6., 22., y)) * 0.5
                    + ss(108., 174., y) * (0.32 - 0.26 * heart * ss(14., 34., dep))
                    - halls * ss(20., 40., dep)
                    + (1. - ss(7., 20., dep)) * 1.2;
                d = d.min(dc.min((thr - sample(3)) * 24.));
            }
            for c in chs.chunks_exact(3) {
                let (px, pz) = (x + 0.5, z + 0.5);
                let dx = px - c[0];
                let dz = pz - c[1];
                let dd = (dx * dx + dz * dz).sqrt();
                d = d.min(99.);
                if dd > 64. {
                    continue;
                }
                let wob = n.n3(px * 0.06, y * 0.05, pz * 0.06) * 2.6;
                if y > 54. {
                    d = d.min(dd - (c[2] + wob + ss(119., 148., y) * 3.))
                }
                let ey = (y - 64.) / if y > 64. { 22. } else { 17. };
                let er = dd / 46.;
                d = d.min(((er * er + ey * ey).sqrt() - 1.) * 14. + wob * 1.6);
            }
            if i < 3 || (y < hold && y >= hold - 4. && y < height) {
                d = d.max(1.)
            }
            out[i] = d;
        }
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
mod world_hash;
mod mesh_stage;
mod ground;
mod cube;
mod river;
thread_local! {
    static BASE_LAND:std::cell::RefCell<Option<(i32,terrain_base::BaseLand)>>=const{std::cell::RefCell::new(None)};
}
#[unsafe(no_mangle)]
unsafe extern "C" fn base_land(seed:i32,x:f64,z:f64,style:i32,frontier:i32,out:*mut f64) {
    BASE_LAND.with_borrow_mut(|cache| {
        if cache.as_ref().map(|v|v.0)!=Some(seed){*cache=Some((seed,terrain_base::BaseLand::new(seed)));}
        let a=cache.as_mut().unwrap().1.land(x,z,style as usize,frontier!=0);
        unsafe{*out.cast::<[f64;14]>()=a;}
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
