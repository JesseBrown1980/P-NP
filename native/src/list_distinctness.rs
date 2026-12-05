// Bounded source-inspired checks of the tagged-permutation reduction.
// Not an asymptotic lower-bound proof or a SAT solver equivalence.
use std::collections::BTreeSet;
fn distinct(words: &[usize]) -> bool {
    words.iter().copied().collect::<BTreeSet<_>>().len() == words.len()
}
fn direct(tags: &[usize], x: &[usize], y: &[usize]) -> bool {
    distinct(tags) && tags.iter().zip(x).all(|(&j,&v)| y[j] == v)
}
fn reduced(h: usize, tags: &[usize], x: &[usize], y: &[usize]) -> i32 {
    let n = 1 << h;
    assert_eq!(tags.len(), n);
    assert_eq!(x.len(), n);
    assert_eq!(y.len(), n);
    assert!(tags.iter().chain(x).chain(y).all(|&v| v < n));
    let first: Vec<_> = tags.iter().copied().chain(n..2*n).collect();
    if !distinct(&first) { return 0; }
    let word = |tag: usize, reserve: bool, payload: usize| {
        (tag << (h+2)) | (usize::from(reserve) << (h+1)) | (payload << 1)
    };
    let left: Vec<_> = tags.iter().zip(x).map(|(&j,&v)| word(j,false,v)).collect();
    let mut total = 0;
    for mask in 0..(1_usize << n) {
        let mut list = left.clone();
        for (j,&v) in y.iter().enumerate() {
            let compare = mask & (1 << j) != 0;
            list.push(word(j,!compare,if compare { v } else { 0 }));
        }
        if distinct(&list) {
            total += if mask.count_ones() % 2 == 0 { 1 } else { -1 };
        }
    }
    total
}
fn digits(mut v: usize, n: usize, count: usize) -> Vec<usize> {
    (0..count).map(|_| { let x=v%n; v/=n; x }).collect()
}
#[test]
fn signed_tagged_permutation_identity() {
    let mut checks = 0;
    for h in [1_usize,2] {
        let n=1_usize<<h;
        for tag_id in 0..n.pow(n as u32) {
            let tags=digits(tag_id,n,n);
            let payload_cases=if h==1 { n.pow((2*n) as u32) } else { 32 };
            for p in 0..payload_cases {
                let v=if h==1 { p } else { (p*7919+tag_id*31337)%n.pow((2*n) as u32) };
                let payload=digits(v,n,2*n);
                let (x,y)=payload.split_at(n);
                let expected=i32::from(direct(&tags,x,y));
                let actual=reduced(h,&tags,x,y);
                assert_eq!(actual,expected);
                for prime in [2_i32,3,5] { assert_eq!(actual.rem_euclid(prime),expected.rem_euclid(prime)); }
                checks+=1;
            }
            // Explicit accepted permutation and a one-payload corruption.
            if distinct(&tags) {
                let y:Vec<_>=(0..n).collect();
                let mut x=tags.clone();
                assert_eq!(reduced(h,&tags,&x,&y),1);
                x[0]=(x[0]+1)%n;
                assert_eq!(reduced(h,&tags,&x,&y),0);
            }
        }
    }
    assert_eq!(checks,8256);
}
fn gate(op: u8,a: bool,b: bool)->bool {
    op & (1 << (2*usize::from(a)+usize::from(b))) != 0
}
#[test]
fn circuit_unique_internal_assignment() {
    let mut checked=0;
    for op in 0..16 {
        for next in 0..16 {
            for bits in 0..4 {
                let a=bits&1!=0;let b=bits&2!=0;
                let expected=gate(next,gate(op,a,b),a);
                let mut count=0;
                let mut accepted=0;
                for g in 0..4 {
                    let u=g&1!=0;let v=g&2!=0;
                    if u==gate(op,a,b) && v==gate(next,u,a) {
                        count+=1;accepted+=usize::from(v);
                    }
                }
                assert_eq!(count,1);
                assert_eq!(accepted,usize::from(expected));
                checked+=1;
            }
        }
    }
    assert_eq!(checked,1024);
}
#[test]
fn separate_lists_are_not_global_distinctness() {
    assert!(distinct(&[0,1]) && distinct(&[0,1]));
    assert!(!distinct(&[0,1,0,1]));
    assert!(!distinct(&[0,0]));
}
