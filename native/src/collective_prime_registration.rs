//! Exact gap/radical registration for bounded prime pairs.
//! Elementary abc identity, not an abc-conjecture proof, factoring shortcut,
//! or implementation of the unpublished candidate absolute shtuka.
fn prime(n:u32)->bool {
    if n<2 {return false;}
    let mut d=2;
    while d<=n/d {
        if n%d==0 {return false;}
        d+=1;
    }
    true
}
fn radical(mut n:u32)->Option<u32> {
    if n==0 {return None;}
    let mut r=1u32;
    let mut d=2;
    while d<=n/d {
        if n%d==0 {
            r=r.checked_mul(d)?;
            while n%d==0 {n/=d;}
        }
        d+=1;
    }
    r.checked_mul(n)
}
fn isqrt(n:u128)->u128 {
    let (mut a,mut b)=(0,1u128<<64);
    while b-a>1 {
        let m=a+(b-a)/2;
        if m<=n/m {a=m;} else {b=m;}
    }
    a
}
/// For distinct ordered u32 primes p<q, return (q-p,rad(p*(q-p)*q)).
pub fn register(p:u32,q:u32)->Option<(u32,u128)> {
    let gap=q.checked_sub(p)?;
    if gap==0 || !prime(p) || !prime(q) {return None;}
    Some((gap,u128::from(p)*u128::from(q)*u128::from(radical(gap)?)))
}
/// Recover and validate the pair from its gap and supplied radical.
/// The radical is additional information, not derivable from the gap alone.
pub fn recover(gap:u32,r:u128)->Option<(u32,u32)> {
    let f=u128::from(radical(gap)?);
    if r==0 || r%f!=0 {return None;}
    let product=r/f;
    let d=u128::from(gap);
    let disc=(d*d).checked_add(product.checked_mul(4)?)?;
    let root=isqrt(disc);
    if root*root!=disc || root<d || (root-d)%2!=0 {return None;}
    let p=u32::try_from((root-d)/2).ok()?;
    let q=p.checked_add(gap)?;
    (register(p,q)==Some((gap,r))).then_some((p,q))
}
/// Ordered group registration: all positive adjacent gaps plus the endpoint
/// abc radical. The gaps alone or endpoint radical alone are insufficient.
pub fn register_group(ps:&[u32])->Option<(Vec<u32>,u128)> {
    if !(2..=48).contains(&ps.len()) || !ps.iter().all(|&p|prime(p)) {return None;}
    let gaps=ps.windows(2).map(|w|w[1].checked_sub(w[0]).filter(|&d|d!=0))
        .collect::<Option<Vec<_>>>()?;
    let (_,r)=register(ps[0],*ps.last()?)?;
    Some((gaps,r))
}
pub fn recover_group(gaps:&[u32],r:u128)->Option<Vec<u32>> {
    if !(1..=47).contains(&gaps.len()) || gaps.contains(&0) {return None;}
    let span=gaps.iter().try_fold(0u32,|a,&d|a.checked_add(d))?;
    let (p,q)=recover(span,r)?;
    let mut ps=vec![p];
    for &d in gaps {
        let v=ps.last()?.checked_add(d)?;
        if !prime(v) {return None;}
        ps.push(v);
    }
    (*ps.last()?==q).then_some(ps)
}
/// CIPC198: cubic multiplicative character on the units modulo 27.
/// Phase exponent 0 means the root of unity 1, NOT the nonunit/zero state.
/// The order-three character factors through reduction modulo 9.
/// Candidate bridge to Trime Law 10, not a historical Anti-Prime formula.
pub fn cubic_phase(n:u32)->Option<u8> {
    match n%9 {
        1|8=>Some(0),
        2|7=>Some(1),
        4|5=>Some(2),
        _=>None,
    }
}
/// Recover a constant phase registration only when both vectors have
/// identical nonunit support and at least one jointly defined phase.
pub fn phase_offset(a:&[u32],b:&[u32])->Option<u8> {
    if a.len()!=b.len() || a.is_empty() || a.len()>8192 {return None;}
    let mut offset=None;
    for (&x,&y) in a.iter().zip(b) {
        match (cubic_phase(x),cubic_phase(y)) {
            (None,None)=>{},
            (Some(p),Some(q))=>{
                let d=(q+3-p)%3;
                if offset.is_some_and(|o|o!=d) {return None;}
                offset=Some(d);
            }
            _=>return None,
        }
    }
    offset
}

