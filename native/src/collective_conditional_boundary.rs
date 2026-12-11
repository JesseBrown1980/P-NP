//! CIPC179: reusable conditional boundary query on the original inner graph.
//! Exact checked u128; supplied elimination order, bounded width, no full count claim.
use crate::collective_separable_boundary::Pair;
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone)]
struct Step {
    ids: Vec<usize>,
    maps: Vec<Vec<usize>>,
    axis: usize,
    width: usize,
}
pub struct ConditionalPlan {
    boundary: Vec<usize>,
    inside: Vec<usize>,
    pairs: Vec<Pair>,
    inner: Vec<usize>,
    cross: Vec<(usize,usize,usize,bool)>,
    steps: Vec<Step>,
    final_ids: Vec<usize>,
    width: usize,
    cells: usize,
}
impl ConditionalPlan {
    /// Order lists each eliminated interior address exactly once.
    /// Pair factors must have at least one interior endpoint.
    pub fn compile(pairs:&[Pair],order:&[usize])->Option<Self> {
        if pairs.is_empty() || pairs.len()>8192 || order.is_empty() || order.len()>48 {
            return None;
        }
        let set:BTreeSet<_>=order.iter().copied().collect();
        if set.len()!=order.len() || set.contains(&0) {return None;}
        let inside:Vec<_>=set.iter().copied().collect();
        let mut ext=BTreeSet::new();
        for p in pairs {
            let [a,b]=p.scope;
            if a==0 || a>=b || (!set.contains(&a) && !set.contains(&b)) {return None;}
            ext.extend(p.scope.into_iter().filter(|v|!set.contains(v)));
        }
        let boundary:Vec<_>=ext.into_iter().collect();
        if boundary.len()>48 {return None;}
        let mut active:BTreeMap<usize,Vec<usize>>=inside.iter().enumerate().map(|(i,&v)|(i,vec![v])).collect();
        let mut inner=Vec::new();
        let mut cross=Vec::new();
        for (i,p) in pairs.iter().enumerate() {
            let [a,b]=p.scope;
            match (inside.binary_search(&a),inside.binary_search(&b)) {
                (Ok(_),Ok(_))=>{
                    active.insert(inside.len()+inner.len(),p.scope.to_vec());
                    inner.push(i);
                }
                (Ok(j),Err(_))=>cross.push((i,j,boundary.binary_search(&b).ok()?,true)),
                (Err(_),Ok(j))=>cross.push((i,j,boundary.binary_search(&a).ok()?,false)),
                _=>return None,
            }
        }
        let mut next=active.len();
        let mut steps=Vec::new();
        let (mut width,mut cells)=(0,0usize);
        for &v in order {
            let ids:Vec<_>=active.iter().filter(|(_,s)|s.contains(&v)).map(|(&i,_)|i).collect();
            let union:BTreeSet<_>=ids.iter().flat_map(|i|active[i].iter().copied()).collect();
            let union:Vec<_>=union.into_iter().collect();
            if union.is_empty() || union.len()>19 {return None;}
            let axis=union.binary_search(&v).ok()?;
            let w=union.len()-1;
            width=width.max(w);
            cells=cells.checked_add(1usize<<w)?;
            if cells>4_194_304 {return None;}
            let maps=ids.iter().map(|i|active[i].iter().map(|q|union.len()-1-union.binary_search(q).expect("registered scope")).collect()).collect();
            for i in &ids {active.remove(i);}
            let out=union.into_iter().filter(|&q|q!=v).collect();
            active.insert(next,out);next+=1;
            steps.push(Step{ids,maps,axis:w-axis,width:w});
        }
        if active.values().any(|s|!s.is_empty()) {return None;}
        Some(Self{boundary,inside,pairs:pairs.to_vec(),inner,cross,steps,final_ids:active.keys().copied().collect(),width,cells})
    }
    pub fn boundary(&self)->&[usize] {&self.boundary}
    pub fn width(&self)->usize {self.width}
    pub fn output_cells(&self)->usize {self.cells}
    /// The most significant assignment bit is the first sorted boundary address.
    pub fn play(&self,a:u64)->Option<u128> {
        if a>=1u64<<self.boundary.len() {return None;}
        let mut vals=vec![vec![1u128;2];self.inside.len()];
        for &(i,j,k,first) in &self.cross {
            let bit=((a>>(self.boundary.len()-1-k))&1) as usize;
            let t=self.pairs[i].values;
            for (v,x) in vals[j].iter_mut().enumerate() {
                let index=if first {2*v+bit} else {2*bit+v};
                *x=x.checked_mul(t[index])?;
            }
        }
        vals.extend(self.inner.iter().map(|&i|self.pairs[i].values.to_vec()));
        for s in &self.steps {
            let mut out=Vec::with_capacity(1<<s.width);
            let low_mask=(1usize<<s.axis)-1;
            for x in 0..1usize<<s.width {
                let base=((x&!low_mask)<<1)|(x&low_mask);
                let mut total=0u128;
                for bit in 0..2 {
                    let at=base|(bit<<s.axis);
                    let mut prod=1u128;
                    for (&i,map) in s.ids.iter().zip(&s.maps) {
                        let index=map.iter().fold(0,|a,&j|2*a+((at>>j)&1));
                        prod=prod.checked_mul(*vals[i].get(index)?)?;
                    }
                    total=total.checked_add(prod)?;
                }
                out.push(total);
            }
            for &i in &s.ids {vals[i]=Vec::new();}
            vals.push(out);
        }
        self.final_ids.iter().try_fold(1u128,|a,&i|a.checked_mul(*vals[i].first()?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conditional_chain_and_refusals() {
        let pairs:Vec<_>=(1..=16).map(|i|Pair{scope:[i,i+1],values:[2,3,5,7]}).collect();
        let order:Vec<_>=(1..=16).collect();
        let g=ConditionalPlan::compile(&pairs,&order).unwrap();
        assert_eq!(g.boundary(),&[17]);
        assert_eq!((g.width(),g.output_cells()),(1,31));
        let mut expect=[1u128;2];
        for _ in 0..16 {expect=[2*expect[0]+5*expect[1],3*expect[0]+7*expect[1]];}
        assert_eq!([g.play(0).unwrap(),g.play(1).unwrap()],expect);
        assert!(g.play(2).is_none());
        assert!(ConditionalPlan::compile(&pairs,&[1,1]).is_none());
        assert!(ConditionalPlan::compile(&pairs,&[17]).is_none());
        let p=Pair{scope:[1,2],values:[u128::MAX;4]};
        let q=Pair{scope:[1,3],values:[2;4]};
        assert!(ConditionalPlan::compile(&[p,q],&[1]).unwrap().play(0).is_none());
    }
}
