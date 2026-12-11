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

/// Registered input tensors have sorted, unique Boolean variable addresses.
pub type ScopedFactor<'a> = (&'a [usize], &'a BlockFunctions);
type ProductCache = BTreeMap<Vec<Vec<u128>>, (u128, Vec<u128>)>;

#[derive(Default,Debug,Eq,PartialEq)]
pub struct ContractionWork {
    pub blocks:usize,
    pub slice_values:usize,
    pub primitive_products:usize,
    pub inherited_products:usize,
}

fn primitive(mut row:Vec<u128>)->(u128,Vec<u128>) {
    let g=row.iter().copied().fold(0,gcd);
    if g!=0 {for v in &mut row {*v/=g;}}
    (g,row)
}

fn branch(factors:&[ScopedFactor<'_>],maps:&[Vec<Option<usize>>],start:usize,
          n:usize,bit:usize,cache:&mut ProductCache,work:&mut ContractionWork)
          ->Option<(u128,Vec<u128>)> {
    let mut scale=1u128;
    let mut rows=Vec::new();
    for ((_,f),map) in factors.iter().zip(maps) {
        let mut row=Vec::with_capacity(n);
        for a in start..start+n {
            let i=map.iter().fold(0,|i,k|2*i+k.map_or(bit,|k|(a>>k)&1));
            row.push(f.play_at(i)?);
            work.slice_values+=1;
        }
        let (g,p)=primitive(row);
        if g==0 {return Some((0,vec![0;n]));}
        scale=scale.checked_mul(g)?;
        if p.iter().any(|&v|v!=1) {rows.push(p);}
    }
    if let Some((g,p))=cache.get(&rows) {
        work.inherited_products+=1;
        return Some((scale.checked_mul(*g)?,p.clone()));
    }
    let mut row=vec![1u128;n];
    for p in &rows {
        for (v,&w) in row.iter_mut().zip(p) {
            *v=v.checked_mul(w)?;
            work.primitive_products+=1;
        }
    }
    let (g,p)=primitive(row);
    if cache.len()<128 {cache.insert(rows,(g,p.clone()));}
    Some((scale.checked_mul(g)?,p))
}

/// Eliminate one Boolean variable by exact branch products and sums.
/// Build only one output block at a time; never allocate a dense output tensor.
/// Bounded u128 arithmetic and <=20 output variables; overflow is a refusal.
pub fn eliminate_registered(factors:&[ScopedFactor<'_>],variable:usize,size:usize)
    ->Option<(Vec<usize>,BlockFunctions,ContractionWork)> {
    if factors.is_empty() || factors.len()>64 || !(1..=512).contains(&size) {return None;}
    let mut scope=std::collections::BTreeSet::new();
    for (s,f) in factors {
        if s.is_empty() || s.len()>21 || !s.windows(2).all(|w|w[0]<w[1]) ||
            s.binary_search(&variable).is_err() || f.len!=(1usize<<s.len()) {return None;}
        scope.extend(s.iter().copied().filter(|&v|v!=variable));
    }
    let scope:Vec<_>=scope.into_iter().collect();
    if scope.len()>20 {return None;}
    let maps:Vec<Vec<_>>=factors.iter().map(|(s,_)|s.iter().map(|v|
        scope.binary_search(v).ok().map(|k|scope.len()-1-k)).collect()).collect();
    let len=1usize<<scope.len();
    let mut out=BlockFunctions {len,size,dictionary:Vec::new(),refs:Vec::new()};
    let mut index=BTreeMap::new();
    let mut cache=ProductCache::new();
    let mut work=ContractionWork::default();
    for start in (0..len).step_by(size) {
        let n=(len-start).min(size);
        let (a,x)=branch(factors,&maps,start,n,0,&mut cache,&mut work)?;
        let (b,y)=branch(factors,&maps,start,n,1,&mut cache,&mut work)?;
        let row=x.iter().zip(y).map(|(&u,v)|a.checked_mul(u)?.checked_add(b.checked_mul(v)?))
            .collect::<Option<Vec<_>>>()?;
        let (g,p)=primitive(row);
        let id=if let Some(&id)=index.get(&p) {id} else {
            let id=out.dictionary.len();
            index.insert(p.clone(),id);out.dictionary.push(p);id
        };
        out.refs.push((g,id));
        work.blocks+=1;
    }
    Some((scope,out,work))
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
    fn original_w48_first_bucket_streamed() {
        // CIPC175 original w48 source, first min-fill elimination address 3098.
        let rows: [([usize;2],[u128;4]);14] = [
            ([2812,3098],[1,4,3,1]),([298,3098],[2,1,4,3]),
            ([293,3098],[4,4,5,3]),([2512,3098],[8,6,3,5]),
            ([1511,3098],[2,4,1,3]),([2750,3098],[5,3,4,4]),
            ([265,3098],[4,7,2,4]),([3098,3443],[7,4,4,2]),
            ([3098,3325],[5,6,3,8]),([1816,3098],[1,2,3,5]),
            ([348,3098],[3,3,3,1]),([2358,3098],[7,4,4,2]),
            ([2868,3098],[4,2,7,4]),([1520,3098],[3,5,1,2]),
        ];
        let packed:Vec<_>=rows.iter().map(|(_,v)|BlockFunctions::freeze(v,2).unwrap()).collect();
        let factors:Vec<ScopedFactor<'_>>=rows.iter().zip(&packed).map(|((s,_),f)|(s.as_slice(),f)).collect();
        let expected_scope=[265,293,298,348,1511,1520,1816,2358,2512,2750,2812,2868,3325,3443];
        let mut checks=0;
        for size in [27,256] {
            let (scope,out,work)=eliminate_registered(&factors,3098,size).unwrap();
            assert_eq!(scope,expected_scope);
            for a in 0..(1<<14) {
                let expected=(0..2).map(|bit|rows.iter().map(|(s,t)|{
                    let address=|v|if v==3098 {bit} else {
                        let k=expected_scope.iter().position(|&q|q==v).unwrap();
                        (a>>(13-k))&1
                    };
                    t[2*address(s[0])+address(s[1])]
                }).product::<u128>()).sum();
                assert_eq!(out.play_at(a),Some(expected));
                checks+=1;
            }
            assert_eq!(work.blocks,(1usize<<14).div_ceil(size));
        }
        assert_eq!(checks,32_768);
        assert!(eliminate_registered(&factors,0,256).is_none());
        assert!(eliminate_registered(&factors,3098,0).is_none());
        let x=BlockFunctions::freeze(&[u128::MAX,1],2).unwrap();
        let y=BlockFunctions::freeze(&[2,1],2).unwrap();
        assert!(eliminate_registered(&[(&[1],&x),(&[1],&y)],1,1).is_none());
        println!("CIPC175_NATIVE|original_w48_first_bucket|entries={checks}|PASS");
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
