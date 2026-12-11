//! CIPC150: exact recovered CRT and extended cyclic Rime subgroup tests.
fn gcd(mut a:u64,mut b:u64)->u64 {
    while b!=0 { (a,b)=(b,a%b); } a
}
fn prime(n:u64)->bool {
    if n<2 {return false;}
    let mut d=2;
    while d<=n/d {if n%d==0 {return false;} d+=1;} true
}
fn factors(mut n:u64)->Vec<u64> {
    let mut f=Vec::new(); let mut d=2;
    while d<=n/d {
        if n%d==0 {f.push(d);while n%d==0 {n/=d;}}
        d+=1;
    }
    if n>1 {f.push(n);} f
}
fn pow(mut a:u64,mut k:u64,p:u64)->u64 {
    let mut v=1;
    while k!=0 {
        if k&1!=0 {v=v*a%p;}
        a=a*a%p;k>>=1;
    } v
}
fn has_order(g:u64,o:u64,p:u64)->bool {
    pow(g,o,p)==1 && factors(o).iter().all(|q|pow(g,o/q,p)!=1)
}
#[test]
fn recovered_crt() {
    let m=27*25*23;
    for x in 0..m {
        let v=(x%27*9775+x%25*3726+x%23*2025)%m;
        assert_eq!(v,x);
        assert_ne!((x+27)%m,x);
        assert_eq!((x+27)%m%27,x%27);
        assert_ne!((x+675)%m,x);
        assert_eq!((x+675)%m%27,x%27);
        assert_eq!((x+675)%m%25,x%25);
    }
    println!("CIPC150_CRT|addresses={m}|PASS");
}
#[test]
fn extended_rime_orders() {
    let mut checks=0;
    for (p,g,k) in [(1_000_003,2,1),(1_000_081,7,3),(1_000_999,6,4),
                    (1_002_619,2,5),(1_006_021,2,7),(1_102_249,17,9)] {
        assert!(prime(p));
        assert!(has_order(g,p-1,p));
        assert_eq!((p-1)%3u64.pow(k),0);
        assert_ne!((p-1)%3u64.pow(k+1),0);
        for j in 0..=k+1 {
            let e=3u64.pow(j);
            let o=(p-1)/gcd(p-1,e);
            assert!(has_order(pow(g,e,p),o,p));
            checks+=1;
        }
    }
    assert_eq!(checks,41);
    assert!(!has_order(1,1_002_618,1_002_619));
    println!("CIPC150_RIME|primes=6|orders={checks}|PASS");
}
