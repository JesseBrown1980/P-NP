//! CIPC147: source-law Pascal path counts and 48 inward cube chambers.
//! Test-only finite integer diagnostic, not historical Pi recovery or gauge symmetry.
use std::collections::BTreeSet;

type V = [i32; 3];
const PERMS: [[usize; 3]; 6] = [[0,1,2],[0,2,1],[1,0,2],[1,2,0],[2,0,1],[2,1,0]];
const AXES: [V;3] = [[1,0,0],[0,1,0],[0,0,1]];
fn transform(v: V, p: [usize;3], m: usize) -> V {
    std::array::from_fn(|i| if m & (1<<i)==0 {v[p[i]]} else {-v[p[i]]})
}
fn index(v: V) -> usize {
    v.into_iter().fold(0, |s,x| 3*s+x.rem_euclid(3) as usize)
}
fn vector(i: usize) -> V {
    [(i/9) as i32, ((i/3)%3) as i32,(i%3) as i32]
}
fn binomial(n: usize,k: usize) -> i128 {
    let mut x=1i128;
    for i in 1..=k { x=x*(n-i+1) as i128/i as i128; }
    x
}
fn folded(n: usize, w: [i128;3]) -> [i128;27] {
    let mut out=[0;27];
    for a in 0..=n {
        for b in 0..=n-a {
            let c=n-a-b;
            let v=binomial(n,a)*binomial(n-a,b)
                *w[0].pow(a as u32)*w[1].pow(b as u32)*w[2].pow(c as u32);
            out[index([a as i32,b as i32,c as i32])]+=v;
        }
    }
    out
}
fn evolve(n: usize, w: [i128;3], steps: [V;3]) -> [i128;27] {
    let mut a=[0;27];a[0]=1;
    for _ in 0..n {
        let mut b=[0;27];
        for (i,&v) in a.iter().enumerate() {
            let x=vector(i);
            for (step,weight) in steps.iter().zip(w) {
                b[index(std::array::from_fn(|k|x[k]+step[k]))]+=v*weight;
            }
        }
        a=b;
    }
    a
}
fn det([a,b,c]: [V;3]) -> i32 {
    a[0]*(b[1]*c[2]-b[2]*c[1])-a[1]*(b[0]*c[2]-b[2]*c[0])+a[2]*(b[0]*c[1]-b[1]*c[0])
}
#[test]
fn signed_pascal_source_law() {
    let (mut count,mut bad)=(0,0);
    for n in [3,6,9,12,24,48] {
        for w in [[1,1,1],[1,1,-1],[1,-1,-1]] {
            let a=folded(n,w);
            assert_eq!(a.iter().sum::<i128>(),w.iter().sum::<i128>().pow(n as u32));
            for p in PERMS {
                for m in 0..8 {
                    let b=evolve(n,w,AXES.map(|v| transform(v,p,m)));
                    for (i,&v) in a.iter().enumerate() {
                        assert_eq!(v,b[index(transform(vector(i),p,m))]);
                        count+=1;
                        if v!=b[i] {bad+=1;}
                    }
                }
            }
        }
    }
    assert_eq!((count,bad),(23328,8816));
    assert_eq!(folded(48,[1,1,1]).iter().filter(|&&v|v!=0).count(),9);
    println!("CIPC147_PASCAL|checks={count}|unregistered_mismatches={bad}|PASS");
}
#[test]
fn inward_chamber_orbit() {
    let seed=[[1,0,0],[1,1,0],[1,1,1]];
    let mut chambers=BTreeSet::new();
    for p in PERMS {
        for m in 0..8 {
            let mut t=seed.map(|v|transform(v,p,m));
            assert_eq!(det(t).abs(),1);
            t.sort_unstable();
            assert!(chambers.insert(t));
        }
    }
    assert_eq!(chambers.len(),48);
    let mut count=0;
    for p in PERMS {
        for m in 0..8 {
            for &t in &chambers {
                let mut u=t.map(|v|transform(v,p,m));
                u.sort_unstable();
                assert!(chambers.contains(&u));
                count+=1;
            }
        }
    }
    assert_eq!(count,2304);
    // Six times cube volume = sum of the absolute tetrahedral determinants.
    assert_eq!(chambers.iter().map(|&t|det(t).abs()).sum::<i32>(),48);
    println!("CIPC147_CHAMBERS|count=48|action_checks={count}|PASS");
}
