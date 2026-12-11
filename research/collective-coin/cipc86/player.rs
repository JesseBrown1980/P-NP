//! CIPC86: flat DIMACS exact integer counter, no planted sidecars or trained banks.
//! Cold = min-fill bucket elimination. Matrix = same engine plus exact residual
//! factor extraction/independence reduction. These are conventional exact algebra;
//! this adapter does not assert a novel asymptotic algorithm.
#![forbid(unsafe_code)]
use std::{collections::BTreeSet,fs,time::Instant};
const MAX_WIDTH:usize=25;
const MAX_WORDS:usize=64*1024*1024; // 512 MiB per table; fail closed.
type Res<T>=Result<T,String>;
fn refusal(s:&str)->String{s.to_owned()}
fn trimmed(a:&[u64])->&[u64]{let mut n=a.len();while n>0&&a[n-1]==0{n-=1;}&a[..n]}
fn mul(a:&[u64],b:&[u64],out:&mut[u64]){
    out.fill(0);
    let a=trimmed(a);let b=trimmed(b);
    for(i,&x)in a.iter().enumerate(){let mut carry=0u128;
        for(j,&y)in b.iter().enumerate(){let k=i+j;let z=u128::from(x)*u128::from(y)+u128::from(out[k])+carry;out[k]=z as u64;carry=z>>64;}
        if carry!=0{assert!(i+b.len()<out.len());assert_eq!(out[i+b.len()],0);out[i+b.len()]=carry as u64;}
    }
}
fn add(a:&mut[u64],b:&[u64]){
    let mut c=0u128;for(i,x)in a.iter_mut().enumerate(){let z=u128::from(*x)+u128::from(*b.get(i).unwrap_or(&0))+c;*x=z as u64;c=z>>64;}assert_eq!(c,0);
}
fn multiply(a:&[u64],b:&[u64])->Vec<u64>{let mut o=vec![0;a.len()+b.len()];mul(a,b,&mut o);o.truncate(trimmed(&o).len().max(1));o}
fn decimal(a:&[u64])->String{
    let mut x=a.to_vec();let mut digits=Vec::new();while !trimmed(&x).is_empty(){let mut r=0u128;for v in x.iter_mut().rev(){let q=(r<<64)|u128::from(*v);*v=(q/1_000_000_000)as u64;r=q%1_000_000_000;}digits.push(r as u32);}
    if digits.is_empty(){return "0".into();}let mut s=digits.pop().unwrap().to_string();while let Some(v)=digits.pop(){s.push_str(&format!("{v:09}"));}s
}
fn pow2(n:usize)->Vec<u64>{let mut a=vec![0;n/64+1];a[n/64]=1u64<<(n%64);a}
fn gcd(mut a:u64,mut b:u64)->u64{while b!=0{(a,b)=(b,a%b);}a}
#[derive(Clone)]
struct Factor{vars:Vec<usize>,stride:usize,data:Vec<u64>,exp:usize}
impl Factor{
    fn new(vars:Vec<usize>,mut data:Vec<u64>,stride:usize)->Self{
        assert_eq!(data.len(),(1usize<<vars.len())*stride);
        let mut best:Option<&[u64]>=None;
        for v in data.chunks_exact(stride){if best.map_or(true,|b|v.iter().rev().cmp(b.iter().rev()).is_gt()){best=Some(v);}}
        let max=trimmed(best.unwrap());let bits=max.last().map_or(0,|x|64*(max.len()-1)+64-x.leading_zeros()as usize);
        let power=max.iter().map(|x|x.count_ones()).sum::<u32>()==1;
        let exp=bits.saturating_sub(usize::from(power));
        let used=max.len().max(1);
        if used<stride{let count=data.len()/stride;for i in 0..count{data.copy_within(i*stride..i*stride+used,i*used);}data.truncate(count*used);}
        Self{vars,stride:used,data,exp}
    }
    fn get(&self,i:usize)->&[u64]{&self.data[i*self.stride..(i+1)*self.stride]}
    fn zero(&self)->bool{self.data.iter().all(|&x|x==0)}
}
// Clause reader preserves declared free variables, accepts multi-line clauses,
// rejects malformed headers and out-of-range literals; tautologies are neutral.
fn parse(s:&str)->Res<(usize,Vec<Vec<i32>>)>{
    let mut head=None;let mut clauses=Vec::new();let mut c=Vec::new();
    for line in s.lines(){let line=line.trim();if line.is_empty()||line.starts_with('c'){continue;}
        if line.starts_with('%'){break;}
        if line.starts_with('p'){let p:Vec<_>=line.split_whitespace().collect();if head.is_some()||p.len()!=4||p[1]!="cnf"{return Err(refusal("bad_header"));}
            head=Some((p[2].parse::<usize>().map_err(|_|refusal("bad_n"))?,p[3].parse::<usize>().map_err(|_|refusal("bad_m"))?));continue;}
        let(n,_)=head.ok_or_else(||refusal("missing_header"))?;
        for w in line.split_whitespace(){let l=w.parse::<i32>().map_err(|_|refusal("bad_literal"))?;if l==0{clauses.push(std::mem::take(&mut c));}
            else{if l.unsigned_abs()as usize>n{return Err(refusal("literal_out_of_range"));}c.push(l);}}
    }
    let(n,m)=head.ok_or_else(||refusal("missing_header"))?;if !c.is_empty()||m!=clauses.len()||n>1_000_000{return Err(refusal("invalid_extent"));}Ok((n,clauses))
}
fn initial(n:usize,clauses:Vec<Vec<i32>>)->Res<(Vec<Factor>,Vec<BTreeSet<usize>>)>{
    let mut factors=Vec::new();let mut adj=vec![BTreeSet::new();n];
    for c in clauses{let mut l=c;l.sort_unstable_by_key(|v|(v.unsigned_abs(),*v));l.dedup();if l.windows(2).any(|x|x[0].unsigned_abs()==x[1].unsigned_abs()){continue;}
        if l.len()>MAX_WIDTH{return Err(refusal("clause_width"));}
        let vars:Vec<_>=l.iter().map(|x|x.unsigned_abs()as usize-1).collect();
        let bad=l.iter().enumerate().fold(0usize,|a,(i,&x)|a|(usize::from(x<0)<<i));
        let mut d=vec![1;1usize<<vars.len()];d[bad]=0;
        for &v in &vars{for &u in &vars{if u!=v{adj[v].insert(u);}}}
        factors.push(Factor::new(vars,d,1));
    }Ok((factors,adj))
}
fn order(mut adj:Vec<BTreeSet<usize>>)->Res<(Vec<usize>,usize)>{
    let n=adj.len();let mut live=vec![true;n];let mut o=Vec::with_capacity(n);let mut maxw=0;
    for _ in 0..n{
        // Min-fill for benchmark-scale graphs; min-degree for large graphs.
        let v=(0..n).filter(|&x|live[x]).min_by_key(|&x|{
            let d=adj[x].len();let fill=if n<=1500&&d<=MAX_WIDTH+8{
                adj[x].iter().enumerate().map(|(i,&a)|adj[x].iter().skip(i+1).filter(|&&b|!adj[a].contains(&b)).count()).sum()
            }else if n<=1500{d.saturating_mul(d)}else{0};
            (fill,d,x)
        }).unwrap();
        let neighbors:Vec<_>=adj[v].iter().copied().collect();maxw=maxw.max(neighbors.len());
        if neighbors.len()>MAX_WIDTH{return Err(format!("induced_width_exceeds_{MAX_WIDTH}"));}
        live[v]=false;o.push(v);for &a in &neighbors{adj[a].remove(&v);for &b in &neighbors{if a!=b{adj[a].insert(b);}}}adj[v].clear();
    }Ok((o,maxw))
}
struct Projection{lo:Vec<usize>,hi:Vec<usize>,bit:usize}
fn projection(f:&Factor,scope:&[usize],v:usize,split:usize)->Projection{
    let mut low=Vec::new();let mut high=Vec::new();let mut bit=0;
    for(i,&u)in f.vars.iter().enumerate(){if u==v{bit=1<<i;}else{
        let j=scope.binary_search(&u).unwrap();if j<split{low.push((j,i));}else{high.push((j-split,i));}
    }}assert_ne!(bit,0);
    let table=|n:usize,m:&[(usize,usize)]|->Vec<usize>{(0..1usize<<n).map(|x|m.iter().fold(0,|r,&(a,b)|r|(((x>>a)&1)<<b))).collect()};
    Projection{lo:table(split,&low),hi:table(scope.len()-split,&high),bit}
}
fn contract(v:usize,fs:&[Factor])->Res<Factor>{
    let mut scope:Vec<_>=fs.iter().flat_map(|f|f.vars.iter().copied()).filter(|&u|u!=v).collect();scope.sort_unstable();scope.dedup();
    if scope.len()>MAX_WIDTH{return Err(refusal("factor_width"));}
    let exp=fs.iter().map(|f|f.exp).sum::<usize>()+1;
    let stride=exp/64+1;let entries=1usize<<scope.len();
    let words=entries.checked_mul(stride).ok_or_else(||refusal("extent_overflow"))?;
    if words>MAX_WORDS{return Err(refusal("factor_memory_cap"));}
    let mut data=Vec::new();data.try_reserve_exact(words).map_err(|_|refusal("allocation"))?;data.resize(words,0);
    let split=scope.len()/2;let lo_mask=(1usize<<split)-1;
    let ps:Vec<_>=fs.iter().map(|f|projection(f,&scope,v,split)).collect();
    if exp<=127{
        for(y,out)in data.chunks_exact_mut(stride).enumerate(){
            let mut p=1u128;let mut q=1u128;
            for(f,z)in fs.iter().zip(&ps){
                let i=z.lo[y&lo_mask]|z.hi[y>>split];let a=f.get(i);let b=f.get(i|z.bit);
                let aa=u128::from(a[0])|(u128::from(*a.get(1).unwrap_or(&0))<<64);
                let bb=u128::from(b[0])|(u128::from(*b.get(1).unwrap_or(&0))<<64);
                p=p.checked_mul(aa).unwrap();q=q.checked_mul(bb).unwrap();
                if p==0&&q==0{break;}
            }
            let r=p.checked_add(q).unwrap();out[0]=r as u64;if stride==2{out[1]=(r>>64)as u64;}
        }
    }else{
        let mut p=vec![0;stride];let mut q=vec![0;stride];let mut tmp=vec![0;stride];
        for(y,out)in data.chunks_exact_mut(stride).enumerate(){
            p.fill(0);q.fill(0);p[0]=1;q[0]=1;
            for(f,z)in fs.iter().zip(&ps){
                let i=z.lo[y&lo_mask]|z.hi[y>>split];
                mul(&p,f.get(i),&mut tmp);std::mem::swap(&mut p,&mut tmp);
                mul(&q,f.get(i|z.bit),&mut tmp);std::mem::swap(&mut q,&mut tmp);
                if trimmed(&p).is_empty()&&trimmed(&q).is_empty(){break;}
            }add(&mut p,&q);out.copy_from_slice(&p);
        }
    }Ok(Factor::new(scope,data,stride))
}
#[derive(Default)]
struct Metrics{peak:usize,contractions:usize,constant_gcd:usize,independent:usize,separable:usize}
fn remove_bit(i:usize,b:usize)->usize{let m=(1usize<<b)-1;(i&m)|((i&!m)<<1)}
// Exact residual factorization for small factors: remove a common integer
// multiplier, remove variables with equal slices, or separate proportional
// slices via primitive nonnegative integer pairs. No approximation.
fn reduce(f:Factor,g:&mut Vec<u64>,st:&mut Metrics)->Vec<Factor>{
    if f.stride!=1||f.vars.len()>8{return vec![f];}
    let mut v=f.vars;let mut d=f.data;
    let k=d.iter().copied().fold(0,gcd);if k==0{return vec![Factor::new(Vec::new(),vec![0],1)];}
    if k>1{*g=multiply(g,&[k]);for x in &mut d{*x/=k;}st.constant_gcd+=1;}
    let mut out=Vec::new();let mut b=0;
    while b<v.len(){
        let n=1usize<<(v.len()-1);let mut pair=None;let mut rest=Vec::with_capacity(n);let mut ok=true;
        for i in 0..n{let j=remove_bit(i,b);let a=d[j];let c=d[j|(1<<b)];let h=gcd(a,c);rest.push(h);
            if h>0{let r=(a/h,c/h);if pair.is_some_and(|p|p!=r){ok=false;break;}pair=Some(r);}
        }
        if ok{let(a,c)=pair.expect("nonzero factor");let var=v.remove(b);d=rest;
            if a==c{assert_eq!(a,1);st.independent+=1;}else{out.push(Factor::new(vec![var],vec![a,c],1));st.separable+=1;}
            // Previous non-separable axes remain non-separable after extracting
            // an independent multiplier; restart is cheap on <=8 variables.
            b=0;
        }else{b+=1;}
    }
    out.push(Factor::new(v,d,1));out
}
fn place(f:Factor,b:&mut[Vec<Factor>],pos:&[usize],g:&mut Vec<u64>){
    if f.vars.is_empty(){*g=multiply(g,&f.data);}else{let p=f.vars.iter().map(|&u|pos[u]).min().unwrap();b[p].push(f);}
}
fn solve(n:usize,clauses:Vec<Vec<i32>>,matrix:bool)->Res<(Vec<u64>,usize,Metrics)>{
    let (f,adj)=initial(n,clauses)?;
    if f.iter().any(Factor::zero){return Ok((vec![0],0,Metrics::default()));}
    let (o,w)=order(adj)?;let mut pos=vec![0;n];for(i,&v)in o.iter().enumerate(){pos[v]=i;}
    let mut b:Vec<Vec<Factor>>=(0..n).map(|_|Vec::new()).collect();let mut g=vec![1];let mut st=Metrics::default();
    for t in f{place(t,&mut b,&pos,&mut g);}
    let mut free=0usize;
    for(i,&v)in o.iter().enumerate(){
        let fs=std::mem::take(&mut b[i]);if fs.is_empty(){free+=1;continue;}
        let t=contract(v,&fs)?;st.contractions+=1;st.peak=st.peak.max(t.data.len()*8);
        if t.zero(){return Ok((vec![0],w,st));}
        if matrix{for q in reduce(t,&mut g,&mut st){place(q,&mut b,&pos,&mut g);}}
        else{place(t,&mut b,&pos,&mut g);}
    }
    Ok((multiply(&g,&pow2(free)),w,st))
}
fn run()->Res<()>{
    let a:Vec<_>=std::env::args().collect();
    if a.len()!=3||!matches!(a[1].as_str(),"count"|"cold"){return Err(refusal("usage: player count|cold FILE"));}
    let start=Instant::now();let s=fs::read_to_string(&a[2]).map_err(|_|refusal("read"))?;let(n,c)=parse(&s)?;
    let(v,w,m)=solve(n,c,a[1]=="count")?;
    println!("c o induced_width {w} peak_factor_bytes {} contractions {} gcd_extractions {} independent_axes {} separable_axes {} elapsed_ns {}",m.peak,m.contractions,m.constant_gcd,m.independent,m.separable,start.elapsed().as_nanos());
    println!("c s exact arb int {}",decimal(&v));Ok(())
}
fn main(){if let Err(e)=run(){println!("c s REFUSED {e}");std::process::exit(3);}}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn free_and_large(){for n in [0,1,64,129,400]{let s=format!("p cnf {n} 0\n");let(n,c)=parse(&s).unwrap();for mode in [false,true]{assert_eq!(solve(n,c.clone(),mode).unwrap().0,pow2(n));}}}
 #[test]fn decimal_and_mult(){assert_eq!(decimal(&pow2(128)),"340282366920938463463374607431768211456");assert_eq!(decimal(&multiply(&pow2(129),&pow2(130))),decimal(&pow2(259)));assert_eq!(multiply(&[u64::MAX],&[u64::MAX]),vec![1,u64::MAX-1]);}
 #[test]fn exact_random(){let mut seed=12u64;let mut r=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed>>32};for n in 1..=10{for _ in 0..30{
 let mut c=Vec::new();for _ in 0..12{let mut q=Vec::new();for _ in 0..3{let x=(r()%n as u64+1)as i32;q.push(if r()&1==0{x}else{-x});}c.push(q);}
 let truth=(0..1u64<<n).filter(|&w|c.iter().all(|q|q.iter().any(|&x|((w>>(x.unsigned_abs()-1))&1==1)==(x>0)))).count().to_string();
 for mode in [false,true]{assert_eq!(decimal(&solve(n,c.clone(),mode).unwrap().0),truth);}
 }}}
 #[test]fn residual_separable(){let mut g=vec![1];let mut s=Metrics::default();let f=Factor::new(vec![0,1],vec![6,9,10,15],1);let q=reduce(f,&mut g,&mut s);assert_eq!(q.iter().map(|x|x.vars.len()).sum::<usize>(),2);assert!(s.separable>0);for y in 0..4{let mut a=g[0];for x in &q{let i=x.vars.iter().enumerate().fold(0,|z,(j,&v)|z|(((y>>v)&1)<<j));a*=x.data[i];}assert_eq!(a,[6,9,10,15][y]);}}
 #[test]fn empty_clause(){let(n,c)=parse("p cnf 3 1\n0\n").unwrap();assert_eq!(solve(n,c,true).unwrap().0,vec![0]);}
}
