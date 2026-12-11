//! CIPC157: reversible function inheritance across all 48 signed cube views.
//! A candidate lifting rule, not the recovered historical Pi solver.
use crate::sha256::hash_bytes;

pub type Pair<const N: usize> = [[i128; N]; 2];
const PERMS: [[usize; 3]; 6] = [[0,1,2],[0,2,1],[1,0,2],[1,2,0],[2,0,1],[2,1,0]];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rule(u8);

fn digits(i: usize) -> [usize; 3] { [i % 3, i / 3 % 3, i / 9] }
fn address(x: [usize; 3]) -> usize { x[0] + 3*x[1] + 9*x[2] }
fn plus_cube(i: usize, d: usize) -> usize {
    let a=digits(i); let b=digits(d);
    address(std::array::from_fn(|k| (a[k]+b[k])%3))
}
fn plus_shadow(i: usize, d: usize) -> usize {
    3*((i/3+d/3)%3)+(i%3+d%3)%3
}
fn channel(d: usize, axis: usize, slot: usize) -> usize {
    let x=digits(d);
    let y=x[(axis+1)%3]; let z=x[(axis+2)%3];
    3*x[axis]+[y,z,(z+3-y)%3,(z+y)%3][slot]
}
fn shear<const N: usize>(dest: &mut [i128;N], src: &[i128;N], ds: &[usize],
                         subtract: bool, route: impl Fn(usize,usize)->usize) -> Option<()> {
    for (i,&v) in src.iter().enumerate() {
        for &d in ds {
            let j=route(i,d);
            dest[j]=if subtract {dest[j].checked_sub(v)?} else {dest[j].checked_add(v)?};
        }
    }
    Some(())
}
fn lift<const N:usize>(input:&Pair<N>, ds:[usize;3], back:usize, inverse:bool,
                       route:impl Fn(usize,usize)->usize+Copy)->Option<Pair<N>> {
    let [mut u,mut v]=*input;
    if inverse {
        shear(&mut v,&u,&[back],true,route)?;
        shear(&mut u,&v,&ds,true,route)?;
    } else {
        shear(&mut u,&v,&ds,false,route)?;
        shear(&mut v,&u,&[back],false,route)?;
    }
    Some([u,v])
}

