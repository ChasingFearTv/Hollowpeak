#[allow(unused_imports)]
use crate::prelude::*;

/// Run on the release assets, before upload can discard the vertex buffers.
pub struct GripCheck;
#[allow(dead_code)]
impl GripCheck {
    pub fn check(ok: bool, message: &Str) {
        if !ok { Ex::text(ExKind::Error, &cat!(message)).throw(); }
    }
    pub fn inspect(name: &Str, t: &Ref<items::Tool>, mesh: &Ref<bodies::Mesh>, far: bool) {
        let limit: f64 = if t.type_.get() == items::Type::RAPIER { 0.032 } else { 0.13 };
        let grip: Ref<grips::Section> = Grips::section(mesh, 0., limit);
        GripCheck::check(!grip.is_null() && grip.radius() >= 0.007 && grip.radius() <= (if far { 0.018 } else { 0.016 }) && hypot(grip.x, grip.y) < 0.004,
            &cat!(name, " palm ", grip));
        if t.type_.get().gun() { return; }
        // The stocks slope back behind the trigger.
        for z in arr![-0.035, 0.035].iter() {
            let edge: Ref<grips::Section> = Grips::section(mesh, z, limit);
            GripCheck::check(!edge.is_null() && edge.radius() >= 0.006 && edge.radius() < 0.023 && hypot(edge.x, edge.y) < 0.012, &cat!(name, " at ", z, " ",
                edge));
        }
        if t.type_.get().kind.get().two.get() {
            let support: Ref<grips::Section> = Grips::section(mesh, Grips::support(t), 0.12);
            GripCheck::check(!support.is_null() && support.radius() > 0.006 && support.radius() < 0.033 && hypot(support.x, support.y) < 0.024, &cat!(name,
                " support ", support));
        }
    }
    pub fn bow(mesh: &Ref<bodies::Mesh>) {
        // Bow grips run along Y. Sample the wrap inside the limbs, away from the string.
        let mut radius: f64 = 0.;
        {
            let mut i: i32 = 0;
            while i < mesh.v.peek().len() {
                let x: f64 = f32::from_bits(mesh.v.peek()[i] as u32) as f64;
                let y: f64 = f32::from_bits(mesh.v.peek()[i + 1] as u32) as f64;
                let z: f64 = f32::from_bits(mesh.v.peek()[i + 2] as u32) as f64;
                if y.abs() < 0.04 && z.abs() < 0.07 { radius = max(radius, hypot(x, z)); }
                i += Bodies::VERT;
            }
        }
        GripCheck::check((radius - Bow::GRIP).abs() < 0.001, &cat!("bow wrap ", radius));
    }
    pub fn main(args: &Arr<Str>) {
        if args.len() == 1 { Store::in_(&Path::of(&args[0].clone())); }
        Relief::load(&Gpu::st().res.peek().resolve(&s!("gear")));
        let sheets: List<Buf> = Models::load(&Pictures::st().dir.peek().resolve(&s!("models")), 0);
        {
            let end = attempt(|| -> Flow<()> {
                let gear: Ref<Gear> = Gear::new(&Ref::NULL);
                let mut count: i32 = 0;
                let mut imported: i32 = 0;
                for type_ in items::Type::values().iter() {
                    for head in 0..Items::st().HEADS.len() {
                        let tool: Ref<items::Tool> = items::Tool::new(type_, head, 2, 0);
                        let l: Ref<gear::Look> = gear.tool(&tool);
                        let name: Str = cat!(type_, " ", tool.name.get());
                        if head == 3 && Models::has(&type_.label) { GripCheck::check(l.own.get(), &cat!(name, " missing model")); }
                        GripCheck::inspect(&name, &tool, l.mesh.peek(), false);
                        if !l.far.peek().is_null() { GripCheck::inspect(&cat!(name, " far"), &tool, l.far.peek(), true); }
                        if type_.gun() { GripCheck::check(l.muzzle_z.get() > 0.1 && l.muzzle_y.get().is_finite(), &cat!(name, " muzzle")); }
                        if l.own.get() { imported += 1; }
                        count += 1;
                    }
                }
                for i in 0..=Bow::FRAMES { GripCheck::bow(&gear.bow(i).mesh.get()); }
                GripCheck::check(imported > 0, &s!("missing imported models"));
                println!("{}", &cat!(count, " tool variants, ", imported, " imported, ", Bow::FRAMES + 1, " bow poses checked"));
                #[allow(unreachable_code)] Flow::On
            });
            sheets.for_each(|a0: &Buf| { (); });
            match end { Ok(Flow::On) => {} #[allow(unreachable_patterns)] Ok(_) => unreachable!(), Err(e) => e.throw(), }
        }
    }
}

