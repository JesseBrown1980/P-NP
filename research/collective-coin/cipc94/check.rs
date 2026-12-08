#![forbid(unsafe_code)]
// Independent explicit-fill replay. The memoized live-set key is valid
// because the fill graph on remaining vertices is independent of elimination
// order for a fixed eliminated set (paths through eliminated vertices).
use std::{collections::{BTreeSet,HashSet},fs};
type Graph=[u64;56];
fn vertices(mut x:u64)->impl Iterator<Item=usize>{
    std::iter::from_fn(move||{if x==0{return None;}let v=x.trailing_zeros() as usize;x&=x-1;Some(v)})
}
fn eliminate(a:&mut Graph,v:usize,live:u64){
    let nb=a[v]&live;
    for u in vertices(nb){a[u]=(a[u]|(nb&!(1u64<<u)))&!(1u64<<v);}
    a[v]=0;
}
fn decide(a:&Graph,live:u64,k:u32,failed:&mut HashSet<u64>,path:&mut Vec<usize>)->bool{
    if live.count_ones()<=k+1{return true;}
    if failed.contains(&live){return false;}
    let mut choices:Vec<_>=vertices(live).map(|v|((a[v]&live).count_ones(),v)).filter(|&(d,_)|d<=k).collect();
    choices.sort_unstable();
    for (_,v) in choices{
        let mut b=*a;eliminate(&mut b,v,live);path.push(v);
        if decide(&b,live&!(1u64<<v),k,failed,path){return true;}
        path.pop();
    }
    failed.insert(live);false
}
fn main(){
    let args:Vec<_>=std::env::args().collect();assert_eq!(args.len(),3);
    let s=fs::read_to_string(&args[1]).unwrap();let mut rows=s.lines();
    let h:Vec<_>=rows.next().unwrap().split_whitespace().collect();
    assert_eq!(&h[..2],&["p","tw"]);assert_eq!(h.len(),4);
    let n:usize=h[2].parse().unwrap();let m:usize=h[3].parse().unwrap();
    assert!((1..=56).contains(&n));let mut a=[0;56];let mut edges=BTreeSet::new();
    for row in rows{
        let v:Vec<usize>=row.split_whitespace().map(|x|x.parse().unwrap()).collect();
        assert_eq!(v.len(),2);assert!(v.iter().all(|x|(1..=n).contains(x)));assert_ne!(v[0],v[1]);
        let u=v[0]-1;let w=v[1]-1;assert!(edges.insert((u.min(w),u.max(w))));
        a[u]|=1u64<<w;a[w]|=1u64<<u;
    }
    assert_eq!(edges.len(),m);
    let tw:u32=args[2].parse().unwrap();assert!(tw>0&&(tw as usize)<n);
    let live=(1u64<<n)-1;
    let mut failed=HashSet::new();let mut path=Vec::new();
    assert!(!decide(&a,live,tw-1,&mut failed,&mut path));
    let lower_states=failed.len();assert!(path.is_empty());failed.clear();
    assert!(decide(&a,live,tw,&mut failed,&mut path));
    let remaining=path.iter().fold(live,|s,&v|s&!(1u64<<v));
    path.extend(vertices(remaining));assert_eq!(path.len(),n);
    let mut b=a;let mut s=live;let mut width=0;let mut work=0u64;
    for &v in &path{assert_ne!(s&(1u64<<v),0);let d=(b[v]&s).count_ones();width=width.max(d);work+=1u64<<d;eliminate(&mut b,v,s);s&=!(1u64<<v);}
    assert_eq!(s,0);assert_eq!(width,tw);
    let order:Vec<_>=path.iter().map(|v|v+1).collect();
    println!("CIPC94_EXACT|graph={}|tw={tw}|lower_failed_states={lower_states}|entry_work={work}|order={order:?}|status=PASS",args[1]);
}
