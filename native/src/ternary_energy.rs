//! Exact counts of synthetic, block-constant ternary energy levels.
use std::collections::BTreeMap;
use std::fmt::Write;
use crate::sha256::hash_bytes;

#[derive(Clone, Copy)]
struct Cell { q: i64, s: i64, count: u128 }

fn choose(n: usize, k: usize) -> u128 {
    let k = k.min(n-k);
    (1..=k).fold(1_u128, |a,i| a.checked_mul((n-k+i) as u128).expect("bounded binomial") / i as u128)
}

fn freeze(n: usize) -> Vec<u8> {
    assert!(n <= 81);
    let mut out = b"TRITPOP1".to_vec();
    out.push(n as u8);
    for p in 0..=n {
        for m in 0..=n-p {
            out.extend([p as u8,m as u8]);
            out.extend(choose(n,p).checked_mul(choose(n-p,m)).expect("bounded cell").to_le_bytes());
        }
    }
    out
}

fn play(body: &[u8], digest: &str) -> Result<Vec<Cell>, &'static str> {
    if body.len()<9 || &body[..8]!=b"TRITPOP1" || hash_bytes(body)!=digest {
        return Err("bank authentication");
    }
    let n=usize::from(body[8]);
    if n>81 || body!=freeze(n).as_slice() {return Err("noncanonical bank");}
    Ok(body[9..].chunks_exact(18).map(|r| {
        let (p,m)=(i64::from(r[0]),i64::from(r[1]));
        Cell{q:p+m,s:p-m,count:u128::from_le_bytes(r[2..].try_into().expect("record size"))}
    }).collect())
}

#[derive(Clone,Copy)]
struct Model { sizes:[usize;3], diagonal:[i64;3], weights:[[i64;3];3] }

impl Model {
    fn three(n:usize)->Self {
        Self{sizes:[n/3,(n+1)/3,n.div_ceil(3)],diagonal:[2,3,5],weights:[[2,4,6],[4,3,7],[6,7,5]]}
    }
    fn two(n:usize)->Self {
        Self{sizes:[n/2,n-n/2,0],diagonal:[2,3,0],weights:[[2,4,0],[4,3,0],[0,0,0]]}
    }
    fn uniform(n:usize)->Self {
        Self{sizes:[n,0,0],diagonal:[1,0,0],weights:[[1,0,0],[0,0,0],[0,0,0]]}
    }
}

fn add_wide(a:(u128,u128),b:(u128,u128))->(u128,u128) {
    let (lo,carry)=a.1.overflowing_add(b.1);
    (a.0.checked_add(b.0).and_then(|x|x.checked_add(u128::from(carry))).expect("wide count"),lo)
}
fn pow3(n:usize)->(u128,u128) {(0..n).fold((0,1),|a,_|add_wide(add_wide(a,a),a))}
fn single(m:Model,i:usize,a:Cell)->i64 {
    m.diagonal[i]*a.q+m.weights[i][i]*(m.sizes[i] as i64*a.q-a.s*a.s)
}
fn pair(m:Model,i:usize,j:usize,a:Cell,b:Cell)->i64 {
    m.weights[i][j]*(m.sizes[j] as i64*a.q+m.sizes[i] as i64*b.q-2*a.s*b.s)
}
fn histogram(m:Model,quotient:bool)->(Vec<u128>,u64,usize) {
    let n:usize=m.sizes.iter().sum();
    assert!(n<=81);
    let mut banks=BTreeMap::new();
    for size in m.sizes {
        banks.entry(size).or_insert_with(|| {
            let body=freeze(size);
            let cells=play(&body,&hash_bytes(&body)).expect("bank replay");
            (body,cells)
        });
    }
    let bytes=banks.values().map(|(b,_)|b.len()).sum();
    let t=m.sizes.map(|size|banks[&size].1.as_slice());
    let d=*m.diagonal.iter().max().expect("diagonal");
    let w=*m.weights.iter().flatten().max().expect("weights");
    let bound=usize::try_from(d*n as i64+2*w*n as i64*(n as i64-1)).expect("energy bound");
    let mut h=vec![0_u128;bound+1];
    let mut steps=0;
    for &a in t[0] {
        let ea=single(m,0,a);
        for &b in t[1] {
            let eab=ea+single(m,1,b)+pair(m,0,1,a,b);
            for &c in t[2] {
                let s=[a.s,b.s,c.s];
                let inv=s.map(|x|-x);
                if quotient && s>inv {continue;}
                let e=eab+single(m,2,c)+pair(m,0,2,a,c)+pair(m,1,2,b,c);
                let factor=if quotient && s!=inv {2} else {1};
                let count=a.count.checked_mul(b.count).and_then(|x|x.checked_mul(c.count))
                    .and_then(|x|x.checked_mul(factor)).expect("bounded occupancy count");
                let slot=&mut h[usize::try_from(e).expect("energy nonnegative")];
                *slot=slot.checked_add(count).expect("bounded bin");
                steps+=1;
            }
        }
    }
    assert_eq!(h.iter().fold((0,0),|a,&x|add_wide(a,(0,x))),pow3(n));
    assert_eq!(h[0],1);
    (h,steps,bytes)
}

