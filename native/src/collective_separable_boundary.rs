//! CIPC177: exact sum of separable boundary functions.
//! Checked u128 arithmetic; term count is capped, not a general complexity bound.
use std::collections::{BTreeMap,BTreeSet};

const TERM_CAP:usize=4096;
const WORK_CAP:usize=4_194_304;
type Rows=Vec<[u128;2]>;
type Terms=BTreeMap<Rows,u128>;

#[derive(Clone,Copy,Debug)]
pub struct Pair {
    pub scope:[usize;2],
    pub values:[u128;4],
}
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct BoundarySum {
    scope:Vec<usize>,
    terms:Terms,
}
pub enum Input<'a> {
    Pair(&'a Pair),
    Sum(&'a BoundarySum),
}
impl Input<'_> {
    fn scope(&self)->&[usize] {
        match self {Self::Pair(p)=>&p.scope,Self::Sum(s)=>&s.scope}
    }
    fn restricted(&self,v:usize,bit:usize)->Option<Terms> {
        let at=self.scope().binary_search(&v).ok()?;
        let mut out=Terms::new();
        match self {
            Self::Pair(p)=>{
                let row=if at==0 {[p.values[2*bit],p.values[2*bit+1]]}
                    else {[p.values[bit],p.values[2+bit]]};
                insert(&mut out,vec![row],1)?;
            }
            Self::Sum(s)=>{
                for (rows,&g) in &s.terms {
                    let scale=g.checked_mul(rows[at][bit])?;
                    if scale==0 {continue;}
                    let mut q=rows.clone();q.remove(at);
                    insert(&mut out,q,scale)?;
                }
            }
        }
        Some(out)
    }
}
fn gcd(mut a:u128,mut b:u128)->u128 {
    while b!=0 {(a,b)=(b,a%b);}a
}
fn insert(out:&mut Terms,mut rows:Rows,mut scale:u128)->Option<()> {
    if scale==0 {return Some(());}
    for r in &mut rows {
        let d=gcd(r[0],r[1]);
        if d==0 {return Some(());}
        scale=scale.checked_mul(d)?;
        r[0]/=d;r[1]/=d;
    }
    let x=out.entry(rows).or_default();
    *x=x.checked_add(scale)?;
    (out.len()<=TERM_CAP).then_some(())
}

