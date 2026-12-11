// CIPC88 exact proportional-factor diagram. Conventional weighted ADD
// control inspired by common-share extraction, not the historical Brown operator.
// Append to pinned native arithmetic and CIPC87 planner, before run87.
type Big88=Vec<u64>;
fn canon88(mut a:Big88)->Big88{
    a.truncate(trimmed(&a).len().max(1));
    if a.is_empty(){a.push(0);}
    a
}
fn cmp88(a:&[u64],b:&[u64])->std::cmp::Ordering{
    let (a,b)=(trimmed(a),trimmed(b));
    a.len().cmp(&b.len()).then_with(||a.iter().rev().cmp(b.iter().rev()))
}
fn sum88(a:&[u64],b:&[u64])->Big88{
    let mut x=vec![0;a.len().max(b.len())+1];x[..a.len()].copy_from_slice(a);add(&mut x,b);canon88(x)
}
fn sub88(a:&[u64],b:&[u64])->Big88{
    assert!(!cmp88(a,b).is_lt());let mut x=a.to_vec();let mut borrow=false;
    for(i,v)in x.iter_mut().enumerate(){
        let(t,p)=v.overflowing_sub(*b.get(i).unwrap_or(&0));let(t,q)=t.overflowing_sub(u64::from(borrow));*v=t;borrow=p||q;
    }
    assert!(!borrow);canon88(x)
}
fn bitlen88(a:&[u64])->usize{
    let a=trimmed(a);a.last().map_or(0,|x|64*(a.len()-1)+64-x.leading_zeros()as usize)
}
fn shl88(a:&[u64],n:usize)->Big88{
    if trimmed(a).is_empty(){return vec![0];}
    let w=n/64;let r=n%64;let mut x=vec![0;a.len()+w+1];
    for(i,&v)in a.iter().enumerate(){x[i+w]|=v<<r;if r!=0{x[i+w+1]|=v>>(64-r);}}
    canon88(x)
}
fn shr88(a:&[u64],n:usize)->Big88{
    let w=n/64;let r=n%64;if w>=a.len(){return vec![0];}
    let mut x=vec![0;a.len()-w];
    for(i,v)in x.iter_mut().enumerate(){*v=a[i+w]>>r;if r!=0{*v|=a.get(i+w+1).copied().unwrap_or(0)<<(64-r);}}
    canon88(x)
}
fn tz88(a:&[u64])->usize{
    let i=a.iter().position(|&x|x!=0).expect("positive integer");64*i+a[i].trailing_zeros()as usize
}
fn rem_word88(a:&[u64],d:u64)->u64{
    let mut r=0u128;for &x in a.iter().rev(){r=((r<<64)|u128::from(x))%u128::from(d);}r as u64
}
fn gcd88(a:&[u64],b:&[u64])->Big88{
    if trimmed(a).is_empty(){return canon88(b.to_vec());}
    if trimmed(b).is_empty(){return canon88(a.to_vec());}
    if a==b{return a.to_vec();}
    if a.len()==1{return vec![gcd(a[0],rem_word88(b,a[0]))];}
    if b.len()==1{return vec![gcd(b[0],rem_word88(a,b[0]))];}
    let x=tz88(a);let y=tz88(b);let common=x.min(y);
    let mut a=shr88(a,x);let mut b=shr88(b,y);
    loop{
        match cmp88(&a,&b){
            std::cmp::Ordering::Equal=>return shl88(&a,common),
            std::cmp::Ordering::Greater=>std::mem::swap(&mut a,&mut b),
            std::cmp::Ordering::Less=>{}
        }
        b=sub88(&b,&a);b=shr88(&b,tz88(&b));
        if a.len()==1{return shl88(&[gcd(a[0],rem_word88(&b,a[0]))],common);}
    }
}
fn div88(a:&[u64],d:&[u64])->Big88{
    assert!(!trimmed(d).is_empty());
    if trimmed(a).is_empty(){return vec![0];}
    if a==d{return vec![1];}
    if d==[1]{return a.to_vec();}
    if d.len()==1{
        let mut r=0u128;let mut q=a.to_vec();let d=u128::from(d[0]);
        for v in q.iter_mut().rev(){let x=(r<<64)|u128::from(*v);*v=(x/d)as u64;r=x%d;}
        assert_eq!(r,0);return canon88(q);
    }
    assert!(!cmp88(a,d).is_lt());let n=bitlen88(a)-bitlen88(d);
    let mut q=vec![0;n/64+1];let mut r=a.to_vec();let mut p=shl88(d,n);
    for i in (0..=n).rev(){if !cmp88(&r,&p).is_lt(){r=sub88(&r,&p);q[i/64]|=1u64<<(i%64);}p=shr88(&p,1);}
    assert!(trimmed(&r).is_empty());canon88(q)
}
#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd,Hash)]
struct Edge88{node:usize,weight:usize}
const ZERO88:Edge88=Edge88{node:0,weight:0};
const ONE88:Edge88=Edge88{node:0,weight:1};
#[derive(Clone,Copy)]
struct Branch88{v:usize,lo:Edge88,hi:Edge88}
const CAP88:usize=750_000;
const MEMO88:usize=1_500_000;
struct Arena88{
    nodes:Vec<Branch88>,weights:Vec<Big88>,unique:HashMap<(usize,Edge88,Edge88),usize>,
    scalars:HashMap<Big88,usize>,products:HashMap<(usize,usize),Edge88>,
    sums:HashMap<(Edge88,Edge88),Edge88>,peak_nodes:usize,peak_weights:usize,
    created:usize,gcd_factors:usize,equal_branches:usize,hits:usize,gcs:usize,
    max_factor_nodes:usize,width:usize
}
impl Arena88{
    fn new()->Self{
        let mut x=Self{nodes:vec![Branch88{v:usize::MAX,lo:ZERO88,hi:ZERO88}],weights:Vec::new(),
            unique:HashMap::new(),scalars:HashMap::new(),products:HashMap::new(),sums:HashMap::new(),
            peak_nodes:1,peak_weights:0,created:1,gcd_factors:0,equal_branches:0,hits:0,gcs:0,max_factor_nodes:0,width:0};
        assert_eq!(x.scalar(vec![0]).unwrap(),0);assert_eq!(x.scalar(vec![1]).unwrap(),1);x
    }
    fn scalar(&mut self,a:Big88)->Res<usize>{
        let a=canon88(a);if let Some(&i)=self.scalars.get(&a){return Ok(i);}
        if self.weights.len()>=CAP88{return Err(refusal("weighted_scalar_cap"));}
        let i=self.weights.len();self.weights.push(a.clone());self.scalars.insert(a,i);
        self.peak_weights=self.peak_weights.max(self.weights.len());Ok(i)
    }
    fn times(&mut self,a:usize,b:usize)->Res<usize>{
        if a==0||b==0{return Ok(0);}
        if a==1{return Ok(b);}
        if b==1{return Ok(a);}
        self.scalar(multiply(&self.weights[a],&self.weights[b]))
    }
    fn plus(&mut self,a:usize,b:usize)->Res<usize>{
        if a==0{return Ok(b);}
        if b==0{return Ok(a);}
        self.scalar(sum88(&self.weights[a],&self.weights[b]))
    }
    fn common(&mut self,a:usize,b:usize)->Res<(usize,usize,usize)>{
        if a==0{return Ok((b,0,1));}
        if b==0{return Ok((a,1,0));}
        if a==b{return Ok((a,1,1));}
        if a==1||b==1{return Ok((1,a,b));}
        let g=gcd88(&self.weights[a],&self.weights[b]);
        if g==[1]{return Ok((1,a,b));}
        let (x,y)=(div88(&self.weights[a],&g),div88(&self.weights[b],&g));
        let h=self.scalar(g)?;let x=self.scalar(x)?;let y=self.scalar(y)?;Ok((h,x,y))
    }
    fn scale(&mut self,e:Edge88,w:usize)->Res<Edge88>{
        if e.weight==0||w==0{return Ok(ZERO88);}
        Ok(Edge88{node:e.node,weight:self.times(e.weight,w)?})
    }
    fn var(&self,e:Edge88)->usize{self.nodes[e.node].v}
    fn intern(&mut self,v:usize,lo:Edge88,hi:Edge88)->Res<usize>{
        assert!(v<self.var(lo)&&v<self.var(hi)&&lo!=hi);
        let key=(v,lo,hi);if let Some(&i)=self.unique.get(&key){return Ok(i);}
        if self.nodes.len()>=CAP88{return Err(refusal("weighted_node_cap"));}
        let i=self.nodes.len();self.nodes.push(Branch88{v,lo,hi});self.unique.insert(key,i);
        self.created+=1;self.peak_nodes=self.peak_nodes.max(self.nodes.len());Ok(i)
    }
    fn branch(&mut self,v:usize,lo:Edge88,hi:Edge88)->Res<Edge88>{
        if lo==hi{self.equal_branches+=1;return Ok(lo);}
        let (g,l,h)=self.common(lo.weight,hi.weight)?;
        assert_ne!(g,0);if g!=1{self.gcd_factors+=1;}
        let lo=Edge88{node:if l==0{0}else{lo.node},weight:l};
        let hi=Edge88{node:if h==0{0}else{hi.node},weight:h};
        Ok(Edge88{node:self.intern(v,lo,hi)?,weight:g})
    }
    fn split(&mut self,e:Edge88,v:usize)->Res<(Edge88,Edge88)>{
        let n=self.nodes[e.node];if n.v!=v{return Ok((e,e));}
        Ok((self.scale(n.lo,e.weight)?,self.scale(n.hi,e.weight)?))
    }
    fn mult(&mut self,a:Edge88,b:Edge88)->Res<Edge88>{
        if a==ZERO88||b==ZERO88{return Ok(ZERO88);}
        let w=self.times(a.weight,b.weight)?;
        if a.node==0{return Ok(Edge88{node:b.node,weight:w});}
        if b.node==0{return Ok(Edge88{node:a.node,weight:w});}
        let key=(a.node.min(b.node),a.node.max(b.node));
        let r=if let Some(&r)=self.products.get(&key){self.hits+=1;r}else{
            let a=Edge88{node:a.node,weight:1};let b=Edge88{node:b.node,weight:1};
            let v=self.var(a).min(self.var(b));
            let (al,ah)=self.split(a,v)?;let (bl,bh)=self.split(b,v)?;
            let lo=self.mult(al,bl)?;let hi=self.mult(ah,bh)?;
            let r=self.branch(v,lo,hi)?;
            if self.products.len()>=MEMO88{self.products.clear();}
            self.products.insert(key,r);r
        };
        self.scale(r,w)
    }
    fn sum(&mut self,a:Edge88,b:Edge88)->Res<Edge88>{
        if a==ZERO88{return Ok(b);}
        if b==ZERO88{return Ok(a);}
        if a.node==b.node{return Ok(Edge88{node:a.node,weight:self.plus(a.weight,b.weight)?});}
        let (g,x,y)=self.common(a.weight,b.weight)?;
        let a=Edge88{node:a.node,weight:x};let b=Edge88{node:b.node,weight:y};
        let key=(a.min(b),a.max(b));
        let r=if let Some(&r)=self.sums.get(&key){self.hits+=1;r}else{
            let v=self.var(a).min(self.var(b));let(al,ah)=self.split(a,v)?;let(bl,bh)=self.split(b,v)?;
            let lo=self.sum(al,bl)?;let hi=self.sum(ah,bh)?;let r=self.branch(v,lo,hi)?;
            if self.sums.len()>=MEMO88{self.sums.clear();}
            self.sums.insert(key,r);r
        };
        self.scale(r,g)
    }
    fn clause(&mut self,l:&[(usize,bool)])->Res<Edge88>{
        let mut r=ZERO88;
        for &(v,p)in l.iter().rev(){r=if p{self.branch(v,r,ONE88)?}else{self.branch(v,ONE88,r)?};}Ok(r)
    }
    fn product(&mut self,mut f:Vec<Edge88>)->Res<Edge88>{
        if f.contains(&ZERO88){return Ok(ZERO88);}
        f.retain(|&x|x!=ONE88);if f.is_empty(){return Ok(ONE88);}
        while f.len()>1{
            f.sort_unstable_by_key(|&x|(self.var(x),x));let mut q=Vec::with_capacity(f.len().div_ceil(2));
            for p in f.chunks(2){q.push(if p.len()==1{p[0]}else{self.mult(p[0],p[1])?});}f=q;
        }Ok(f[0])
    }
    fn reachable(&self,r:Edge88)->usize{
        let mut seen=BTreeSet::new();let mut todo=vec![r.node];
        while let Some(i)=todo.pop(){if seen.insert(i)&&i!=0{let b=self.nodes[i];todo.push(b.lo.node);todo.push(b.hi.node);}}seen.len()
    }
    fn collect(&mut self,buckets:&mut[Vec<Edge88>],global:&mut Edge88)->Res<()>{
        fn copy(old:&Arena88,new:&mut Arena88,e:Edge88,nodes:&mut HashMap<usize,usize>,weights:&mut HashMap<usize,usize>)->Res<Edge88>{
            let weight=if let Some(&w)=weights.get(&e.weight){w}else{let w=new.scalar(old.weights[e.weight].clone())?;weights.insert(e.weight,w);w};
            let node=if e.node==0{0}else if let Some(&n)=nodes.get(&e.node){n}else{
                let b=old.nodes[e.node];let lo=copy(old,new,b.lo,nodes,weights)?;let hi=copy(old,new,b.hi,nodes,weights)?;
                let n=new.intern(b.v,lo,hi)?;nodes.insert(e.node,n);n
            };
            Ok(Edge88{node,weight})
        }
        let mut next=Arena88::new();let mut ns=HashMap::new();let mut ws=HashMap::new();
        *global=copy(self,&mut next,*global,&mut ns,&mut ws)?;
        for b in buckets{for e in b{*e=copy(self,&mut next,*e,&mut ns,&mut ws)?;}}
        next.peak_nodes=next.peak_nodes.max(self.peak_nodes);next.peak_weights=next.peak_weights.max(self.peak_weights);
        next.created+=self.created;next.gcd_factors=self.gcd_factors;next.equal_branches=self.equal_branches;
        next.hits=self.hits;next.gcs=self.gcs+1;next.max_factor_nodes=self.max_factor_nodes;next.width=self.width;
        *self=next;Ok(())
    }
    fn report(&self,ns:u128){
        println!("c o induced_width {} peak_nodes {} peak_weights {} created_nodes {} gcd_factors {} equal_branches {} memo_hits {} gc_passes {} max_factor_nodes {} elapsed_ns {}",self.width,self.peak_nodes,self.peak_weights,self.created,self.gcd_factors,self.equal_branches,self.hits,self.gcs,self.max_factor_nodes,ns);
    }
}
fn solve88(a:&mut Arena88,n:usize,c:Vec<Vec<i32>>)->Res<Big88>{
    let(o,w)=plan87(n,&c)?;a.width=w;let mut pos=vec![0;n];for(i,&v)in o.iter().enumerate(){pos[v]=i;}
    let mut b:Vec<Vec<Edge88>>=(0..n).map(|_|Vec::new()).collect();let mut global=ONE88;
    for cl in c{
        let mut l:Vec<_>=cl.into_iter().map(|v|(pos[v.unsigned_abs()as usize-1],v>0)).collect();l.sort_unstable();l.dedup();
        if l.windows(2).any(|x|x[0].0==x[1].0){continue;}
        let r=a.clause(&l)?;if r==ZERO88{return Ok(vec![0]);}
        if r!=ONE88{b[a.var(r)].push(r);}
    }
    for v in 0..n{
        let f=std::mem::take(&mut b[v]);let mut lo=Vec::new();let mut hi=Vec::new();
        for e in f{assert_eq!(a.var(e),v);let(l,h)=a.split(e,v)?;lo.push(l);hi.push(h);}
        let l=a.product(lo)?;let h=a.product(hi)?;let r=a.sum(l,h)?;
        if r==ZERO88{return Ok(vec![0]);}
        if r.node==0{global=a.mult(global,r)?;}else{a.max_factor_nodes=a.max_factor_nodes.max(a.reachable(r));b[a.var(r)].push(r);}
        if a.nodes.len()>CAP88/4||a.weights.len()>CAP88/4{a.collect(&mut b,&mut global)?;}
    }
    assert_eq!(global.node,0);Ok(a.weights[global.weight].clone())
}
fn run88()->Res<()>{
    let args:Vec<_>=std::env::args().collect();
    if args.len()!=2{return Err(refusal("usage: weighted FILE"));}
    let start=Instant::now();let s=fs::read_to_string(&args[1]).map_err(|_|refusal("read"))?;let(n,c)=parse(&s)?;
    let mut a=Arena88::new();let r=solve88(&mut a,n,c);a.report(start.elapsed().as_nanos());
    println!("c s exact arb int {}",decimal(&r?));Ok(())
}
fn main(){if let Err(e)=run88(){println!("c s REFUSED {e}");std::process::exit(3);}}
#[cfg(test)]
mod tests88{
    use super::*;
    #[test]fn integer_exact(){
        let a=multiply(&pow2(180),&[45]);let b=multiply(&pow2(160),&[63]);let g=multiply(&pow2(160),&[9]);
        assert_eq!(gcd88(&a,&b),g);assert_eq!(multiply(&div88(&a,&g),&g),a);assert_eq!(multiply(&div88(&b,&g),&g),b);
        for x in 0..100u64{for y in 1..100u64{assert_eq!(gcd88(&[x],&[y]),vec![gcd(x,y)]);assert_eq!(div88(&[x*y],&[y]),vec![x]);}}
    }
    #[test]fn random_exact(){
        let mut seed=880043046721u64;
        for n in 1..=12{for _ in 0..24{
            let mut c=Vec::new();for _ in 0..18{let mut cl=Vec::new();for _ in 0..3{
                seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let x=((seed>>32)%n as u64+1)as i32;cl.push(if seed>>63==0{x}else{-x});
            }c.push(cl);}
            let t=(0..1u64<<n).filter(|&w|c.iter().all(|q|q.iter().any(|&x|((w>>(x.unsigned_abs()-1))&1==1)==(x>0)))).count().to_string();
            assert_eq!(decimal(&solve88(&mut Arena88::new(),n,c).unwrap()),t);
        }}
    }
    #[test]fn large_counts(){
        for n in [0,7,40,130,400]{assert_eq!(solve88(&mut Arena88::new(),n,vec![]).unwrap(),pow2(n));}
        let c=(0..130).map(|i|vec![3*i+1,3*i+2,3*i+3]).collect();
        let expected=(0..130).fold(vec![1],|v,_|multiply(&v,&[7]));
        assert_eq!(solve88(&mut Arena88::new(),390,c).unwrap(),expected);
    }
    #[test]fn proportional_wide_control(){
        let primes=[2,3,5,7,11,13,17,19,23,29,31,37,41,43,47,53,59,61,67,71,73,79,83,89,97,101,103,107,109,113,127,131,137,139,149,151,157,163,167,173];
        let mut a=Arena88::new();let mut r=ONE88;
        for(i,&p)in primes.iter().enumerate().rev(){
            let w=a.scalar(vec![p]).unwrap();let q=a.scale(r,w).unwrap();r=a.branch(i,r,q).unwrap();
        }
        assert_eq!(a.reachable(r),41);
        let expected=primes.iter().fold(vec![1],|v,&p|multiply(&v,&[p+1]));
        for i in 0..40{let(l,h)=a.split(r,i).unwrap();r=a.sum(l,h).unwrap();}
        assert_eq!(r.node,0);assert_eq!(a.weights[r.weight],expected);
        println!("CIPC88_PRIME_CONTROL|variables=40|distinct_values=1099511627776|reachable_nodes=41|sum={}",decimal(&expected));
    }
    #[test]fn gc_preserves(){
        let mut a=Arena88::new();let w=a.scalar(vec![35]).unwrap();let t=a.scale(ONE88,w).unwrap();
        let mut r=a.branch(1,ONE88,t).unwrap();let q=a.scale(r,w).unwrap();let mut b=vec![vec![q]];
        a.collect(&mut b,&mut r).unwrap();
        let(l,h)=a.split(r,1).unwrap();let s=a.sum(l,h).unwrap();assert_eq!(a.weights[s.weight],vec![36]);
        let(l,h)=a.split(b[0][0],1).unwrap();let s=a.sum(l,h).unwrap();assert_eq!(a.weights[s.weight],vec![1260]);
    }
}