/// Coordinate tower for units modulo 3^k, k <= 20.
/// A coordinate (s,j) represents (-1)^s * 4^j.  Nonunits are refused.
/// The low trits of j agree under reduction to smaller ternary floors.
fn ternary_modulus(k:u32)->Option<u64> {
    (1..=20).contains(&k).then(||3u64.pow(k))
}
fn pow4(mut j:u64,m:u64)->u64 {
    let (mut a,mut b)=(1u64,4%m);
    while j!=0 {
        if j&1!=0 {a=a*b%m;}
        b=b*b%m;j>>=1;
    }
    a
}
pub fn freeze_unit(n:u64,k:u32)->Option<(u8,u64)> {
    let m=ternary_modulus(k)?;
    if n>=m || n%3==0 {return None;}
    let s=u8::from(n%3==2);
    let a=if s==0 {n} else {m-n};
    let (mut j,mut stride,mut p)=(0,1,3);
    for _ in 1..k {
        p*=3;
        let d=(a%p+p-pow4(j,p))%p;
        if d%(p/3)!=0 {return None;}
        j+=stride*(d/(p/3));stride*=3;
    }
    Some((s,j))
}
pub fn play_unit(s:u8,j:u64,k:u32)->Option<u64> {
    let m=ternary_modulus(k)?;
    if s>1 || j>=m/3 {return None;}
    let a=pow4(j,m);
    Some(if s==0 {a} else {m-a})
}
pub fn compose_units(a:(u8,u64),b:(u8,u64),k:u32)->Option<(u8,u64)> {
    let m=ternary_modulus(k)?/3;
    if a.0>1 || b.0>1 || a.1>=m || b.1>=m {return None;}
    Some((a.0^b.0,(a.1+b.1)%m))
}

