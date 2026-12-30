//! Native terrestrial chunk production from already prepared column metadata.
//! Deliberately excludes floating-island union and later structure placement.
//! No Java, GPU, global mutable state or save-format dependency.
use super::{density_field,noise::Noise,terrain_material};
const COLUMNS:usize=1024;
const H:usize=512;
static NO_ISLANDS:[[f64;7];H]=[[0.;7];H];

/// Borrowed input and output views: the future native generator need not use FFM.
pub(crate) struct Input<'a> {
    pub seed:i32, pub origin:[i32;2], pub top:usize, pub ny:usize,
    pub columns:&'a [[f64;20]], pub flow:&'a [[f64;2]], pub hold:&'a [i32], pub chasms:&'a [[f64;3]], pub mat:&'a [i32],
}
pub(crate) struct Output<'a> {
    pub cells:&'a mut [u16], pub density:&'a mut [i8], pub map:&'a mut [u8], pub walls:&'a mut [i32],
    pub tint:&'a mut [u8], pub bio:&'a mut [u8], pub level:&'a mut [i16],
    pub flow_x:&'a mut [i8], pub flow_z:&'a mut [i8], pub foam:&'a mut [u8],
}
/// One reusable compact lattice per producer. Its maximum length is 81*130
/// nodes, independent of chunk residency or distance travelled.
#[derive(Default)]
pub(crate) struct Scratch { nodes:Vec<[f64;4]> }

// Java Math.round for finite values. Avoid rounding ties away from zero.
fn round(v:f64)->i32 { let f=v.floor(); (f+f64::from(u8::from(v-f>=0.5))) as i32 }
/// Original Chunk.water and Gen.generate tint/biome fields. Water direction
/// and foam come from prepared columns, not from a second material registry.
fn metadata(ci:usize,p:&[f64;20],flow:&[f64;2],out:&mut Output<'_>){
    for (dst,v) in out.tint[ci*3..ci*3+3].iter_mut().zip(&p[14..17]){*dst=*v as i32 as u8;}
    out.bio[ci]=if p[5]>0.45{9}else if p[6]<0.5 || (p[0]<116. && p[6]<0.97){10}else{p[18] as i32 as u8};
    if p[12]<0.{out.level[ci]=0;return;}
    out.level[ci]=round(p[12]*64.) as i16;
    out.flow_x[ci]=round(flow[0].clamp(-3.9,3.9)*32.) as i8;
    out.flow_z[ci]=round(flow[1].clamp(-3.9,3.9)*32.) as i8;
    out.foam[ci]=round(p[4].clamp(0.,1.)*255.) as u8;
}
impl Scratch {
    /// Outputs are the original chunk arrays and globally ordered cave-wall indices.
    /// The caller initializes cells and density just as Gen.generate does.
    pub(crate) fn generate(&mut self,input:Input<'_>,mut out:Output<'_>)->usize {
        let Input{seed,origin:[x0,z0],top:yg,ny,columns:params,flow,hold,chasms:chs,mat}=input;
        assert!(yg<=506 && ny<=density_field::MAX_NY && (yg>>2)+1<ny);
        assert_eq!(params.len(),COLUMNS);assert_eq!(hold.len(),COLUMNS);assert_eq!(flow.len(),COLUMNS);
        assert_eq!(out.cells.len(),COLUMNS*H);assert_eq!(out.density.len(),COLUMNS*H);
        assert_eq!(out.map.len(),COLUMNS*3);assert_eq!(mat.len(),768);
        assert_eq!(out.tint.len(),COLUMNS*3);assert_eq!(out.bio.len(),COLUMNS);assert_eq!(out.level.len(),COLUMNS);
        assert_eq!(out.flow_x.len(),COLUMNS);assert_eq!(out.flow_z.len(),COLUMNS);assert_eq!(out.foam.len(),COLUMNS);
        let n=Noise::new(seed);
        let node_count=density_field::LATTICE_NODES*ny;
        if self.nodes.capacity()<node_count {self.nodes.reserve_exact(node_count-self.nodes.len());}
        self.nodes.resize(node_count,[0.;4]);
        n.lattice(x0,z0,ny,&mut self.nodes);
        let mut fields=[0.;4*density_field::MAX_NY];
        let fields=&mut fields[..4*ny];
        let mut raw=[-5.;H+2];let mut ext=[1u8;H+2];
        let mut local_walls=[0;H];let mut count=0;
        for (ci,p) in params.iter().enumerate(){
            let x=x0.wrapping_add((ci%32) as i32);let z=z0.wrapping_add((ci/32) as i32);
            metadata(ci,p,&flow[ci],&mut out);
            density_field::interpolate(&self.nodes,ny,ci,fields);
            let dp=density_field::parameters(&n,x,z,p,hold[ci]);
            // Every column writes exactly 0..=yg. The untouched sentinel above yg
            // stays -5 and ext=true, as in the original per-column reset.
            density_field::fill(&n,x,z,ny,fields,&dp,chs,&mut raw[..=yg],&mut ext[..=yg]);
            let base=ci*H;
            let nwall=terrain_material::classify(&n,f64::from(x),f64::from(z),yg,yg,p,&raw,&ext,
                &mut out.cells[base..base+H],&mut out.density[base..base+H],&mut out.map[ci*3..ci*3+3],&mut local_walls,mat,seed,&NO_ISLANDS);
            let take=nwall.min(out.walls.len()-count);
            for (dst,src) in out.walls[count..count+take].iter_mut().zip(&local_walls[..take]){*dst=base as i32+*src;}
            count+=take;
        }
        count
    }
}