impl BoundarySum {
    pub fn scope(&self)->&[usize] {&self.scope}
    pub fn terms(&self)->usize {self.terms.len()}
    /// Exact branch contraction with primitive unary normalization.
    /// Input scopes must be sorted and contain the eliminated variable.
    /// The caller is responsible for original factor ownership.
    pub fn eliminate(inputs:&[Input<'_>],v:usize)->Option<Self> {
        if inputs.is_empty() || inputs.len()>128 {return None;}
        let mut scope=BTreeSet::new();
        for f in inputs {
            let s=f.scope();
            if s.is_empty() || s.len()>49 || s.binary_search(&v).is_err()
                || !s.windows(2).all(|x|x[0]<x[1]) {return None;}
            scope.extend(s.iter().copied().filter(|&q|q!=v));
        }
        let scope:Vec<_>=scope.into_iter().collect();
        if scope.len()>48 {return None;}
        let mut terms=Terms::new();
        let mut work=0usize;
        for bit in 0..2 {
            let mut partial=Terms::from([(vec![[1,1];scope.len()],1)]);
            for f in inputs {
                let indices:Vec<_>=f.scope().iter().filter(|&&q|q!=v)
                    .map(|q|scope.binary_search(q).expect("registered scope")).collect();
                let restricted=f.restricted(v,bit)?;
                let mut next=Terms::new();
                for (p,&g) in &partial {
                    for (q,&h) in &restricted {
                        work+=1;
                        if work>WORK_CAP {return None;}
                        let mut row=p.clone();
                        for (&j,w) in indices.iter().zip(q) {
                            row[j][0]=row[j][0].checked_mul(w[0])?;
                            row[j][1]=row[j][1].checked_mul(w[1])?;
                        }
                        insert(&mut next,row,g.checked_mul(h)?)?;
                    }
                }
                partial=next;
            }
            for (rows,g) in partial {insert(&mut terms,rows,g)?;}
        }
        Some(Self{scope,terms})
    }
    /// Most significant assignment bit corresponds to the first scope address.
    pub fn play(&self,assignment:u64)->Option<u128> {
        if assignment >= (1u64<<self.scope.len()) {return None;}
        let mut total=0u128;
        for (rows,&scale) in &self.terms {
            let mut p=scale;
            for (j,r) in rows.iter().enumerate() {
                p=p.checked_mul(r[((assignment>>(rows.len()-1-j))&1) as usize])?;
            }
            total=total.checked_add(p)?;
        }
        Some(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_w48_width26_boundary() {
        // Original source archive 16228962279, SHA256
        // 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5.
        // All 37 factors in the cluster with eliminated addresses 375 and 31.
        let rows=[
            Pair {scope: [375, 3359], values: [5, 3, 6, 8]},
            Pair {scope: [31, 1816], values: [2, 1, 5, 3]},
            Pair {scope: [375, 2400], values: [4, 2, 7, 4]},
            Pair {scope: [31, 502], values: [1, 4, 3, 1]},
            Pair {scope: [31, 375], values: [3, 1, 3, 3]},
            Pair {scope: [31, 265], values: [1, 3, 2, 4]},
            Pair {scope: [375, 2061], values: [6, 5, 8, 3]},
            Pair {scope: [31, 3443], values: [4, 1, 1, 3]},
            Pair {scope: [31, 293], values: [7, 2, 9, 5]},
            Pair {scope: [375, 2868], values: [2, 2, 5, 1]},
            Pair {scope: [31, 1142], values: [7, 9, 2, 5]},
            Pair {scope: [375, 1520], values: [3, 1, 4, 2]},
            Pair {scope: [375, 1842], values: [5, 6, 3, 8]},
            Pair {scope: [31, 1511], values: [2, 7, 5, 9]},
            Pair {scope: [31, 1520], values: [1, 2, 3, 4]},
            Pair {scope: [375, 2863], values: [3, 5, 4, 4]},
            Pair {scope: [31, 1591], values: [2, 4, 1, 3]},
            Pair {scope: [375, 1708], values: [1, 3, 4, 1]},
            Pair {scope: [375, 1552], values: [1, 2, 3, 5]},
            Pair {scope: [375, 3325], values: [3, 1, 1, 4]},
            Pair {scope: [31, 2868], values: [2, 1, 4, 3]},
            Pair {scope: [31, 1083], values: [3, 1, 4, 2]},
            Pair {scope: [31, 3325], values: [7, 9, 2, 5]},
            Pair {scope: [375, 2121], values: [2, 7, 5, 9]},
            Pair {scope: [375, 1186], values: [3, 4, 1, 2]},
            Pair {scope: [31, 2121], values: [6, 8, 5, 3]},
            Pair {scope: [338, 375], values: [1, 3, 4, 1]},
            Pair {scope: [31, 1708], values: [5, 3, 2, 1]},
            Pair {scope: [31, 1573], values: [7, 4, 4, 2]},
            Pair {scope: [31, 1842], values: [3, 1, 1, 4]},
            Pair {scope: [265, 375], values: [3, 3, 1, 3]},
            Pair {scope: [31, 338], values: [9, 5, 7, 2]},
            Pair {scope: [31, 2863], values: [1, 2, 3, 4]},
            Pair {scope: [375, 929], values: [8, 6, 3, 5]},
            Pair {scope: [31, 348], values: [4, 3, 2, 1]},
            Pair {scope: [31, 1186], values: [1, 3, 2, 5]},
            Pair {scope: [298, 375], values: [3, 3, 1, 3]},
        ];
        let first:Vec<_>=rows.iter().filter(|p|p.scope.contains(&375)).map(Input::Pair).collect();
        let a=BoundarySum::eliminate(&first,375).unwrap();
        assert_eq!((a.scope().len(),a.terms()),(17,2));
        let mut rest:Vec<_>=rows.iter().filter(|p|!p.scope.contains(&375)).map(Input::Pair).collect();
        rest.push(Input::Sum(&a));
        let b=BoundarySum::eliminate(&rest,31).unwrap();
        let expected=[265,293,298,338,348,502,929,1083,1142,1186,1511,1520,1552,1573,1591,1708,1816,1842,2061,2121,2400,2863,2868,3325,3359,3443];
        assert_eq!(b.scope(),&expected);
        assert_eq!(b.terms(),4);
        let generator=crate::collective_conditional_boundary::ConditionalPlan::compile(&rows,&[375,31]).unwrap();
        assert_eq!(generator.boundary(),&expected);
        assert_eq!((generator.width(),generator.output_cells()),(1,3));
        let cut=crate::collective_conditional_boundary::CutsetPlan::compile(&rows,&[31],&[375]).unwrap();
        assert_eq!(cut.boundary(),&expected);
        assert_eq!((cut.width(),cut.branches(),cut.output_cells()),(0,2,2));
        for i in 0..729u64 {
            let x=(i.wrapping_mul(0x9e37_79b9))&((1<<26)-1);
            let mut sum=0u128;
            for a in 0..2 {
                for c in 0..2 {
                    let bit=|v|if v==31 {a} else if v==375 {c} else {
                        let j=expected.binary_search(&v).unwrap();((x>>(25-j))&1) as usize
                    };
                    sum+=rows.iter().map(|p|p.values[2*bit(p.scope[0])+bit(p.scope[1])]).product::<u128>();
                }
            }
            assert_eq!(b.play(x),Some(sum));
            assert_eq!(generator.play(x),Some(sum));
            assert_eq!(cut.play(x),Some(sum));
            for p in [65_521,65_519,4_294_967_291] {
                assert_eq!(cut.play_mod(x,p),Some(sum%p));
            }
        }
        assert!(b.play(1<<26).is_none());
        assert!(BoundarySum::eliminate(&rest,0).is_none());
        let p=Pair{scope:[1,2],values:[u128::MAX;4]};
        let q=Pair{scope:[1,3],values:[2;4]};
        assert!(BoundarySum::eliminate(&[Input::Pair(&p),Input::Pair(&q)],1).is_none());
        println!("CIPC177_NATIVE|width26|terms=4|sampled_values=729|PASS");
    }
}
