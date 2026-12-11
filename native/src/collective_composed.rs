//! CIPC158/159: modular composition and identification of reversible rules.
//! Explicit finite field model; not unbounded integer evolution or historical Pi.
use crate::collective_reversible::{Pair, Rule};

pub const MODULUS:i128=65_521;
type Kernel<const N:usize> = [[[i128;N];2];2];
type Route=fn(usize,usize)->usize;

fn cube_route(i:usize,j:usize)->usize {
    (i%3+j%3)%3+3*((i/3%3+j/3%3)%3)+9*((i/9+j/9)%3)
}
fn shadow_route(i:usize,j:usize)->usize {
    (i%3+j%3)%3+3*((i/3+j/3)%3)
}
fn reduce<const N:usize>(a:Pair<N>)->Pair<N> {
    a.map(|v|v.map(|x|x.rem_euclid(MODULUS)))
}
fn impulse_mod<const N:usize>(f:impl Fn(&Pair<N>)->Option<Pair<N>>, modulus:i128)->Option<Kernel<N>> {
    let mut k=[[[0;N];2];2];
    for col in 0..2 {
        let mut x=[[0;N];2];x[col][0]=1;
        let y=f(&x)?.map(|v|v.map(|x|x.rem_euclid(modulus)));
        for (row,v) in k.iter_mut().zip(y) {row[col]=v;}
    }
    Some(k)
}
fn compose<const N:usize>(a:&Kernel<N>,b:&Kernel<N>,route:Route,modulus:i128)->Kernel<N> {
    let mut c=[[[0;N];2];2];
    for (ar,cr) in a.iter().zip(c.iter_mut()) {
        for (ak,bk) in ar.iter().zip(b.iter()) {
            for (bc,cc) in bk.iter().zip(cr.iter_mut()) {
                for (i,&v) in ak.iter().enumerate().filter(|(_,v)|**v!=0) {
                    for (j,&w) in bc.iter().enumerate().filter(|(_,w)|**w!=0) {
                        let h=route(i,j);
                        cc[h]=(cc[h]+v*w)%modulus;
                    }
                }
            }
        }
    }
    c
}
fn apply<const N:usize>(a:&Kernel<N>,x:&Pair<N>,route:Route,modulus:i128)->Pair<N> {
    let x=x.map(|v|v.map(|x|x.rem_euclid(modulus)));
    let mut y=[[0;N];2];
    for (ar,yr) in a.iter().zip(y.iter_mut()) {
        for (ak,xk) in ar.iter().zip(x.iter()) {
            for (i,&v) in ak.iter().enumerate().filter(|(_,v)|**v!=0) {
                for (j,&w) in xk.iter().enumerate() {
                    let h=route(i,j);
                    yr[h]=(yr[h]+v*w)%modulus;
                }
            }
        }
    }
    y
}
fn power3<const N:usize>(mut a:Kernel<N>,level:u8,route:Route,modulus:i128)->Kernel<N> {
    for _ in 0..level {
        a=compose(&compose(&a,&a,route,modulus),&a,route,modulus);
    }
    a
}

/// Compiled group of 3^level steps. Coefficients are a function, not a state.
pub struct CubeGroup(Kernel<27>,i128);
impl CubeGroup {
    pub fn compile(rule:Rule,level:u8,inverse:bool)->Option<Self> {
        Self::compile_mod(rule,level,inverse,MODULUS)
    }
    /// Bounded modulus keeps each coefficient multiplication within i128.
    pub fn compile_mod(rule:Rule,level:u8,inverse:bool,modulus:i128)->Option<Self> {
        if level>8 || !(2..=1_000_000).contains(&modulus) {return None;}
        Some(Self(power3(impulse_mod(|x|rule.cube(x,inverse),modulus)?,level,cube_route,modulus),modulus))
    }
    pub fn play(&self,x:&Pair<27>)->Pair<27> {apply(&self.0,x,cube_route,self.1)}
}
pub struct ShadowGroup(Kernel<9>);
impl ShadowGroup {
    pub fn compile(rule:Rule,axis:usize,slot:usize,level:u8,inverse:bool)->Option<Self> {
        if level>8 {return None;}
        Some(Self(power3(impulse_mod(|x|rule.shadow(x,axis,slot,inverse),MODULUS)?,level,shadow_route,MODULUS)))
    }
    pub fn play(&self,x:&Pair<9>)->Pair<9> {apply(&self.0,x,shadow_route,MODULUS)}
}

