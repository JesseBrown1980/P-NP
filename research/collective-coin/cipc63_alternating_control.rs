#![forbid(unsafe_code)]
// Independent CIPC63 control, not original CIPC62 source replay.
// Source laws: Asolaria 1c03dca255cd374ff7e6db19790c2317c1eb2c85.
use std::collections::{BTreeMap,VecDeque};
type P=[u8;6];
const ID:P=[0,1,2,3,4,5];
fn compose(p:P,q:P)->P{q.map(|x|p[usize::from(x)])}
fn inverse(p:P)->P{let mut q=ID;for (i,&x) in p.iter().enumerate(){q[usize::from(x)]=i as u8;}q}
fn swap(a:usize,b:usize)->P{let mut p=ID;p.swap(a,b);p}
fn parity(p:P)->usize{let mut n=0;for i in 0..6{for j in i+1..6{n+=usize::from(p[i]>p[j]);}}n%2}
fn cycles()->Vec<P>{let mut g=Vec::new();for k in 2..6{let mut p=ID;p[0]=1;p[1]=k as u8;p[k]=0;assert_eq!(compose(compose(p,p),p),ID);g.push(p);g.push(inverse(p));}g}
fn closure(g:&[P])->BTreeMap<P,Vec<usize>>{
 let mut seen=BTreeMap::from([(ID,Vec::<usize>::new())]);let mut q=VecDeque::from([ID]);
 while let Some(p)=q.pop_front(){for (i,&v) in g.iter().enumerate(){
  let t=compose(p,v);
  if !seen.contains_key(&t){let mut path=seen[&p].clone();path.push(i);seen.insert(t,path);q.push_back(t);}
 }}
 for (&p,w) in &seen{let t=w.iter().fold(ID,|p,&i|compose(p,g[i]));assert_eq!(t,p);assert_eq!(w.iter().rev().fold(t,|p,&i|compose(p,inverse(g[i]))),ID);}
 seen
}
fn report(name:&str,g:&[P],count:usize,steps:usize,diameter:usize)->BTreeMap<P,Vec<usize>>{
 let s=closure(g);let total=s.values().map(Vec::len).sum::<usize>();let max=s.values().map(Vec::len).max().unwrap();let even=s.keys().filter(|&&p|parity(p)==0).count();
 assert_eq!((s.len(),total,max),(count,steps,diameter));
 println!("CIPC63_CLOSURE|arm={name}|count={count}|even={even}|operations={total}|diameter={max}|inverse_exact=1|json=0");s
}
fn main(){
 let tau=swap(0,1);let c=cycles();let binary=(1..6).map(|i|swap(0,i)).collect::<Vec<_>>();
 report("single_binary",&[tau],2,1,1);report("binary_star",&binary,720,3444,7);
 let a=report("trianti",&c,360,1302,6);assert!(a.keys().all(|&p|parity(p)==0));
 let mut mixed=c.clone();mixed.push(tau);let s=report("mixed",&mixed,720,2964,7);
 // Frozen parity+rank: 10 bits, same width as a direct S6 rank.
 let ranks=a.keys().copied().collect::<Vec<_>>();
 let mut wire=Vec::new();
 for &p in s.keys(){let e=parity(p);let r=ranks.binary_search(&if e==0{p}else{compose(tau,p)}).unwrap();let v=(e<<9)|r;assert!(v<1024);wire.push(v);}
 assert_eq!(wire.len(),720);
 let mut distinct=wire.clone();distinct.sort_unstable();distinct.dedup();assert_eq!(distinct.len(),720);
 for (&p,&v) in s.keys().zip(&wire){let a=ranks[v&511];assert_eq!(p,if v>>9==0{a}else{compose(tau,a)});}
 println!("CIPC63_FREEZE|rank_bits=9|parity_bits=1|direct_rank_bits=10|fixed_payload_bits=7200|rank_replay_exact=720|json=0");
 let mut ternary=vec![ID];ternary.extend(c);
 let bg=[ID,tau];let mut d=BTreeMap::from([((ID,0usize),0usize)]);let mut q=VecDeque::from([(ID,0usize)]);
 while let Some((p,phase))=q.pop_front(){let step=d[&(p,phase)]+1;let gs=if phase==0{&bg[..]}else{&ternary[..]};
  for &g in gs{let next=(compose(p,g),1-phase);if let std::collections::btree_map::Entry::Vacant(v)=d.entry(next){v.insert(step);q.push_back(next);}}
 }
 let mut shortest=BTreeMap::new();for ((p,_),n) in &d{shortest.entry(*p).and_modify(|m:&mut usize|*m=(*m).min(*n)).or_insert(*n);}
 assert_eq!((d.len(),shortest.len(),shortest.values().sum::<usize>(),shortest.values().max()),(1440,720,5209,Some(&12)));
 let selector_bits=shortest.values().map(|&n|n.div_ceil(2)+4*(n/2)).sum::<usize>();
 println!("CIPC63_ALTERNATE|count=720|phase_states=1440|slots=5209|diameter=12|selector_bits={selector_bits}|identity_paid=1|framing_excluded=1|json=0");
 // Exact scalable constructive factorization: every even product of star
 // swaps can be paired into 3-cycles (or identity), odd retains one swap.
 // Test all ordered pairs on 27,60,81 coordinates without enumeration.
 let mut checks=0;
 for n in [27,60,81]{for i in 1..n{for j in 1..n{
  let mut v=(0..n).collect::<Vec<_>>();v.swap(0,i);v.swap(0,j);
  let mut w=(0..n).collect::<Vec<_>>();if i!=j{w[0]=j;w[j]=i;w[i]=0;}
  assert_eq!(v,w);checks+=1;
 }}}
 println!("CIPC63_HIGHER|dimensions=27,60,81|pair_checks={checks}|factorial_enumeration=0|json=0");
 println!("CIPC63_ACCEPT|status=PASS|original_cipc62=0|p_np_proof=0|json=0");
}
