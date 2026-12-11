//! CIPC188–189: bounded nonnegative CRT reconstruction.
//! The caller supplies a proved source bound and independently computed
//! witness residue. No claim of source authentication from residues alone.
use std::cmp::Ordering;
const MAX_WORDS:usize=64;
#[derive(Clone,Debug,Eq,PartialEq)]
struct Nat(Vec<u32>);
impl Nat {
    fn words(x:&[u32])->Option<Self> {
        if x.len()>MAX_WORDS {return None;}
        let mut n=Self(x.to_vec());n.trim();Some(n)
    }
    fn trim(&mut self) {while self.0.last()==Some(&0) {self.0.pop();}}
    fn cmp(&self,b:&Self)->Ordering {
        self.0.len().cmp(&b.0.len()).then_with(||self.0.iter().rev().cmp(b.0.iter().rev()))
    }
    fn rem(&self,p:u32)->u32 {
        self.0.iter().rev().fold(0u64,|a,&b|((a<<32)|u64::from(b))%u64::from(p)) as u32
    }
    fn add_product(&mut self,b:&Self,d:u32)->Option<()> {
        self.0.resize(self.0.len().max(b.0.len()),0);
        let mut carry=0u64;
        for (i,&v) in b.0.iter().enumerate() {
            let x=u64::from(v)*u64::from(d)+u64::from(self.0[i])+carry;
            self.0[i]=x as u32;carry=x>>32;
        }
        let mut i=b.0.len();
        while carry!=0 {
            if i>=MAX_WORDS {return None;}
            if i==self.0.len() {self.0.push(0);}
            let x=u64::from(self.0[i])+carry;
            self.0[i]=x as u32;carry=x>>32;i+=1;
        }
        self.trim();Some(())
    }
    fn times(&self,d:u32)->Option<Self> {
        let mut n=Self(Vec::new());n.add_product(self,d)?;Some(n)
    }
}
fn inverse(a:u32,p:u32)->Option<u32> {
    let (mut r,mut s)=(i128::from(p),i128::from(a));
    let (mut x,mut y)=(0i128,1i128);
    while s!=0 {let q=r/s;(r,s)=(s,r-q*s);(x,y)=(y,x-q*y);}
    (r==1).then(||x.rem_euclid(i128::from(p)) as u32)
}
/// Inputs are (modulus,residue) pairs, a nonnegative inclusive bound in
/// little-endian base-2^32 words, and a separate coprime witness pair.
/// Return the unique nonnegative representative only if product > bound.
/// The 2048-bit cap includes the product. Refuse noncoprime or invalid lanes.
pub fn reconstruct(lanes:&[(u32,u32)],bound:&[u32],witness:(u32,u32))->Option<Vec<u32>> {
    if lanes.is_empty() || lanes.len()>MAX_WORDS {return None;}
    let b=Nat::words(bound)?;
    let (wp,wr)=witness;
    if wp<2 || wr>=wp {return None;}
    let mut x=Nat(Vec::new());
    let mut product=Nat(vec![1]);
    for &(p,r) in lanes {
        if p<2 || r>=p {return None;}
        let inv=inverse(product.rem(p),p)?;
        let delta=(u64::from(r)+u64::from(p)-u64::from(x.rem(p)))%u64::from(p);
        let digit=(delta*u64::from(inv)%u64::from(p)) as u32;
        x.add_product(&product,digit)?;
        product=product.times(p)?;
    }
    inverse(product.rem(wp),wp)?;
    if product.cmp(&b)!=Ordering::Greater || x.cmp(&b)==Ordering::Greater || x.rem(wp)!=wr {
        return None;
    }
    Some(x.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hex(s:&str)->Vec<u32> {
        s.as_bytes().rchunks(8).map(|b|u32::from_str_radix(std::str::from_utf8(b).unwrap(),16).unwrap()).collect()
    }
    const P:[u32;36]=[4294967291,4294967279,4294967231,4294967197,4294967189,4294967161,4294967143,4294967111,4294967087,4294967029,4294966997,4294966981,4294966943,4294966927,4294966909,4294966877,4294966829,4294966813,4294966769,4294966667,4294966661,4294966657,4294966651,4294966639,4294966619,4294966591,4294966583,4294966553,4294966477,4294966447,4294966441,4294966427,4294966373,4294966367,4294966337,4294966297];
    #[test]
    fn original_w48_reduced_residue_fixtures() {
        // Independently computed CIPC188 diagnostic residues, normalized source
        // bounds and witness values. This test reconstructs, not contracts.
        type Fixture<'a>=(&'a [u32],&'a str,&'a str,(u32,u32));
        let fixtures:[Fixture<'_>;3]=[
            (&[3336778989,832340999,1070500896,973549683,1633861188,3262816853,1297566780,2519126560,4010585881,1383052741,1510028268,3928815529,42373258,2692417784,443054508,831945987,1969901024,3277428977,4209911135,1569505997,3017392865,1198484989,2881571370,1025653133,3411701648,1616871973,2099948362,2631224119,2959672651,2663386856,2379388244,832205579,929051042],
            "11e5ec98a414daef4a20e9c87d983b82ec70640793f1494321b1f44219f75543f68e8eec2a0abab53017fa7513193533246fda6773e40e9062e2159a57cca842ce7a356b2cec21bd05c3d565f2f9af3380000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
            "22cd18b9683426f87f4dfa763a0f98a49e59cd4e41010a037f31743347d72347b00d7cd1dd2390f7512b9661dc439fb44bc6c009eb5a408b9c9251e7eda32d86f7147ebe0f9e02551000000000000000000000000000000000000000000000",(4294966367,4188101799)),
            (&[4107926411,21790127,3899620943,619216509,1819209706,3035856324,3348497388,51930524,1602422592,368119689,44235164,1214870387,199732100,1736024723,1121616802,173925840,1038502767,2370044294,3108502982,1310807501,1671024859,2844407877,1168808816,3990746943,4044214652,2640635276,4081976746,2556389361,1683868478,441028321,3089206288,744285293,2385183628,1679061295],
            "5462f3485a2416987b661af73476357f2a3a34e2ba5518d3e6e662df674a90819f3f3c3993c44454f2ae6131817ab945465a0ecd949bd9d7460f4567b81798bd19808cb56086c238f0d93ade37689bdcec6f24c000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
            "70e97eb2d3e9d1b79d8bd7305a6e020fe63636187f242c1f5ace8b7e100c17c35c5cfb8036d291ab57659c3370674bb61f0b6481e44ce66c644d26e16fff396d66fa0ae336a155663b911c40000000000000000000000000000000000000000000000000",(4294966337,3890117224)),
            (&[1536756302,2571115358,1136562440,1256723626,1898991301,4143334551,2297616245,868509319,2329072538,18203010,4269184474,4242981012,1268037003,3756587973,2969634497,3796509047,3628002221,1271359596,1666199519,3886586064,1478690444,1362513299,3959187622,3290820827,906247708,2365824927,758768914,4266009651,760302327,2984367406,1045839270,163458846,3239565220,3185947836,3905922535,107875626],
            "7d540548a30d7e6fd4e8dd5b8f3b2dc576ad022b358e14a685bd894afde6338920b14e8b8ee4a417ae48f39ebaf2b138bd82b5415b3c4d8fa8f1be7d31316ef63cb0a26e983a05ae1257ca2ef81d9245fb723a8ccbd6e40000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
            "94aacd52ddf355df717e590b2d43d62a0501d7b61d0cc172e1335d452f1f05dd3f963a8dadf075bf9c715163d40f60121f5f6350aa19703ace526f957daebad9a84770a472f7d49e6093895432078000000000000000000000000000000000000000000000000000000",(4294966243,1874144838)),
        ];
        let mut rejected=0;
        for (rs,b,x,w) in fixtures {
            let mut lanes:Vec<_>=P.iter().copied().zip(rs.iter().copied()).collect();
            let bound=hex(b);
            assert_eq!(reconstruct(&lanes,&bound,w),Some(hex(x)));
            for i in 0..lanes.len() {
                let old=lanes[i].1;lanes[i].1=(old+1)%lanes[i].0;
                assert!(reconstruct(&lanes,&bound,w).is_none());rejected+=1;lanes[i].1=old;
            }
            assert!(reconstruct(&lanes,&bound,(w.0,(w.1+1)%w.0)).is_none());
            assert!(reconstruct(&lanes[..lanes.len()-1],&bound,w).is_none());rejected+=2;
        }
        assert_eq!(rejected,109);
    }
    #[test]
    fn malformed_and_bound_controls() {
        assert_eq!(reconstruct(&[(5,3),(7,3)],&[34],(11,3)),Some(vec![3]));
        assert!(reconstruct(&[(5,3),(7,3)],&[35],(11,3)).is_none());
        assert!(reconstruct(&[(5,3),(5,3)],&[20],(11,3)).is_none());
        assert!(reconstruct(&[(5,5)],&[4],(11,3)).is_none());
        assert!(reconstruct(&[(5,3)],&[4],(5,3)).is_none());
        assert!(reconstruct(&[(0,0)],&[4],(11,3)).is_none());
        assert!(reconstruct(&[(5,3)],&[2],(11,3)).is_none());
        assert!(reconstruct(&[(5,3)],&[0;65],(11,3)).is_none());
    }
}
