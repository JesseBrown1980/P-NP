//! Exact finite group audit: CIPC169/170 six-variable local views versus CIPC145 B3.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct View6 { p: [u8; 6], mask: u8 }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct View3 { p: [u8; 3], mask: u8 }

fn local_views() -> Vec<View6> {
    let mut out=Vec::with_capacity(48);
    for shift in 0..6 {
        let p=std::array::from_fn(|j|((shift+j)%6) as u8);
        let reverse=std::array::from_fn(|j|p[5-j]);
        for mask in [0,21,42,63] {
            out.push(View6{p,mask});
            out.push(View6{p:reverse,mask});
        }
    }
    out
}
fn b3_views() -> Vec<View3> {
    let mut out=Vec::with_capacity(48);
    for a in 0..3 { for b in 0..3 { for c in 0..3 {
        if a!=b && a!=c && b!=c {
            let p=[a as u8,b as u8,c as u8];
            for mask in 0..8 {out.push(View3{p,mask});}
        }
    }}}
    out
}
fn compose6(a:View6,b:View6)->View6 {
    let p=std::array::from_fn(|j|b.p[a.p[j] as usize]);
    let mut mask=0u8;
    for j in 0..6 {
        let bit=((b.mask>>(a.p[j] as usize))&1)^((a.mask>>j)&1);
        mask|=bit<<j;
    }
    View6{p,mask}
}
fn compose3(a:View3,b:View3)->View3 {
    let p=std::array::from_fn(|j|b.p[a.p[j] as usize]);
    let mut mask=0u8;
    for j in 0..3 {
        let bit=((b.mask>>(a.p[j] as usize))&1)^((a.mask>>j)&1);
        mask|=bit<<j;
    }
    View3{p,mask}
}
fn identity6()->View6 {View6{p:[0,1,2,3,4,5],mask:0}}
fn identity3()->View3 {View3{p:[0,1,2],mask:0}}
fn order6(g:View6)->usize {
    let id=identity6();let mut x=id;
    for n in 1..=48 {x=compose6(g,x);if x==id{return n;}}
    panic!("local view order exceeds group bound");
}
fn order3(g:View3)->usize {
    let id=identity3();let mut x=id;
    for n in 1..=48 {x=compose3(g,x);if x==id{return n;}}
    panic!("B3 view order exceeds group bound");
}
#[test]
fn local_six_variable_views_are_not_the_geometric_b3_action() {
    let local=local_views();let b3=b3_views();
    assert_eq!(local.len(),48);assert_eq!(b3.len(),48);
    for a in &local {for b in &local {assert!(local.contains(&compose6(*a,*b)));}}
    for a in &b3 {for b in &b3 {assert!(b3.contains(&compose3(*a,*b)));}}
    let mut h6=[0usize;13];
    for &g in &local {h6[order6(g)]+=1;}
    let mut h3=[0usize;13];
    for &g in &b3 {h3[order3(g)]+=1;}
    assert_eq!(h6,[0,1,23,2,8,0,10,0,0,0,0,0,4]);
    assert_eq!(h3,[0,1,19,8,12,0,8,0,0,0,0,0,0]);
    assert_ne!(h6,h3);
    println!("CIPC204_VIEW_GROUP|local=48|B3=48|local_order12=4|B3_order12=0|NONISOMORPHIC");
}
