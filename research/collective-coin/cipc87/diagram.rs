// CIPC87: exact reduced algebraic decision diagram (ADD) factor adapter.
// Append to authenticated CIPC86 player.rs before fn run(). No new historical
// Omega law is claimed: this is a conventional compressed-factor control.
use std::collections::HashMap;
type Id=usize;
const NODE_CAP:usize=750_000;
const CACHE_CAP:usize=1_500_000;
#[derive(Clone,Debug)]
enum Node{Leaf(Vec<u64>),Branch{v:usize,lo:Id,hi:Id}}
struct Dag{
 nodes:Vec<Node>, leaves:HashMap<Vec<u64>,Id>, branches:HashMap<(usize,Id,Id),Id>,
 cache:HashMap<(bool,Id,Id),Id>, peak:usize, created:usize, hits:usize, gc:usize
}
impl Dag{
 fn new()->Self{
  let mut x=Self{nodes:Vec::new(),leaves:HashMap::new(),branches:HashMap::new(),cache:HashMap::new(),peak:0,created:0,hits:0,gc:0};
  assert_eq!(x.leaf(vec![0]).unwrap(),0);assert_eq!(x.leaf(vec![1]).unwrap(),1);x
 }
 fn insert(&mut self,n:Node)->Res<Id>{
  if self.nodes.len()>=NODE_CAP{return Err(refusal("diagram_node_cap"));}
  let id=self.nodes.len();self.nodes.push(n);self.peak=self.peak.max(self.nodes.len());self.created+=1;Ok(id)
 }
 fn leaf(&mut self,mut a:Vec<u64>)->Res<Id>{
  a.truncate(trimmed(&a).len().max(1));if a.is_empty(){a.push(0);}
  if let Some(&i)=self.leaves.get(&a){return Ok(i);}
  let id=self.insert(Node::Leaf(a.clone()))?;self.leaves.insert(a,id);Ok(id)
 }
 fn var(&self,id:Id)->usize{match self.nodes[id]{Node::Leaf(_)=>usize::MAX,Node::Branch{v,..}=>v}}
 fn branch(&mut self,v:usize,lo:Id,hi:Id)->Res<Id>{
  if lo==hi{return Ok(lo);}
  assert!(v<self.var(lo)&&v<self.var(hi));
  let k=(v,lo,hi);if let Some(&i)=self.branches.get(&k){return Ok(i);}
  let id=self.insert(Node::Branch{v,lo,hi})?;self.branches.insert(k,id);Ok(id)
 }
 fn halves(&self,id:Id,v:usize)->(Id,Id){
  match self.nodes[id]{Node::Branch{v:w,lo,hi} if v==w=>(lo,hi),_=>(id,id)}
 }
 fn apply(&mut self,product:bool,a:Id,b:Id)->Res<Id>{
  if product{if a==0||b==0{return Ok(0);}
   if a==1{return Ok(b);}
   if b==1{return Ok(a);}}
  else{if a==0{return Ok(b);}
   if b==0{return Ok(a);}}
  let k=(product,a.min(b),a.max(b));if let Some(&i)=self.cache.get(&k){self.hits+=1;return Ok(i);}
  let v=self.var(a).min(self.var(b));
  let result=if v==usize::MAX{
   let (Node::Leaf(x),Node::Leaf(y))=(&self.nodes[a],&self.nodes[b])else{unreachable!()};
   let z=if product{multiply(x,y)}else{let mut z=vec![0;x.len().max(y.len())+1];z[..x.len()].copy_from_slice(x);add(&mut z,y);z};
   self.leaf(z)?
  }else{
   let (al,ah)=self.halves(a,v);let (bl,bh)=self.halves(b,v);
   let lo=self.apply(product,al,bl)?;let hi=self.apply(product,ah,bh)?;self.branch(v,lo,hi)?
  };
  if self.cache.len()>=CACHE_CAP{self.cache.clear();}
  self.cache.insert(k,result);Ok(result)
 }
 fn clause(&mut self,l:&[(usize,bool)])->Res<Id>{
  let mut root=0;
  for &(v,pos)in l.iter().rev(){root=if pos{self.branch(v,root,1)?}else{self.branch(v,1,root)?};}
  Ok(root)
 }
 // Rebuild only reachable nodes. Input ordering is immutable, so root
 // semantics are preserved. Reclamation never uses a hash as an answer.
 fn collect(&mut self,buckets:&mut[Vec<Id>],global:&mut Id)->Res<()>{
  fn copy(old:&Dag,new:&mut Dag,id:Id,map:&mut HashMap<Id,Id>)->Res<Id>{
   if let Some(&q)=map.get(&id){return Ok(q);}
   let q=match &old.nodes[id]{Node::Leaf(a)=>new.leaf(a.clone())?,Node::Branch{v,lo,hi}=>{let l=copy(old,new,*lo,map)?;let h=copy(old,new,*hi,map)?;new.branch(*v,l,h)?}};
   map.insert(id,q);Ok(q)
  }
  let mut next=Dag::new();let mut map=HashMap::new();
  *global=copy(self,&mut next,*global,&mut map)?;
  for b in buckets{for id in b{*id=copy(self,&mut next,*id,&mut map)?;}}
  next.peak=next.peak.max(self.peak);next.created+=self.created;next.hits+=self.hits;next.gc=self.gc+1;
  *self=next;Ok(())
 }
 fn product(&mut self,mut fs:Vec<Id>)->Res<Id>{
  if fs.contains(&0){return Ok(0);}
  fs.retain(|&i|i!=1);if fs.is_empty(){return Ok(1);}
  // Smallest leading scope first, pairwise balanced multiplication.
  while fs.len()>1{
   fs.sort_unstable_by_key(|&i|(self.var(i),i));
   let mut next=Vec::with_capacity(fs.len().div_ceil(2));
   for pair in fs.chunks(2){next.push(if pair.len()==1{pair[0]}else{self.apply(true,pair[0],pair[1])?});}
   fs=next;
  }Ok(fs[0])
 }
 fn reachable(&self,id:Id)->usize{
  let mut seen=BTreeSet::new();let mut todo=vec![id];
  while let Some(x)=todo.pop(){if seen.insert(x){if let Node::Branch{lo,hi,..}=self.nodes[x]{todo.push(lo);todo.push(hi);}}}seen.len()
 }
}
fn plan87(n:usize,c:&[Vec<i32>])->Res<(Vec<usize>,usize)>{
 if n>20_000{return Err(refusal("planner_variable_cap"));}
 let mut adj=vec![BTreeSet::new();n];
 for cl in c{for &x in cl{for &y in cl{let a=x.unsigned_abs()as usize-1;let b=y.unsigned_abs()as usize-1;if a!=b{adj[a].insert(b);}}}}
 let mut live=vec![true;n];let mut o=Vec::with_capacity(n);let mut width=0;
 for _ in 0..n{
  let v=(0..n).filter(|&x|live[x]).min_by_key(|&x|{
   let d=adj[x].len();let f=if n<=3000&&d<=40{adj[x].iter().enumerate().map(|(i,&a)|adj[x].iter().skip(i+1).filter(|&&b|!adj[a].contains(&b)).count()).sum()}else if n<=3000{d.saturating_mul(d)}else{0};
   (f,d,x)
  }).unwrap();
  let neighbors:Vec<_>=adj[v].iter().copied().collect();width=width.max(neighbors.len());live[v]=false;o.push(v);
  for &a in &neighbors{adj[a].remove(&v);for &b in &neighbors{if a!=b{adj[a].insert(b);}}}adj[v].clear();
 }Ok((o,width))
}
#[derive(Debug)]
struct DiagramStats{width:usize,peak:usize,created:usize,hits:usize,gc:usize,max_factor_nodes:usize}
fn solve87(n:usize,c:Vec<Vec<i32>>)->Res<(Vec<u64>,DiagramStats)>{
 let (order,width)=plan87(n,&c)?;let mut pos=vec![0;n];for(i,&v)in order.iter().enumerate(){pos[v]=i;}
 let mut dag=Dag::new();let mut b:Vec<Vec<Id>>=(0..n).map(|_|Vec::new()).collect();let mut global=1;
 let mut max_factor_nodes=0;
 for cl in c{
  let mut l:Vec<_>=cl.into_iter().map(|v|(pos[v.unsigned_abs()as usize-1],v>0)).collect();l.sort_unstable();l.dedup();
  if l.windows(2).any(|x|x[0].0==x[1].0){continue;}
  let q=dag.clause(&l)?;
  if q==0{return Ok((vec![0],DiagramStats{width,peak:dag.peak,created:dag.created,hits:dag.hits,gc:dag.gc,max_factor_nodes}));}
  if q!=1{b[dag.var(q)].push(q);}
 }
 for v in 0..n{
  let fs=std::mem::take(&mut b[v]);
  let mut low=Vec::new();let mut high=Vec::new();
  for id in fs{assert_eq!(dag.var(id),v);let (l,h)=dag.halves(id,v);low.push(l);high.push(h);}
  let p=dag.product(low)?;let q=dag.product(high)?;let r=dag.apply(false,p,q)?;
  if r==0{return Ok((vec![0],DiagramStats{width,peak:dag.peak,created:dag.created,hits:dag.hits,gc:dag.gc,max_factor_nodes}));}
  if dag.var(r)==usize::MAX{global=dag.apply(true,global,r)?;}else{
   max_factor_nodes=max_factor_nodes.max(dag.reachable(r));b[dag.var(r)].push(r);
  }
  // Reclaim obsolete factors and operation memoization before memory grows.
  if dag.nodes.len()>NODE_CAP/4{dag.collect(&mut b,&mut global)?;}
 }
 let Node::Leaf(value)=&dag.nodes[global]else{unreachable!()};
 Ok((value.clone(),DiagramStats{width,peak:dag.peak,created:dag.created,hits:dag.hits,gc:dag.gc,max_factor_nodes}))
}
fn run87()->Res<()>{
 let a:Vec<_>=std::env::args().collect();if a.len()!=2{return Err(refusal("usage: diagram FILE"));}
 let start=Instant::now();let s=fs::read_to_string(&a[1]).map_err(|_|refusal("read"))?;let(n,c)=parse(&s)?;
 let(v,m)=solve87(n,c)?;
 println!("c o induced_width {} peak_nodes {} created_nodes {} memo_hits {} gc_passes {} max_factor_nodes {} elapsed_ns {}",m.width,m.peak,m.created,m.hits,m.gc,m.max_factor_nodes,start.elapsed().as_nanos());
 println!("c s exact arb int {}",decimal(&v));Ok(())
}
fn main(){if let Err(e)=run87(){println!("c s REFUSED {e}");std::process::exit(3);}}
#[cfg(test)]
mod tests87{
 use super::*;
 #[test]fn random_exact(){let mut s=870043046721u64;for n in 1..=12{for _ in 0..24{
  let mut c=Vec::new();for _ in 0..18{let mut cl=Vec::new();for _ in 0..3{s=s.wrapping_mul(6364136223846793005).wrapping_add(1);let x=((s>>32)%n as u64+1)as i32;cl.push(if s>>63==0{x}else{-x});}c.push(cl);}
  let t=(0..1u64<<n).filter(|&w|c.iter().all(|q|q.iter().any(|&x|((w>>(x.unsigned_abs()-1))&1==1)==(x>0)))).count().to_string();
  assert_eq!(decimal(&solve87(n,c).unwrap().0),t);
 }}}
 #[test]fn large_free_and_disjoint(){for n in [7,40,130,400]{assert_eq!(solve87(n,vec![]).unwrap().0,pow2(n));}
  let c=(0..130).map(|i|vec![3*i+1,3*i+2,3*i+3]).collect();
  let expected=(0..130).fold(vec![1],|v,_|multiply(&v,&[7]));assert_eq!(solve87(390,c).unwrap().0,expected);
 }
 #[test]fn compact_wide_factor(){let mut d=Dag::new();let mut r=1;let two=d.leaf(vec![2]).unwrap();
  for i in (0..40).rev(){let q=d.apply(true,r,two).unwrap();r=d.branch(i,r,q).unwrap();}
  assert!(d.reachable(r)<1000);assert_eq!(d.var(r),0);
  let mut x=r;for i in 0..40{let(a,b)=d.halves(x,i);x=d.apply(false,a,b).unwrap();}
  let Node::Leaf(a)=&d.nodes[x]else{panic!("not leaf")};
  assert_eq!(a,&(0..40).fold(vec![1],|v,_|multiply(&v,&[3])));
 }
}
