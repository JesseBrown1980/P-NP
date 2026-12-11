//! CIPC160–164: bounded exact CRT inheritance and modular jump cost controls.
use crate::collective_composed::CubeGroup;
use crate::collective_reversible::{Pair,Rule};

const LANES:[i128;5]=[65_521,65_519,65_497,65_479,65_449];
const WITNESS:i128=65_447;
const PRODUCT:i128=1_204_964_463_846_332_731_259_513;

fn pow(mut a:i128,mut n:i128,p:i128)->i128 {
    let mut v=1;
    while n>0 {if n&1!=0 {v=v*a%p;} a=a*a%p;n>>=1;} v
}
fn signed_crt(residues:[i128;5],bound:i128)->Option<i128> {
    if bound<0 || bound.checked_mul(2)? >=PRODUCT {return None;}
    let (mut x,mut m)=(0,1);
    for (p,r) in LANES.into_iter().zip(residues) {
        if !(0..p).contains(&r) {return None;}
        let inv=pow(m%p,p-2,p);
        if m*inv%p!=1 {return None;}
        let t=(r-x).rem_euclid(p)*inv%p;
        x+=m*t;m*=p;
    }
    if m!=PRODUCT {return None;}
    if x>m/2 {x-=m;}
    (x.abs()<=bound).then_some(x)
}

/// Exact signed forward outputs only within the certified growth envelope.
/// The sixth lane checks reconstruction; it is not an external source anchor.
pub struct ExactGroup {
    lanes:Vec<CubeGroup>,
    witness:CubeGroup,
    growth:i128,
}
impl ExactGroup {
    pub fn compile(rule:Rule,level:u8)->Option<Self> {
        if level>3 {return None;}
        let growth=5i128.checked_pow(3u32.pow(u32::from(level)))?;
        let lanes=LANES.into_iter().map(|p|CubeGroup::compile_mod(rule,level,false,p))
            .collect::<Option<Vec<_>>>()?;
        Some(Self {lanes,witness:CubeGroup::compile_mod(rule,level,false,WITNESS)?,growth})
    }
    pub fn play(&self,input:&Pair<27>)->Option<Pair<27>> {
        let mut max=0;
        for &v in input.iter().flatten() {max=max.max(v.checked_abs()?);}
        let bound=self.growth.checked_mul(max)?;
        if bound.checked_mul(2)? >= PRODUCT {return None;}
        let values:Vec<_>=self.lanes.iter().map(|g|g.play(input)).collect();
        let witness=self.witness.play(input);
        let mut out=[[0;27];2];
        for (i,row) in out.iter_mut().enumerate() {
            for (j,v) in row.iter_mut().enumerate() {
                let residues=std::array::from_fn(|k|values[k][i][j]);
                *v=signed_crt(residues,bound)?;
                if v.rem_euclid(WITNESS)!=witness[i][j] {return None;}
            }
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collective_composed::MODULUS;

    fn probe(seed:i128)->Pair<27> {
        std::array::from_fn(|f|std::array::from_fn(|i|{
            let k=i as i128+1;
            (17*k*k*k+13*f as i128*k*k+seed*k)%997-498
        }))
    }
    #[test]
    fn exact_crt_heldout_and_inverse() {
        let mut checks=0;
        for p in LANES.into_iter().chain([WITNESS]) {
            let mut d=2;
            while d<=p/d {assert_ne!(p%d,0);d+=1;}
        }
        assert_eq!(LANES.iter().product::<i128>(),PRODUCT);
        for id in [0,19,43] {
            let r=Rule::new(id).unwrap();
            for level in [2,3] {
                let plan=ExactGroup::compile(r,level).unwrap();
                for seed in [0,73,241] {
                    let x=probe(seed);
                    let mut direct=x;
                    for _ in 0..3u32.pow(u32::from(level)) {direct=r.cube(&direct,false).unwrap();}
                    assert_eq!(plan.play(&x),Some(direct));
                    for _ in 0..3u32.pow(u32::from(level)) {direct=r.cube(&direct,true).unwrap();}
                    assert_eq!(direct,x);checks+=108;
                }
            }
        }
        assert_eq!(checks,1944);
        assert_eq!(signed_crt([0;5],PRODUCT/2+1),None);
        assert_eq!(signed_crt([1;5],0),None);
        assert_eq!(signed_crt([65_521,0,0,0,0],100),None);
        let g=ExactGroup::compile(Rule::new(0).unwrap(),3).unwrap();
        assert!(g.play(&[[i128::MAX;27];2]).is_none());
        println!("CIPC162|integer_checks={checks}|crt_lanes=5|witness=1|PASS");
    }
    #[test]
    fn extended_modular_play_and_cost() {
        let mut checks=0;
        for id in [0,19,43] {
            let r=Rule::new(id).unwrap();
            for level in [6,7,8] {
                let x=probe(243).map(|a|a.map(|v|v.rem_euclid(MODULUS)));
                let forward=CubeGroup::compile(r,level,false).unwrap();
                let inverse=CubeGroup::compile(r,level,true).unwrap();
                let result=forward.play(&x);
                let mut sequential=x;
                for _ in 0..3u32.pow(u32::from(level)) {
                    sequential=r.cube(&sequential,false).unwrap().map(|a|a.map(|v|v.rem_euclid(MODULUS)));
                }
                assert_eq!(result,sequential);
                assert_eq!(inverse.play(&result),x);
                checks+=108;
            }
        }
        assert_eq!(checks,972);
        println!("CIPC164|modular_checks={checks}|max_steps=6561|PASS");
    }
}
