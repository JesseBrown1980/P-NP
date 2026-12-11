//! CIPC166: spectral inheritance on the SAME 27-cell cube.
//! Exact finite-field arithmetic, not arbitrary SAT or cryptographic recovery.
use crate::collective_composed::MODULUS;
use crate::collective_reversible::{Pair,Rule};
const ROOT:i128=16_673;
const INV27:i128=41_254;
type Mat=[[i128;2];2];
fn digit(i:usize,k:usize)->usize {(i/3usize.pow(k as u32))%3}
fn phase(k:usize,x:usize,inverse:bool)->i128 {
    let n=(0..3).map(|i|digit(k,i)*digit(x,i)).sum::<usize>()%3;
    let powers=[1,ROOT,48_847];
    powers[if inverse {(3-n)%3} else {n}]
}
fn shift(rule:Rule,d:usize)->Option<usize> {
    let a=rule.register(0)?;
    let b=rule.register(d)?;
    Some((0..3).map(|k|((digit(b,k)+3-digit(a,k))%3)*3usize.pow(k as u32)).sum())
}
fn neg(d:usize)->usize {
    (0..3).map(|k|((3-digit(d,k))%3)*3usize.pow(k as u32)).sum()
}
fn mul(a:Mat,b:Mat)->Mat {
    std::array::from_fn(|i|std::array::from_fn(|j|
        (a[i][0]*b[0][j]+a[i][1]*b[1][j])%MODULUS))
}
fn mode(rule:Rule,k:usize,inverse:bool)->Option<Mat> {
    let ds=[shift(rule,1)?,shift(rule,3)?,shift(rule,9)?];
    let a=ds.iter().map(|&d|phase(k,d,false)).sum::<i128>()%MODULUS;
    let b=phase(k,neg(ds[0]),false);
    let c=(1+a*b)%MODULUS;
    Some(if inverse {[[c,(-a).rem_euclid(MODULUS)],[(-b).rem_euclid(MODULUS),1]]}
        else {[[1,a],[b,c]]})
}
fn transform(x:&Pair<27>,inverse:bool)->Pair<27> {
    x.map(|row|std::array::from_fn(|k|{
        let n=row.iter().enumerate().map(|(i,&v)|phase(k,i,inverse)*v.rem_euclid(MODULUS)).sum::<i128>()%MODULUS;
        if inverse {n*INV27%MODULUS} else {n}
    }))
}
/// A compiled operator, not the results of any particular initial state.
pub struct SpectralGroup([Mat;27]);
impl SpectralGroup {
    pub fn compile(rule:Rule,level:u8,inverse:bool)->Option<Self> {
        if level>10 {return None;}
        let mut out=[[[0;2];2];27];
        for (k,v) in out.iter_mut().enumerate() {
            let mut m=mode(rule,k,inverse)?;
            for _ in 0..level {m=mul(mul(m,m),m);}
            *v=m;
        }
        Some(Self(out))
    }
    pub fn play(&self,input:&Pair<27>)->Pair<27> {
        let x=transform(input,false);
        let y=std::array::from_fn(|i|std::array::from_fn(|k|
            (self.0[k][i][0]*x[0][k]+self.0[k][i][1]*x[1][k])%MODULUS));
        transform(&y,true)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::collective_composed::CubeGroup;
    fn probe(seed:i128)->Pair<27>{
        std::array::from_fn(|f|std::array::from_fn(|i|{
            let k=i as i128+1;
            (17*k*k*k+11*(f as i128+1)*k*k+seed*k).rem_euclid(MODULUS)
        }))
    }
    #[test]
    fn all_views_agree_with_inherited_convolution(){
        assert_eq!(ROOT*ROOT%MODULUS,48_847);
        assert_eq!(ROOT*48_847%MODULUS,1);
        assert_eq!(27*INV27%MODULUS,1);
        let mut checks=0;
        for id in 0..48 {
            let r=Rule::new(id).unwrap();
            for level in [2,5,8]{
                let x=probe(i128::from(id));
                let y=SpectralGroup::compile(r,level,false).unwrap().play(&x);
                assert_eq!(y,CubeGroup::compile(r,level,false).unwrap().play(&x));
                assert_eq!(SpectralGroup::compile(r,level,true).unwrap().play(&y),x);
                checks+=108;
            }
        }
        assert_eq!(checks,15_552);
        println!("CIPC166_MODES|views=48|coordinates={checks}|PASS");
    }
    #[test]
    fn long_sequential_witness(){
        let mut checks=0;
        for id in [0,19] {
            let r=Rule::new(id).unwrap();
            let x=probe(i128::from(id)+243);
            let mut y=x;
            for step in 1..=59_049 {
                y=r.cube(&y,false).unwrap().map(|v|v.map(|n|n.rem_euclid(MODULUS)));
                if step==19_683 || step==59_049 {
                    let level=if step==19_683 {9} else {10};
                    assert_eq!(SpectralGroup::compile(r,level,false).unwrap().play(&x),y);
                    assert_eq!(SpectralGroup::compile(r,level,true).unwrap().play(&y),x);
                    checks+=108;
                }
            }
        }
        assert_eq!(checks,432);
        assert!(SpectralGroup::compile(Rule::new(0).unwrap(),11,false).is_none());
        println!("CIPC166_LONG|coordinates={checks}|steps=59049|PASS");
    }
}
