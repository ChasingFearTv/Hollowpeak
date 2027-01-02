//! Ordered river segment emission, independent of JVM and renderer.
//! Java supplies exact Math.hypot and Math.pow-derived inputs during migration.
pub(crate) const INPUT: usize = 15;
pub(crate) const OUTPUT: usize = 16;
pub(crate) const MAX_EDGES: usize = 65_536;
pub(crate) const MAX_SEGMENTS: usize = 262_144;
fn ss(a:f64,b:f64,x:f64)->f64 { let t=((x-a)/(b-a)).clamp(0.,1.); t*t*(3.-2.*t) }

// Each output record has 14 raw f32 words, source edge index, cliff index (-1 absent).
// Output word zero is a count, or -1 on failure. No partial output is published.
pub(crate) fn emit(edges:&[f64], out:&mut [i32])->bool {
    if out.is_empty() {return false;}
    out[0]=-1;
    if edges.len()%INPUT!=0 || edges.len()/INPUT>MAX_EDGES || (out.len()-1)%OUTPUT!=0 || (out.len()-1)/OUTPUT>MAX_SEGMENTS {return false;}
    let cap=(out.len()-1)/OUTPUT;
    let mut count=0usize;
    let mut gone=0.0;
    let mut cliff:Option<(usize,f32,f64)>=None;
    for (edge,e) in edges.chunks_exact(INPUT).enumerate() {
        if e.iter().any(|x| !x.is_finite()) {return false;}
        let [ax,az,bx,bz,u0,u1,la,drop,len,l,wide0,wide1,jitter,fall_count,great]=<[f64;INPUT]>::try_from(e).unwrap();
        if len<1. || l<0. || fall_count<0. || fall_count>1024. || fall_count.fract()!=0. || (great!=0. && great!=1.) || (great==1. && fall_count!=1.) {return false;}
        if l<1e-6 {continue;}
        let falls=fall_count as usize;
        let cut_at=|q:usize| if great==1. {(5./len).clamp(0.12,0.5)} else {(q as f64+0.10)/falls as f64};
        let w=(wide0+(wide1-wide0)*((u0+u1)/2.).clamp(0.,1.)).max(1.+6.8*ss(0.,1700.,gone)+jitter)*if falls>0 {0.82} else {1.};
        let mut c0=u0;
        let mut piece=0;
        // Emit accepted cuts in original order, including a duplicate final cut
        // when the waterfall lies exactly at the endpoint.
        for q in 0..=falls {
            let c1=if q==falls {u1} else {let c=cut_at(q); if c<=u0 || c>u1 {continue;} c};
            if count>=cap || u1==u0 {return false;}
            let f0=(c0-u0)/(u1-u0); let f1=(c1-u0)/(u1-u0);
            let (l0,l1,up,slope)=if falls>0 {
                let mid=(c0+c1)/2.;
                let step=if great==1. {if mid>cut_at(0) {1.} else {0.}} else {(mid*falls as f64+0.90).floor()};
                let v=(la-drop*step/falls as f64) as f32;
                (v,v,if piece>0 {(la-drop*(step-1.)/falls as f64) as f32} else {0.},0.02f32)
            } else {((la-drop*c0.clamp(0.,1.)) as f32,(la-drop*c1.clamp(0.,1.)) as f32,0.,(drop/len) as f32)};
            let mut depth=(0.55+0.36*w) as f32;
            let mut side=0.52f32;
            let mut cliff_id=-1;
            if up>0. && up-l0>13. {cliff=Some((count,up,gone));}
            if let Some((id,cliff_up,at))=cliff {
                if gone-at<260. && cliff_up-l0>2. {
                    cliff_id=id as i32;
                    side=(0.52+0.75*ss(12.,45.,(cliff_up-l0) as f64)*(1.-ss(120.,260.,gone-at))) as f32;
                    if id==count {depth+=1.5;}
                } else {cliff=None;}
            }
            let fields=[(ax+(bx-ax)*f0) as f32,(az+(bz-az)*f0) as f32,(ax+(bx-ax)*f1) as f32,(az+(bz-az)*f1) as f32,l0,l1,w as f32,slope,up,depth,gone as f32,((bx-ax)/l) as f32,((bz-az)/l) as f32,side];
            if fields.iter().any(|v| !v.is_finite()) {return false;}
            let dst=&mut out[1+count*OUTPUT..1+(count+1)*OUTPUT];
            for (d,v) in dst.iter_mut().zip(fields) {*d=v.to_bits() as i32;}
            dst[14]=edge as i32;dst[15]=cliff_id;
            count+=1;piece+=1;c0=c1;
        }
        gone+=l;
    }
    out[0]=count as i32;true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_segments() {
        let mut cases=0;
        for line in include_str!("../tools/river_segment_fixtures.txt").lines() {
            let mut w=line.split_whitespace();
            let n=w.next().unwrap().parse::<usize>().unwrap();let count=w.next().unwrap().parse::<usize>().unwrap();
            let edges:Vec<_>=(0..n*INPUT).map(|_| f64::from_bits(u64::from_str_radix(w.next().unwrap(),16).unwrap())).collect();
            let expected:Vec<_>=(0..count*OUTPUT).map(|_| u32::from_str_radix(w.next().unwrap(),16).unwrap() as i32).collect();
            assert!(w.next().is_none());let mut out=vec![0;1+count*OUTPUT];
            assert!(emit(&edges,&mut out),"case {cases}");assert_eq!(out[0] as usize,count);assert_eq!(&out[1..],&expected,"case {cases}");cases+=1;
        }
        assert_eq!(cases,96);
    }
    #[test]
    fn rejects_bad_capacity_and_inputs() {
        let mut out=[0;1];let mut e=[0.;INPUT];e[8]=1.;e[9]=1.;e[5]=1.;
        assert!(!emit(&e,&mut out));assert_eq!(out[0],-1);
        e[0]=f64::NAN;assert!(!emit(&e,&mut out));assert_eq!(out[0],-1);
        assert!(emit(&[],&mut out));assert_eq!(out[0],0);
    }
}
