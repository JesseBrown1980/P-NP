//! CIPC174: exact scalar-normalized integer boundary block functions.
//! Bounded u128 implementation. Arbitrary-precision source replay is separate.
use std::collections::BTreeMap;

fn gcd(mut a:u128,mut b:u128)->u128 {
    while b!=0 { (a,b)=(b,a%b); }
    a
}

#[derive(Clone,Debug,Eq,PartialEq)]
pub struct BlockFunctions {
    len:usize,
    size:usize,
    dictionary:Vec<Vec<u128>>,
    refs:Vec<(u128,usize)>,
}

impl BlockFunctions {
    /// Intern primitive block functions and retain their exact scalar multipliers.
    pub fn freeze(values:&[u128],size:usize)->Option<Self> {
        if values.is_empty() || values.len()>1_048_576 || !(1..=512).contains(&size) {
            return None;
        }
        let mut index=BTreeMap::new();
        let mut dictionary=Vec::new();
        let mut refs=Vec::new();
        for row in values.chunks(size) {
            let scale=row.iter().copied().fold(0,gcd);
            let primitive=if scale==0 { row.to_vec() }
                else { row.iter().map(|v|v/scale).collect() };
            let id=if let Some(&id)=index.get(&primitive) {id} else {
                let id=dictionary.len();
                index.insert(primitive.clone(),id);
                dictionary.push(primitive);
                id
            };
            refs.push((scale,id));
        }
        Some(Self{len:values.len(),size,dictionary,refs})
    }
    pub fn distinct_functions(&self)->usize {self.dictionary.len()}
    pub fn blocks(&self)->usize {self.refs.len()}
    /// Read a single numerical shadow without reconstructing the full table.
    pub fn play_at(&self,i:usize)->Option<u128> {
        if i>=self.len {return None;}
        let &(scale,id)=self.refs.get(i/self.size)?;
        scale.checked_mul(*self.dictionary.get(id)?.get(i%self.size)?)
    }
    /// Evaluate a weighted linear functional directly on the block functions.
    /// This preserves exactness but is not an arbitrary tensor contraction.
    pub fn weighted_sum(&self,weights:&[u128])->Option<u128> {
        if weights.len()!=self.len {return None;}
        let mut total=0u128;
        for (&(scale,id),w) in self.refs.iter().zip(weights.chunks(self.size)) {
            let row=self.dictionary.get(id)?;
            if row.len()!=w.len() {return None;}
            let mut value=0u128;
            for (&a,&b) in row.iter().zip(w) {
                value=value.checked_add(a.checked_mul(b)?)?;
            }
            total=total.checked_add(scale.checked_mul(value)?)?;
        }
        Some(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proportional_boundary_functions() {
        let mut checks=0;
        for size in [8,9,27,64,81,243,512] {
            let primitive:Vec<u128>=(0..size).map(|i|((i*i+3*i+1)%17) as u128).collect();
            let values:Vec<_>=(0..27u128).flat_map(|s|primitive.iter().map(move |&v|s*v)).collect();
            let f=BlockFunctions::freeze(&values,size).unwrap();
            assert_eq!((f.distinct_functions(),f.blocks()),(2,27));
            for (i,&v) in values.iter().enumerate() {
                assert_eq!(f.play_at(i),Some(v));checks+=1;
            }
            let weights:Vec<_>=(0..values.len()).map(|i|(i%13) as u128).collect();
            assert_eq!(f.weighted_sum(&weights),Some(values.iter().zip(&weights).map(|(&a,&b)|a*b).sum()));
            assert_eq!(f.play_at(values.len()),None);
            assert_eq!(f.weighted_sum(&[]),None);
        }
        assert_eq!(checks,25_488);
    }
    #[test]
    fn partial_blocks_and_overflow_controls() {
        let f=BlockFunctions::freeze(&[0,0,2,4,3,6,5],2).unwrap();
        assert_eq!(f.distinct_functions(),3);
        assert_eq!((0..7).map(|i|f.play_at(i).unwrap()).collect::<Vec<_>>(),[0,0,2,4,3,6,5]);
        assert_eq!(f.weighted_sum(&[1;7]),Some(20));
        assert!(BlockFunctions::freeze(&[],3).is_none());
        assert!(BlockFunctions::freeze(&[1],0).is_none());
        let f=BlockFunctions::freeze(&[u128::MAX,1],1).unwrap();
        assert_eq!(f.weighted_sum(&[2,1]),None);
    }
}