fn digest(h:&[u128])->String {
    let mut s=String::new();
    for (e,&c) in h.iter().enumerate().filter(|(_,c)|**c!=0) {
        writeln!(&mut s,"{e}|{c}").expect("format");
    }
    hash_bytes(s.as_bytes())
}

fn direct(m:Model,bins:usize)->Vec<u128> {
    let groups:Vec<usize>=m.sizes.iter().enumerate().flat_map(|(i,&n)|std::iter::repeat(i).take(n)).collect();
    assert!(groups.len()<=10);
    let mut h=vec![0_u128;bins];
    let mut z=vec![0_i64;groups.len()];
    for mut code in 0..3_usize.pow(groups.len() as u32) {
        for x in &mut z {*x=(code%3) as i64-1;code/=3;}
        let mut e=0;
        for (i,&a) in z.iter().enumerate() {
            e+=m.diagonal[groups[i]]*a*a;
            for (j,&b) in z.iter().enumerate().skip(i+1) {
                e+=m.weights[groups[i]][groups[j]]*(a-b)*(a-b);
            }
        }
        h[usize::try_from(e).expect("nonnegative")]+=1;
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direct_reference_and_inversion() {
        for n in 3..=10 {
            for m in [Model::three(n),Model::two(n),Model::uniform(n)] {
                let (h,full,_)=histogram(m,false);
                let (q,steps,_)=histogram(m,true);
                let fixed:usize=m.sizes.iter().map(|s|s/2+1).product();
                assert_eq!(h,q);
                assert_eq!(h,direct(m,h.len()));
                assert_eq!(2*steps,full+fixed as u64);
            }
        }
    }
    #[test]
    fn frozen_bank_negative_controls() {
        let original=freeze(27);
        let pin=hash_bytes(&original);
        assert!(play(&original,&pin).is_ok());
        for offset in [0,8,9,original.len()-1] {
            let mut altered=original.clone();
            altered[offset]^=1;
            assert!(play(&altered,&pin).is_err());
            assert!(play(&altered,&hash_bytes(&altered)).is_err());
        }
        assert!(play(&original[..original.len()-1],&pin).is_err());
    }
    #[test]
    fn independent_three_group_histograms() {
        // Pinned outputs of independent unquotiented local reference.
        for (n,full,quot,bins,pin) in [
            (27,166375,83250,1807,"e7fbdd9905a0e3b734d63858cc385540052c40cf706b3fbdca0894bc637ec282"),
            (60,12326391,6163861,9566,"3089c0da85faf4e389b9d8759bf08b3381dd9ddeb9046ebbb014976cea1cf6e1"),
            (81,66923416,33463080,17679,"bd803488b142e48515358ee8c123a6610a881aa2fb9ccb747926e278f48a806b"),
        ] {
            let (h,steps,bytes)=histogram(Model::three(n),true);
            assert_eq!(steps,quot);
            assert_eq!(h.iter().filter(|&&v|v!=0).count(),bins);
            assert_eq!(digest(&h),pin);
            let (hi,lo)=pow3(n);
            println!("TRIT_ENERGY|n={n}|groups=3|full_cells={full}|quotient_cells={steps}|bins={bins}|count_hi={hi}|count_lo={lo}|frozen_bytes={bytes}|hist_sha256={pin}|reference=EXACT|json=0");
        }
    }
    #[test]
    fn prior_dense_models() {
        for (n,steps,bins) in [(27,12600,1106),(60,246016,5988),(81,777483,11141)] {
            let (h,actual,_)=histogram(Model::two(n),false);
            assert_eq!(actual,steps);
            assert_eq!(h.iter().filter(|&&v|v!=0).count(),bins);
        }
        for n in [27,60,81] {
            let (_,steps,_)=histogram(Model::uniform(n),false);
            assert_eq!(steps,((n+1)*(n+2)/2) as u64);
        }
    }
}
