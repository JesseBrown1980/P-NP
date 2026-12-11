//! Exact logical color fields on the ordered ternary cube.
//! 0,1,2 are phases; 3 is a distinct absent-support state.
//! Cell addresses are implicit in the fixed spatial ordering.
pub type Field = [u8;27];
pub type Transform = [u8;4];

fn point(i:usize)->[u8;3] {[(i/9) as u8,(i/3%3) as u8,(i%3) as u8]}
fn index(x:[u8;3])->usize {usize::from(x[0])*9+usize::from(x[1])*3+usize::from(x[2])}
fn valid(t:Transform)->bool {t.iter().all(|&v|v<3)}
pub fn transform(f:&Field,t:Transform)->Option<Field> {
    if !valid(t) || f.iter().any(|&v|v>3) {return None;}
    Some(std::array::from_fn(|i|{
        let p=point(i);
        let q=std::array::from_fn(|j|(p[j]+3-t[j])%3);
        let c=f[index(q)];
        if c==3 {3} else {(c+t[3])%3}
    }))
}
pub fn compose(t:Transform,u:Transform)->Option<Transform> {
    if !valid(t)||!valid(u) {return None;}
    Some(std::array::from_fn(|i|(t[i]+u[i])%3))
}
pub fn inverse(t:Transform)->Option<Transform> {
    if !valid(t) {return None;}
    Some(t.map(|v|(3-v)%3))
}
/// FREEZE: lexicographically least field under the 81 translations/phases.
/// Keep one restoring transform AND the number of equal minimizing transforms.
/// Multiple registrations indicate symmetry, not missing physical cells.
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct Frozen {
    pub field:Field,
    pub restore:Transform,
    pub multiplicity:u8,
}
fn action(i:usize)->Transform {
    let [x,y,z]=point(i/3);[x,y,z,(i%3) as u8]
}
pub fn freeze(f:&Field)->Option<Frozen> {
    if f.iter().any(|&v|v>3) {return None;}
    let mut out=Frozen{field:*f,restore:[0;4],multiplicity:0};
    for i in 0..81 {
        let t=action(i);
        let g=transform(f,t)?;
        match g.cmp(&out.field) {
            std::cmp::Ordering::Less=>out=Frozen{field:g,restore:inverse(t)?,multiplicity:1},
            std::cmp::Ordering::Equal=>out.multiplicity+=1,
            std::cmp::Ordering::Greater=>{},
        }
    }
    Some(out)
}
pub fn play(f:&Frozen)->Option<Field> {
    // Verify canonical registration and multiplicity, rather than trust a tag.
    let g=transform(&f.field,f.restore)?;
    let check=freeze(&g)?;
    if check.field!=f.field || check.multiplicity!=f.multiplicity {return None;}
    Some(g)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn field_orbits_and_reversible_color_composition() {
        let mut classes=BTreeSet::new();
        for i in 0..27 {
            let a=point(i);
            for c in 0..3 {
                let f=std::array::from_fn(|i|{
                    let p=point(i);
                    (c+a[0]*p[0]+a[1]*p[1]+a[2]*p[2])%3
                });
                let z=freeze(&f).unwrap();
                assert_eq!(z.multiplicity,27);
                assert_eq!(play(&z),Some(f));classes.insert(z.field);
            }
        }
        assert_eq!(classes.len(),27);
        let f=std::array::from_fn(|i|{
            let [x,y,z]=point(i);
            if i==0||i==5 {3} else {(x*y+z+x)%3}
        });
        let z=freeze(&f).unwrap();
        assert_eq!(z.multiplicity,1);
        let mut orbit=BTreeSet::new();
        for i in 0..81 {
            let t=action(i);
            let g=transform(&f,t).unwrap();
            let h=freeze(&g).unwrap();
            assert_eq!(h.field,z.field);
            assert_eq!(play(&h),Some(g));
            orbit.insert(g);
            for j in 0..81 {
                let u=action(j);
                assert_eq!(transform(&transform(&f,u).unwrap(),t),transform(&f,compose(t,u).unwrap()));
            }
        }
        assert_eq!(orbit.len(),81);
        let mut bad=z.clone();bad.multiplicity=2;
        assert!(play(&bad).is_none());
        assert!(freeze(&[4;27]).is_none());
        assert!(transform(&f,[0,0,0,3]).is_none());
        assert_eq!(freeze(&[3;27]).unwrap().multiplicity,81);
    }
}
