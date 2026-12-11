//! CIPC202: total ternary rule fields satisfying diagonal color equivariance.
//! Independent of RGB rendering. Values 0,1,2 are palette symbols in F3.
//! Absent cells are not accepted by these total rule operations.
pub type RuleField=[u8;27];

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct ColorRule([u8;9]);

fn at(a:u8,b:u8,c:u8)->usize {
    9*usize::from(a)+3*usize::from(b)+usize::from(c)
}

impl ColorRule {
    pub fn new(h:[u8;9])->Option<Self> {
        h.iter().all(|&v|v<3).then_some(Self(h))
    }
    pub fn grid(&self)->[u8;9] {self.0}
    fn eval(&self,a:u8,b:u8,c:u8)->u8 {
        let i=3*usize::from((b+3-a)%3)+usize::from((c+3-a)%3);
        (a+self.0[i])%3
    }
    pub fn expand(&self)->RuleField {
        std::array::from_fn(|i|self.eval((i/9) as u8,(i/3%3) as u8,(i%3) as u8))
    }
    /// Only the equivariant family can be frozen to nine palette symbols.
    pub fn freeze(f:&RuleField)->Option<Self> {
        let h=Self::new(f[..9].try_into().ok()?)?;
        (h.expand()==*f).then_some(h)
    }
    /// Compose on the normalized color grid only. Closure under uniform
    /// phase shift proves that these nine outputs determine the full rule.
    pub fn compose(&self,g:&Self,h:&Self,i:&Self)->Self {
        Self(std::array::from_fn(|j|self.eval(g.0[j],h.0[j],i.0[j])))
    }
    /// Apply the rule to three co-registered color fields.
    pub fn play(&self,a:&RuleField,b:&RuleField,c:&RuleField)->Option<RuleField> {
        if a.iter().chain(b).chain(c).any(|&v|v>=3) {return None;}
        Some(std::array::from_fn(|i|self.eval(a[i],b[i],c[i])))
    }
}
/// Independent full-grid substitution. Reject symbols outside the palette.
pub fn full_compose(f:&RuleField,g:&RuleField,h:&RuleField,i:&RuleField)->Option<RuleField> {
    if f.iter().chain(g).chain(h).chain(i).any(|&v|v>=3) {return None;}
    Some(std::array::from_fn(|j|f[at(g[j],h[j],i[j])]))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn digits(mut n:u32)->[u8;9] {
        std::array::from_fn(|_|{let d=(n%3) as u8;n/=3;d})
    }
    #[test]
    fn exhaustive_nine_color_rules() {
        let mut cells=0;
        let mut identities=0;
        for n in 0..19_683 {
            let g=ColorRule::new(digits(n)).unwrap();
            let f=g.expand();
            assert_eq!(ColorRule::freeze(&f),Some(g));
            for a in 0..3 {
                for b in 0..3 {
                    for c in 0..3 {
                        cells+=1;
                        for t in 0..3 {
                            assert_eq!(f[at((a+t)%3,(b+t)%3,(c+t)%3)],(f[at(a,b,c)]+t)%3);
                            identities+=1;
                        }
                    }
                }
            }
        }
        assert_eq!((cells,identities),(531_441,1_594_323));
        let f=ColorRule::new([0;9]).unwrap().expand();
        for i in 9..27 {
            let mut bad=f;bad[i]=(bad[i]+1)%3;
            assert!(ColorRule::freeze(&bad).is_none());
        }
        assert!(ColorRule::new([3;9]).is_none());
        assert!(ColorRule::freeze(&[3;27]).is_none());
    }
    #[test]
    fn inherited_composition_and_color_play() {
        let mut seed=20261211u32;
        let mut draw=|| {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            ColorRule::new(digits(seed%19_683)).unwrap()
        };
        let mut count=0;
        for depth in [3,9,27,81,243] {
            for _ in 0..27 {
                let mut f=draw();
                for _ in 0..depth {
                    let (g,h,i)=(draw(),draw(),draw());
                    let result=f.compose(&g,&h,&i);
                    let full=full_compose(&f.expand(),&g.expand(),&h.expand(),&i.expand());
                    assert_eq!(full,Some(result.expand()));
                    assert_eq!(f.play(&g.expand(),&h.expand(),&i.expand()),full);
                    f=result;count+=1;
                }
            }
        }
        assert_eq!(count,9801);
        assert!(draw().play(&[0;27],&[3;27],&[1;27]).is_none());
        assert!(full_compose(&[3;27],&[0;27],&[0;27],&[0;27]).is_none());
    }
}