/// Exhaustive small candidate bank, returning ALL matching registrations.
/// Input and output are known paired observations at axis 0, slots 0 and 1.
pub fn recover(input:&[Pair<9>;2],output:&[Pair<9>;2])->Vec<Rule> {
    let mut matches=Vec::new();
    for id in 0..48 {
        let rule=Rule::new(id).expect("bounded registration");
        if input.iter().zip(output).enumerate().all(|(slot,(x,y))|
            rule.shadow(&reduce(*x),0,slot,false).map(reduce)==Some(reduce(*y))) {
            matches.push(rule);
        }
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collective_shadow::observe;
    use std::collections::BTreeSet;

    fn probe(seed:i128)->Pair<27> {
        std::array::from_fn(|f|std::array::from_fn(|i|{
            let k=i as i128+1;
            (17*k*k*k+(f as i128+1)*11*k*k+23*i as i128+seed*k)%997
        }))
    }
    fn observation(x:&Pair<27>,axis:usize,slot:usize)->Pair<9> {
        reduce(x.map(|v|observe(&v.map(|n|i64::try_from(n).unwrap()),axis).unwrap()[slot]))
    }

    #[test]
    fn compiled_groups_match_direct_and_reverse() {
        let mut cube_checks=0;
        let mut shadow_checks=0;
        for id in 0..48 {
            let r=Rule::new(id).unwrap();
            for level in 1..=5 {
                let f=CubeGroup::compile(r,level,false).unwrap();
                let b=CubeGroup::compile(r,level,true).unwrap();
                let sf=ShadowGroup::compile(r,0,2,level,false).unwrap();
                let sb=ShadowGroup::compile(r,0,2,level,true).unwrap();
                for seed in [0,73,241] {
                    let x=probe(seed);
                    let y=f.play(&x);
                    let mut direct=x;
                    for _ in 0..3u32.pow(u32::from(level)) {
                        direct=reduce(r.cube(&direct,false).unwrap());
                    }
                    assert_eq!(y,direct);
                    assert_eq!(b.play(&y),x);
                    cube_checks+=108;
                    let s=observation(&x,0,2);
                    let t=sf.play(&s);
                    assert_eq!(t,observation(&y,0,2));
                    assert_eq!(sb.play(&t),s);
                    shadow_checks+=36;
                }
            }
        }
        assert_eq!((cube_checks,shadow_checks),(77_760,25_920));
        assert!(CubeGroup::compile(Rule::new(0).unwrap(),9,false).is_none());
        println!("CIPC158|cube_checks={cube_checks}|shadow_checks={shadow_checks}|PASS");
    }

    #[test]
    fn identify_maps_not_geometric_labels() {
        let x=probe(0);
        let input=[observation(&x,0,0),observation(&x,0,1)];
        let mut one=BTreeSet::new();
        let mut two=BTreeSet::new();
        let mut full=BTreeSet::new();
        let mut checks=0;
        for id in 0..48 {
            let r=Rule::new(id).unwrap();
            let y=reduce(r.cube(&x,false).unwrap());
            let output=[observation(&y,0,0),observation(&y,0,1)];
            one.insert(output[0]);two.insert(output);full.insert(y);
            let candidates=recover(&input,&output);
            assert_eq!(candidates.len(),2);
            assert!(candidates.contains(&r));
            // An entirely different input must still agree for both candidates.
            for seed in [7,19,243] {
                let z=probe(seed);
                assert_eq!(candidates[0].cube(&z,false),candidates[1].cube(&z,false));
                checks+=54;
            }
            // Test equality of the actual maps, not only sample outputs.
            assert_eq!(impulse_mod(|v|candidates[0].cube(v,false),MODULUS),impulse_mod::<27>(|v|candidates[1].cube(v,false),MODULUS));
        }
        assert_eq!((one.len(),two.len(),full.len(),checks),(12,24,24,7776));
        let mut invalid=[observation(&reduce(Rule::new(0).unwrap().cube(&x,false).unwrap()),0,0),
                         observation(&reduce(Rule::new(0).unwrap().cube(&x,false).unwrap()),0,1)];
        invalid[0][0][0]+=1;
        assert!(recover(&input,&invalid).is_empty());
        println!("CIPC159|registrations=48|maps=24|one_shadow_classes=12|two_shadow_classes=24|heldout_checks={checks}|PASS");
    }
}