/// Exact logical color coordinate, not a physical RGB/wavelength calculation.
/// Valuation is the radial level; sign is complementary color; exponent
/// supplies ternary color digits. Zero has the sole canonical code (k,0,0).
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct ColorCoordinate {
    pub valuation:u32,
    pub sign:u8,
    pub exponent:u64,
}
pub fn freeze_color(mut n:u64,k:u32)->Option<ColorCoordinate> {
    let m=ternary_modulus(k)?;
    if n>=m {return None;}
    if n==0 {return Some(ColorCoordinate{valuation:k,sign:0,exponent:0});}
    let mut valuation=0;
    while n%3==0 {n/=3;valuation+=1;}
    let (sign,exponent)=freeze_unit(n,k-valuation)?;
    Some(ColorCoordinate{valuation,sign,exponent})
}
pub fn play_color(c:ColorCoordinate,k:u32)->Option<u64> {
    ternary_modulus(k)?;
    if c.valuation==k && c.sign==0 && c.exponent==0 {return Some(0);}
    if c.valuation>=k {return None;}
    Some(3u64.pow(c.valuation)*play_unit(c.sign,c.exponent,k-c.valuation)?)
}
pub fn multiply_colors(a:ColorCoordinate,b:ColorCoordinate,k:u32)->Option<ColorCoordinate> {
    play_color(a,k)?;play_color(b,k)?;
    let valuation=a.valuation+b.valuation;
    if valuation>=k {return Some(ColorCoordinate{valuation:k,sign:0,exponent:0});}
    Some(ColorCoordinate{valuation,sign:a.sign^b.sign,
        exponent:(a.exponent+b.exponent)%3u64.pow(k-valuation-1)})
}
pub fn opposite_color(mut c:ColorCoordinate,k:u32)->Option<ColorCoordinate> {
    play_color(c,k)?;
    if c.valuation<k {c.sign^=1;}
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn cubic_unit_character_and_gap_collision() {
        let units:Vec<_>=(0..27).filter(|n|n%3!=0).collect();
        let mut classes=[0;3];
        for &a in &units {
            let p=cubic_phase(a).unwrap();
            classes[usize::from(p)]+=1;
            for &b in &units {
                assert_eq!(cubic_phase(a*b),Some((p+cubic_phase(b).unwrap())%3));
            }
        }
        assert_eq!(classes,[6,6,6]);
        for a in (0..27).step_by(3) {assert_eq!(cubic_phase(a),None);}
        let a=[12323,12329,12343,12347,12373,12377,12379,12391,12401,12409,12413,12421,12433,12437];
        let b=a.map(|n|n+24150);
        let mut differences=[0;3];
        for (&x,&y) in a.iter().zip(&b) {
            assert_eq!(x%3,y%3);
            assert_eq!((x+2)%4,y%4);
            let d=(cubic_phase(y).unwrap()+3-cubic_phase(x).unwrap())%3;
            differences[usize::from(d)]+=1;
        }
        assert_eq!(differences,[0,7,7]);
        assert_eq!(phase_offset(&a,&b),None);
        assert_eq!(phase_offset(&a,&a.map(|v|2*v)),Some(1));
        assert_eq!(phase_offset(&[3,1],&[6,2]),Some(1));
        assert_eq!(phase_offset(&[3,1],&[1,2]),None);
        assert_eq!(phase_offset(&[3,6],&[6,9]),None);
        assert_eq!(phase_offset(&[1],&[]),None);
    }

    #[test]
    fn exact_ternary_unit_tower() {
        let (mut units,mut nonunits,mut products,mut reductions)=(0,0,0,0);
        for k in 1..=10 {
            let m=3u64.pow(k);
            let mut x=1;
            for j in 0..m/3 {
                for (n,s) in [(x,0),(m-x,1)] {
                    let a=(s,j);
                    assert_eq!(freeze_unit(n,k),Some(a));
                    assert_eq!(play_unit(s,j,k),Some(n));
                    if k>1 {
                        assert_eq!(freeze_unit(n%(m/3),k-1),Some((s,j%(m/9))));
                        assert_eq!(cubic_phase(n as u32),Some(((2*j)%3) as u8));
                        reductions+=1;
                    }
                    for v in [1,2,4,5,7,8,m-1] {
                        let b=freeze_unit(v%m,k).unwrap();
                        let c=compose_units(a,b,k).unwrap();
                        assert_eq!(play_unit(c.0,c.1,k),Some(n*v%m));
                        products+=1;
                    }
                    units+=1;
                }
                x=x*4%m;
            }
            assert_eq!(x,1);
            for n in (0..m).step_by(3) {
                assert!(freeze_unit(n,k).is_none());nonunits+=1;
            }
        }
        assert_eq!((units,nonunits,products,reductions),(59048,29524,413336,59046));
        let m=3u64.pow(20);
        for n in [1,2,m-2,m-1] {
            let (s,j)=freeze_unit(n,20).unwrap();
            assert_eq!(play_unit(s,j,20),Some(n));
        }
        assert!(freeze_unit(27,3).is_none());
        assert!(freeze_unit(1,21).is_none());
        assert!(play_unit(2,0,3).is_none());
        assert!(play_unit(0,9,3).is_none());
    }

    #[test]
    fn color_coordinates_all_radial_levels() {
        let (mut round,mut products,mut opposites)=(0,0,0);
        for k in 1..=8 {
            let m=3u64.pow(k);
            let mut levels=vec![0;k as usize+1];
            let all:Vec<_>=(0..m).map(|n|freeze_color(n,k).unwrap()).collect();
            for (n,&a) in (0..m).zip(&all) {
                assert_eq!(play_color(a,k),Some(n));round+=1;
                levels[a.valuation as usize]+=1;
                assert_eq!(play_color(opposite_color(a,k).unwrap(),k),Some((m-n)%m));
                if n!=0 {opposites+=1;}
                let bs:Vec<_>=if k<=5 {(0..m).collect()} else {vec![0,1,2,3,4,5,7,8,9,27,m-1,m/2]};
                for b in bs {
                    assert_eq!(play_color(multiply_colors(a,all[b as usize],k).unwrap(),k),Some(n*b%m));
                    products+=1;
                }
            }
            if k==3 {assert_eq!(levels,[18,6,2,1]);}
        }
        assert_eq!((round,products,opposites),(9840,180153,9832));
        assert!(play_color(ColorCoordinate{valuation:3,sign:1,exponent:0},3).is_none());
        assert!(play_color(ColorCoordinate{valuation:1,sign:0,exponent:3},3).is_none());
        assert!(freeze_color(27,3).is_none());
    }

    #[test]
    fn first_ten_thousand_prime_pairs() {
        let ps:Vec<_>=(2..104730).filter(|&n|prime(n)).take(10_000).collect();
        assert_eq!(ps.len(),10_000);
        let mut gaps=BTreeSet::new();
        let mut keys=BTreeSet::new();
        for w in ps.windows(2) {
            let (d,r)=register(w[0],w[1]).unwrap();
            assert_eq!(recover(d,r),Some((w[0],w[1])));
            gaps.insert(d);
            assert!(keys.insert((d,r)));
        }
        assert_eq!((gaps.len(),keys.len()),(34,9999));
    }
    #[test]
    fn original_crt_prime_registrations_and_refusals() {
        let mut ps=[4294967291,4294967279,4294967231,4294967197,4294967189,4294967161,4294967143,4294967111,4294967087,4294967029,4294966997,4294966981,4294966943,4294966927,4294966909,4294966877,4294966829,4294966813,4294966769,4294966667,4294966661,4294966657,4294966651,4294966639,4294966619,4294966591,4294966583,4294966553,4294966477,4294966447,4294966441,4294966427,4294966373,4294966367,4294966337,4294966297];
        ps.sort_unstable();
        for n in [3,6,9,12,24,36] {
            for w in ps.windows(n) {
                let (g,r)=register_group(w).unwrap();
                assert_eq!(recover_group(&g,r).as_deref(),Some(w));
            }
        }
        let (g,r)=register_group(&[11,13,19]).unwrap();
        let (h,t)=register_group(&[11,17,19]).unwrap();
        assert_eq!(r,t);
        assert_ne!(g,h);
        assert_eq!(recover_group(&g,r),Some(vec![11,13,19]));
        assert_eq!(recover_group(&h,t),Some(vec![11,17,19]));
        assert!(recover_group(&[4,4],r).is_none());
        assert!(recover_group(&[u32::MAX,1],r).is_none());
        assert!(recover_group(&[0,8],r).is_none());
        let mut gaps=BTreeSet::new();
        let mut keys=BTreeSet::new();
        for w in ps.windows(2) {
            let (d,r)=register(w[0],w[1]).unwrap();
            assert_eq!(recover(d,r),Some((w[0],w[1])));
            gaps.insert(d);
            assert!(keys.insert((d,r)));
        }
        assert_eq!((gaps.len(),keys.len()),(21,35));
        assert_eq!(register(17,19),Some((2,646)));
        assert_eq!(register(41,43),Some((2,3526)));
        assert_eq!(radical(72),radical(12)); // radical alone is not injective
        assert!(register(4,7).is_none());
        assert!(register(7,7).is_none());
        assert!(recover(0,646).is_none());
        assert!(recover(2,647).is_none());
        assert!(recover(2,u128::MAX).is_none());
    }
}