impl Rule {
    pub fn new(id:u8)->Option<Self> { (id<48).then_some(Self(id)) }
    fn permutation(self)->[usize;3] { PERMS[usize::from(self.0)/8] }
    fn negative(self,i:usize)->bool { self.0 & (1<<i)!=0 }
    /// Signed permutations about the existing Omega cell (address 13).
    pub fn register(self,i:usize)->Option<usize> {
        if i>=27 {return None;}
        let x=digits(i); let p=self.permutation();
        Some(address(std::array::from_fn(|k| {
            let a=x[p[k]]; if self.negative(k) {2-a} else {a}
        })))
    }
    fn shifts(self)->[usize;3] {
        let p=self.permutation();
        std::array::from_fn(|j| {
            let k=p.iter().position(|&v|v==j).expect("permutation");
            3usize.pow(k as u32)*if self.negative(k) {2} else {1}
        })
    }
    fn reverse_shift(self)->usize { address(digits(self.shifts()[0]).map(|x| (2*x)%3)) }
    /// Freeze a versioned rule selector, not the initial state or calculated answers.
    pub fn freeze(self)->([u8;4],String) {
        let b=[b'R',b'F',b'1',self.0];
        (b,hash_bytes(&b))
    }
    pub fn thaw(b:&[u8],digest:&str)->Option<Self> {
        if b.len()!=4 || &b[..3]!=b"RF1" || hash_bytes(b)!=digest {return None;}
        Self::new(b[3])
    }
    pub fn cube(self,input:&Pair<27>,inverse:bool)->Option<Pair<27>> {
        lift(input,self.shifts(),self.reverse_shift(),inverse,plus_cube)
    }
    pub fn shadow(self,input:&Pair<9>,axis:usize,slot:usize,inverse:bool)->Option<Pair<9>> {
        if axis>=3 || slot>=4 {return None;}
        let ds=self.shifts().map(|d|channel(d,axis,slot));
        let back=channel(self.reverse_shift(),axis,slot);
        lift(input,ds,back,inverse,plus_shadow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collective_shadow::observe;
    use std::collections::BTreeSet;

    fn registered(rule:Rule,input:&Pair<27>)->Pair<27> {
        let mut out=[[0;27];2];
        for (src,dst) in input.iter().zip(out.iter_mut()) {
            for (i,&v) in src.iter().enumerate() {dst[rule.register(i).unwrap()]=v;}
        }
        out
    }
    fn shadows(cube:&Pair<27>)->[[Pair<9>;4];3] {
        std::array::from_fn(|axis| {
            let u=observe(&cube[0].map(|v|i64::try_from(v).unwrap()),axis).unwrap();
            let v=observe(&cube[1].map(|v|i64::try_from(v).unwrap()),axis).unwrap();
            std::array::from_fn(|slot| [u[slot],v[slot]])
        })
    }
    fn move_shadows(rule:Rule, s:&mut [[Pair<9>;4];3],inverse:bool) {
        for (axis,row) in s.iter_mut().enumerate() {
            for (slot,pair) in row.iter_mut().enumerate() {
                *pair=rule.shadow(pair,axis,slot,inverse).unwrap();
            }
        }
    }

    #[test]
    fn frozen_rules_and_negative_controls() {
        let mut views=BTreeSet::new();
        let mut tamper=0;
        for id in 0..48 {
            let rule=Rule::new(id).unwrap();
            assert_eq!(rule.register(13),Some(13));
            let map: [usize;27]=std::array::from_fn(|i|rule.register(i).unwrap());
            assert_eq!(map.into_iter().collect::<BTreeSet<_>>().len(),27);
            assert!(views.insert(map));
            let (b,h)=rule.freeze();
            assert_eq!(Rule::thaw(&b,&h),Some(rule));
            for (i,_) in b.iter().enumerate() {
                for bit in 0..8 {
                    let mut bad=b; bad[i]^=1<<bit;
                    assert_eq!(Rule::thaw(&bad,&h),None);
                    tamper+=1;
                }
            }
        }
        assert_eq!(views.len(),48);
        assert_eq!(tamper,1536);
        assert_eq!(Rule::new(48),None);
        let r=Rule::new(0).unwrap();
        assert_eq!(r.shadow(&[[0;9];2],3,0,false),None);
        assert_eq!(r.shadow(&[[i128::MAX;9];2],0,0,false),None);
        println!("CIPC157_FREEZE|views=48|selector_bytes=4|tamper_rejected={tamper}|PASS");
    }

    #[test]
    fn fischer_forward_backward_48() {
        let canonical=Rule::new(0).unwrap();
        let mut forward=0;
        let mut backward=0;
        let mut covariance=0;
        for seed in 0..9i128 {
            let initial:Pair<27>=std::array::from_fn(|field|std::array::from_fn(|i| {
                let k=i as i128+1; (seed*k*k+17*k*k*k+field as i128*11*k)%19-9
            }));
            let mut base=initial;
            let mut base9=initial;
            for t in 1..=20 {
                base=canonical.cube(&base,false).unwrap();
                if t==9 {base9=base;}
            }
            for id in 0..48 {
                let rule=Rule::new(id).unwrap();
                let start=registered(rule,&initial);
                let mut cube=start;
                let mut s=shadows(&start);
                for t in 1..=20 {
                    cube=rule.cube(&cube,false).unwrap();
                    move_shadows(rule,&mut s,false);
                    if t==9 || t==20 {
                        assert_eq!(cube,registered(rule,if t==9 {&base9} else {&base}));
                        assert_eq!(s,shadows(&cube));
                        forward+=216;
                        covariance+=54;
                    }
                }
                for t in (0..20).rev() {
                    cube=rule.cube(&cube,true).unwrap();
                    move_shadows(rule,&mut s,true);
                    if t==9 || t==0 {
                        assert_eq!(cube,registered(rule,if t==9 {&base9} else {&initial}));
                        assert_eq!(s,shadows(&cube));
                        backward+=216;
                        covariance+=54;
                    }
                }
                assert_eq!(cube,start);
            }
        }
        assert_eq!((forward,backward,covariance),(186_624,186_624,93_312));
        println!("CIPC157_PLAY|forward={forward}|backward={backward}|covariance={covariance}|PASS");
    }
}
