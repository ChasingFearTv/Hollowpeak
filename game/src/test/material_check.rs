#[allow(unused_imports)]
use crate::prelude::*;

/// Run on a full LFS checkout. Check both mesh resolutions against the shader's tile addressing.
pub struct MaterialCheck;
/// What all of `MaterialCheck` share.
#[derive(Default)]
pub struct MaterialCheckStatics { pub corners: Var<i64>, }
static MATERIAL_CHECK_STATICS: rt::shared::Statics<MaterialCheckStatics> = rt::shared::Statics::new();
#[allow(dead_code)]
impl MaterialCheck {
    #[inline]
    pub fn st() -> &'static MaterialCheckStatics { MATERIAL_CHECK_STATICS.get(Self::begin_statics) }
    fn begin_statics(st: &'static MaterialCheckStatics) {}
    pub fn inspect(key: &Str, mesh: &Ref<bodies::Mesh>, pages: i32) {
        let v: Arr<i32> = mesh.v.get();
        {
            let mut j: i32 = 0;
            while j < mesh.i.peek().len() {
                let mut page: i32 = -1;
                let mut code: i32 = -1;
                let mut tile_x: i32 = -1;
                let mut tile_y: i32 = -1;
                for k in 0..3 {
                    let at: i32 = mesh.i.peek()[j + k] * Bodies::VERT;
                    let flags: i32 = v[at + 7];
                    let uv: i32 = v[at + 8];
                    let material: i32 = (flags as u32 >> 16) as i32 & 255;
                    let size: i32 = 8_i32 << (material >> 5);
                    let x: i32 = uv & 65535;
                    let y: i32 = (uv as u32 >> 16) as i32;
                    // Packed UVs have four subpixels per atlas texel.
                    let width: i32 = size * 4;
                    let gutter: i32 = 4 * max(2, min(8, size / 32));
                    if k == 0 {
                        page = (flags as u32 >> 24) as i32;
                        code = material;
                        tile_x = x / width;
                        tile_y = y / width;
                    }
                    if material < 32 || page >= pages || page != (flags as u32 >> 24) as i32 || code != material || tile_x != x / width || tile_y != y / width
                        || x >= 16384 || y >= 16384 || x % width < gutter || x % width > width - gutter || y % width < gutter
                        || y % width > width - gutter { Ex::text(ExKind::Error, &cat!(cat!("Atlas edge or mixed triangle in ", key, " at ", j))).throw(); }
                    MaterialCheck::st().corners.add(1);
                }
                j += 3;
            }
        }
    }
    pub fn main(args: &Arr<Str>) {
        if args.len() == 1 { Store::in_(&Path::of(&args[0].clone())); }
        let dir: Path = Pictures::st().dir.peek().resolve(&s!("models"));
        let sheets: List<Buf> = Models::load(&dir, 0);
        let mut models: i32 = 0;
        let mut creatures: i32 = 0;
        let vertices: Arr<i32> = Arr::<i32>::new(4 * Bodies::VERT);
        for i in 1..=3 { vertices.set(i * Bodies::VERT + i - 1, ((1_f32).to_bits() as i32)); }
        let proxy: Ref<bodies::Mesh> = bodies::Mesh::new(&vertices, &arr![0, 1, 2, 0, 2, 3, 0, 3, 1, 1, 3, 2], 1);
        {
            let end = attempt(|| -> Flow<()> {
                let files: List<Path> = Files::walk(&dir, 3);
                let end = attempt(|| -> Flow<()> {
                    for path in files.filter(|p: &Path| p.to_str().ends_with(&s!(".glb"))).iter() {
                        let file: Str = path.get_file_name().to_str();
                        let name: Str = file.substring_to(0, file.len() - 4);
                        let key: Str = Pictures::key(&name);
                        if !Models::has(&key) { Ex::text(ExKind::Error, &cat!(cat!("Missing ", name))).throw(); }
                        if Files::exists(&path.resolve_sibling(&cat!(name, ".skin"))) {
                            creatures += 1;
                            continue;
                        }
                        let model: Ref<models::Made> = Models::fit(&key, &proxy, models::How::FACING);
                        MaterialCheck::inspect(&key, &model.near, sheets.size() / 2);
                        MaterialCheck::inspect(&key, &model.far, sheets.size() / 2);
                        models += 1;
                    }
                    if models == 0 || creatures == 0 { Ex::text(ExKind::Error, &cat!(s!("Incomplete checkout"))).throw(); }
                    print!("{}", say!(&s!("%d props, %d rigged exclusions, %d triangle corners validated%n"), models, creatures,
                        MaterialCheck::st().corners.get()));
                    #[allow(unreachable_code)] Flow::On
                });
                match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
                #[allow(unreachable_code)] Flow::On
            });
            sheets.for_each(|a0: &Buf| { (); });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
    }
}

