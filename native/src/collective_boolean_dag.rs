//! CIPC169: share registered Boolean subfunctions, not their numerical counts.
//! Eight-variable local components: two boundary variables, six summed variables.
//! The global network contraction and arbitrary-width complexity remain separate.
use std::collections::BTreeMap;

const CAP:usize=100_000;
type Weights=[[u128;2];6];
#[derive(Clone,Copy,Debug,Eq,Ord,PartialEq,PartialOrd)]
struct Node { level:usize, lo:usize, hi:usize }
/// A selected local coordinate registration. Boundary coordinates are unchanged.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Registered { root:usize, view:u8 }
impl Registered {
    pub fn view(self)->u8 {self.view}
}
fn local_view(view:u8)->Option<([usize;6],u8)> {
    if view>=48 {return None;}
    let shift=usize::from(view)/8;
    let reversed=(view/4)%2!=0;
    let p=std::array::from_fn(|j|(shift+if reversed {5-j} else {j})%6);
    Some((p,[0,21,42,63][usize::from(view)%4]))
}
/// Bank-local function handles. The registration and bank must be retained.
#[derive(Default)]
pub struct FunctionBank {
    nodes:Vec<Node>,
    index:BTreeMap<Node,usize>,
}
impl FunctionBank {
    pub fn len(&self)->usize { self.nodes.len() }
    pub fn is_empty(&self)->bool { self.nodes.is_empty() }
    fn make(&mut self,node:Node)->Option<usize> {
        if node.lo==node.hi {return Some(node.lo);}
        if let Some(&id)=self.index.get(&node) {return Some(id);}
        if self.nodes.len()>=CAP {return None;}
        let id=self.nodes.len()+2;
        self.nodes.push(node);
        self.index.insert(node,id);
        Some(id)
    }
    fn build(&mut self,truth:&[bool],level:usize)->Option<usize> {
        if truth.iter().all(|&v|v) {return Some(1);}
        if truth.iter().all(|&v|!v) {return Some(0);}
        let (l,h)=truth.split_at(truth.len()/2);
        let lo=self.build(l,level+1)?;
        let hi=self.build(h,level+1)?;
        self.make(Node {level,lo,hi})
    }
    fn truth(clauses:&[Vec<i32>],registration:[usize;8])->Option<[bool;256]> {
        if clauses.len()>8192 || registration.contains(&0) {return None;}
        for (i,&v) in registration.iter().enumerate() {
            if registration[..i].contains(&v) || v>i32::MAX as usize {return None;}
        }
        let mut local=Vec::with_capacity(clauses.len());
        for clause in clauses {
            if clause.len()>8 {return None;}
            let mut c=Vec::with_capacity(clause.len());
            for &v in clause {
                let k=registration.iter().position(|&x|x==v.unsigned_abs() as usize)?;
                c.push((k,v>0));
            }
            local.push(c);
        }
        let mut truth=[true;256];
        for (a,v) in truth.iter_mut().enumerate() {
            *v=local.iter().all(|c|c.iter().any(|&(k,positive)|((a>>(7-k))&1!=0)==positive));
        }
        Some(truth)
    }
    /// Registration lists two boundary variables, then six local variables.
    /// No clause may refer outside these eight explicitly registered addresses.
    pub fn compile(&mut self,clauses:&[Vec<i32>],registration:[usize;8])->Option<usize> {
        self.build(&Self::truth(clauses,registration)?,0)
    }
    /// Score scratch nodes bottom-up against existing interned nodes. A scratch
    /// child not present in the bank cannot have an existing parent.
    fn fresh_nodes(&self,scratch:&Self)->usize {
        let mut ids=vec![Some(0),Some(1)];
        let mut fresh=0;
        for node in &scratch.nodes {
            let found=ids[node.lo].zip(ids[node.hi]).and_then(|(lo,hi)|
                self.index.get(&Node{level:node.level,lo,hi}).copied());
            if found.is_none() {fresh+=1;}
            ids.push(found);
        }
        fresh
    }
    /// Minimize new nodes, then total local nodes, then view index.
    /// Scratch candidates never mutate the shared bank.
    pub fn compile_registered(&mut self,clauses:&[Vec<i32>],registration:[usize;8])->Option<Registered> {
        let original=Self::truth(clauses,registration)?;
        let mut best=None;
        for view in 0..48 {
            let (p,mask)=local_view(view)?;
            let truth=std::array::from_fn::<_,256,_>(|a|{
                let mut old=a&192;
                for (j,&k) in p.iter().enumerate() {
                    old|=(((a>>(5-j))&1)^usize::from((mask>>j)&1))<<(5-k);
                }
                original[old]
            });
            let mut scratch=Self::default();
            scratch.build(&truth,0)?;
            let score=(self.fresh_nodes(&scratch),scratch.len(),view);
            if best.as_ref().map_or(true,|(prev,_)|score<*prev) {
                best=Some((score,truth));
            }
        }
        let ((fresh,_,view),truth)=best?;
        if self.len().checked_add(fresh)?>CAP {return None;}
        Some(Registered{root:self.build(&truth,0)?,view})
    }
    /// Weights are always supplied in the original registration order.
    pub fn play_registered(&self,r:Registered,weights:&Weights)->Option<[u128;4]> {
        let (p,mask)=local_view(r.view)?;
        let moved=std::array::from_fn(|j|{
            let w=weights[p[j]];
            if (mask>>j)&1==0 {w} else {[w[1],w[0]]}
        });
        self.play(r.root,&moved)
    }
    fn skipped(weights:&Weights,start:usize,end:usize)->Option<u128> {
        let mut value=1u128;
        for w in &weights[start.max(2)-2..end.max(2)-2] {
            value=value.checked_mul(w[0].checked_add(w[1])?)?;
        }
        Some(value)
    }
    fn eval(&self,id:usize,level:usize,boundary:[usize;2],weights:&Weights,
            memo:&mut BTreeMap<(usize,usize),u128>)->Option<u128> {
        if id==0 {return Some(0);}
        if let Some(&v)=memo.get(&(id,level)) {return Some(v);}
        let value=if id==1 {
            Self::skipped(weights,level,8)?
        } else {
            let &Node {level:j,lo,hi}=self.nodes.get(id-2)?;
            if j<level || j>=8 {return None;}
            let x=if j<2 {
                self.eval([lo,hi][boundary[j]],j+1,boundary,weights,memo)?
            } else {
                let a=self.eval(lo,j+1,boundary,weights,memo)?;
                let b=self.eval(hi,j+1,boundary,weights,memo)?;
                weights[j-2][0].checked_mul(a)?.checked_add(weights[j-2][1].checked_mul(b)?)?
            };
            x.checked_mul(Self::skipped(weights,level,j)?)?
        };
        memo.insert((id,level),value);
        Some(value)
    }
    /// Execute the same Boolean function under new integer weights.
    /// Result order is boundary 00,01,10,11. No cached numeric counts.
    pub fn play(&self,root:usize,weights:&Weights)->Option<[u128;4]> {
        let mut out=[0;4];
        for (i,v) in out.iter_mut().enumerate() {
            *v=self.eval(root,0,[i/2,i%2],weights,&mut BTreeMap::new())?;
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ternary::{Cnf,Trit};

    fn brute(cnf:&Cnf,weights:&Weights)->[u128;4] {
        let mut out=[0;4];
        for a in 0..256usize {
            let model:Vec<_>=(0..8).map(|k|
                if a&(1<<(7-k))!=0 {Trit::Plus} else {Trit::Minus}).collect();
            if cnf.valid_complete_model(&model) {
                let w=weights.iter().enumerate().map(|(i,v)|v[(a>>(5-i))&1]).product::<u128>();
                out[a/64]+=w;
            }
        }
        out
    }

    #[test]
    fn authenticated_component_samples() {
        // CIPC110 source artifact 16228962279, archive SHA-256
        // 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5.
        // First component by smallest internal address from each of four inputs.
        // Normalized order: sorted external addresses then sorted internal addresses.
        type Fixture<'a> = (&'a [[i32;3]],[usize;8],[u128;4]);
        let fixtures: &[Fixture<'_>] = &[
            (&[[4,-5,-2],[1,4,7],[-4,2,-7],[5,-7,8],[7,3,-4],[4,-1,6],[-8,-6,5],[3,-4,-6],[-2,-5,-3],[5,-2,8],[4,-1,-5],[-8,-1,-6],[8,3,2],[2,7,6],[3,-2,7],[-4,-5,6],[-7,8,-6],[8,6,3],[-8,-3,-7],[3,1,-5],[6,-1,-3],[-6,-2,1]],
             [258,1135,1,362,409,549,806,812],[5,3,3,1]),
            (&[[-8,5,2],[-6,4,-1],[5,-3,-1],[1,5,-8],[-2,5,-3],[-1,7,-5],[1,-7,2],[-5,-6,-3],[-3,-8,2],[3,5,-4],[-5,6,-4],[-7,2,-5],[1,6,3],[-4,-6,1],[4,3,-8],[4,6,-5],[5,-3,-4],[-7,-1,-8],[4,-8,-1],[8,-1,-4],[-3,8,-6],[-4,-3,7],[2,-5,-8],[1,-7,-6]],
             [501,744,1,484,530,581,820,1217],[3,2,2,2]),
            (&[[-7,5,-3],[-6,8,3],[-6,1,3],[3,-7,8],[1,-7,8],[1,4,-8],[4,-5,-1],[-1,-2,-6],[7,2,-5],[2,-7,-4],[-2,4,-5],[-6,-8,3],[3,2,-4],[4,-1,8],[4,6,-7],[7,3,2],[7,1,-5],[1,2,-8],[-8,-5,-3],[-2,5,-1],[2,3,-5],[-2,8,7],[8,-2,-7],[7,-6,3]],
             [14,825,1,84,792,1055,1059,1170],[4,5,6,2]),
            (&[[-1,-3,8],[4,3,1],[6,5,8],[-6,-8,-2],[2,-6,-3],[6,-7,2],[5,-4,-6],[-1,-3,-6],[-5,2,-8],[-5,6,8],[5,6,3],[1,3,-7],[8,6,7],[2,-3,4],[-8,-5,6],[-1,3,4],[-5,-1,-3],[6,1,7],[4,-1,6],[6,2,5],[-4,-8,3],[3,6,7],[-2,7,8],[7,6,-1],[1,8,6]],
             [293,1083,1,9,415,1661,2427,2545],[1,5,2,2]),
        ];
        let mut bank=FunctionBank::default();
        let mut registered=FunctionBank::default();
        let mut checks=0;
        for &(clauses,registration,expected) in fixtures {
            let cnf=Cnf {variables:8,clauses:clauses.iter().map(|c|c.to_vec()).collect()};
            let raw:Vec<_>=clauses.iter().map(|c|c.iter().map(|&v|{
                let x=registration[v.unsigned_abs() as usize-1] as i32;
                if v<0 {-x} else {x}
            }).collect()).collect();
            let root=bank.compile(&raw,registration).unwrap();
            let selected=registered.compile_registered(&raw,registration).unwrap();
            assert_eq!(registered.play_registered(selected,&[[1,1];6]),Some(expected));
            assert_eq!(bank.play(root,&[[1,1];6]),Some(expected));
            assert_eq!(brute(&cnf,&[[1,1];6]),expected);
            use crate::collective_color_rule::{cnf_color,color_boundary};
            for reference in 0..3 {
                assert_eq!(color_boundary(&cnf.clauses,&[[1,1];6],reference),Some(expected));
                for assignment in 0..256usize {
                    let bits=std::array::from_fn(|i|((assignment>>(7-i))&1) as u8);
                    let valid=cnf.clauses.iter().all(|c|c.iter().any(|&v|{
                        (bits[v.unsigned_abs() as usize-1]==1)==(v>0)
                    }));
                    assert_eq!(cnf_color(&cnf.clauses,bits,reference),Some(u8::from(valid)));
                }
            }
            let old=bank.len();
            for seed in 0..27u128 {
                let weights=std::array::from_fn(|i|[1+(seed+i as u128)%3,2+(seed+2*i as u128)%5]);
                assert_eq!(bank.play(root,&weights),Some(brute(&cnf,&weights)));
                assert_eq!(color_boundary(&cnf.clauses,&weights,(seed%3) as u8),Some(brute(&cnf,&weights)));
                assert_eq!(registered.play_registered(selected,&weights),Some(brute(&cnf,&weights)));
                checks+=4;
            }
            assert_eq!(bank.len(),old);
            let mut perm=raw.clone();perm.reverse();
            assert_eq!(bank.compile(&perm,registration),Some(root));
            assert_eq!(bank.len(),old);
        }
        assert_eq!(checks,432);
        assert!(registered.len()<=bank.len());
        assert!(local_view(48).is_none());
        println!("CIPC169_NATIVE_SAMPLES|components=4|weighted_entries={checks}|PASS");
    }

    #[test]
    fn skipped_levels_and_registration_refusals() {
        let mut bank=FunctionBank::default();
        let reg=[1,2,3,4,5,6,7,8];
        let r=bank.compile(&[],reg).unwrap();
        assert_eq!(bank.play(r,&[[2,3];6]),Some([15_625;4]));
        let r=bank.compile(&[vec![]],reg).unwrap();
        assert_eq!(bank.play(r,&[[2,3];6]),Some([0;4]));
        let r=bank.compile(&[vec![1]],reg).unwrap();
        assert_eq!(bank.play(r,&[[1,1];6]),Some([0,0,64,64]));
        assert!(bank.compile(&[vec![9]],reg).is_none());
        assert!(bank.compile(&[vec![0]],reg).is_none());
        assert!(bank.compile(&[],[1,1,3,4,5,6,7,8]).is_none());
        assert!(bank.play(usize::MAX,&[[1,1];6]).is_none());
        assert!(bank.play(1,&[[u128::MAX,1];6]).is_none());
    }
}
