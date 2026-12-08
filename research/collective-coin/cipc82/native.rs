//! CIPC82: native finite enrolled CNF families. Derived from the authenticated CIPC66 bank.
//! New exact nibble serialization, not a claim of historical Quant codec equivalence.
#![forbid(unsafe_code)]
use std::{collections::{BTreeMap,BTreeSet},fs,io,time::Instant};
type Clause=[i8;3];
type Cnf=Vec<Clause>;
type Perm=[u8;6];
type Sig=[[u8;10];6];
type Answer=([u8;4],[Option<u8>;4]);
type Bits=[u64;4];
const I:Perm=[3,4,5,6,7,8];
const N:usize=6480;
#[derive(Clone)]
struct Module{cnf:Cnf,answer:Answer}
fn norm(mut c:Cnf)->Cnf{for x in &mut c{x.sort_by_key(|l|l.unsigned_abs());}c.sort_unstable();c.dedup();c}
fn image(c:&Cnf,p:Perm)->Cnf{norm(c.iter().map(|cl|cl.map(|x|{let u=x.unsigned_abs();let z=if u>=3{p[usize::from(u-3)]}else{u};if x<0{-(z as i8)}else{z as i8}})).collect())}
fn mapped(w:u8,p:Perm)->u8{let mut out=w&3;for(i,&x)in p.iter().enumerate(){out|=((w>>(i+2))&1)<<(x-1);}out}
fn answer(m:&Module,p:Perm)->Answer{(m.answer.0,m.answer.1.map(|w|w.map(|x|mapped(x,p))))}
fn address(c:&Cnf)->Option<(Sig,Perm)>{
 let mut rows=[([0u8;10],0u8);6];for(i,r)in rows.iter_mut().enumerate(){r.1=I[i];}
 for cl in c{
  if cl.iter().any(|x|!(1..=8).contains(&x.unsigned_abs()))||cl[0].unsigned_abs()==cl[1].unsigned_abs()||cl[1].unsigned_abs()==cl[2].unsigned_abs()||cl[0].unsigned_abs()==cl[2].unsigned_abs(){return None;}
  for &x in cl{let u=x.unsigned_abs();if u<3{continue;}let s=usize::from(x<0);let r=&mut rows[usize::from(u-3)].0;r[s]=r[s].checked_add(1)?;
   for &b in cl{let a=b.unsigned_abs();if a<=2{let k=2+4*s+2*usize::from(a-1)+usize::from(b<0);r[k]=r[k].checked_add(1)?;}}
  }
 }
 rows.sort_unstable();if rows.windows(2).any(|r|r[0].0==r[1].0){return None;}
 Some((rows.map(|r|r.0),rows.map(|r|r.1)))
}
fn rank(p:Perm)->usize{let mut rem=I.to_vec();let mut n=0;for x in p{let j=rem.iter().position(|&a|a==x).unwrap();n=n*rem.len()+j;rem.remove(j);}n}
fn unrank(mut n:usize)->Perm{assert!(n<720);let mut ds=[0;6];for i in 1..=6{ds[6-i]=n%i;n/=i;}let mut rem=I.to_vec();ds.map(|d|rem.remove(d))}
fn bank(b:&[u8])->Vec<Module>{
 assert_eq!(&b[..8],b"PNQ81001");assert_eq!(b[8],9);let mut p=9;let mut out=Vec::new();
 for _ in 0..9{let k=usize::from(b[p]);p+=1;let n=(3*k).div_ceil(2);let bytes=&b[p..p+n];p+=n;
  let mut cs=Vec::new();for i in 0..k{let cl=std::array::from_fn(|j|{let x=i*3+j;let t=(bytes[x/2]>>(4*(x%2)))&15;let a=((t&7)+1)as i8;if t&8!=0{-a}else{a}});cs.push(cl);}
  assert_eq!(norm(cs.clone()),cs);if k%2!=0{assert_eq!(bytes[n-1]>>4,0);}
  let counts:[u8;4]=b[p..p+4].try_into().unwrap();let witnesses=std::array::from_fn(|j|{let x=b[p+4+j];if counts[j]==0{assert_eq!(x,0);None}else{Some(x)}});p+=8;
  assert_eq!(address(&cs).unwrap().1,I);out.push(Module{cnf:cs,answer:(counts,witnesses)});
 }
 assert_eq!(p,b.len());out
}
fn masks()->([Bits;8],[Bits;4]){
 let mut v=[[0u64;4];8];let mut b=[[0u64;4];4];for w in 0..256{for(i,x)in v.iter_mut().enumerate(){if w>>i&1==1{x[w/64]|=1u64<<(w%64);}}b[2*(w&1)+((w>>1)&1)][w/64]|=1u64<<(w%64);} (v,b)
}
fn cold(c:&Cnf,m:&([Bits;8],[Bits;4]))->Answer{
 let mut s=[u64::MAX;4];for cl in c{let mut a=[0u64;4];for &l in cl{let v=m.0[usize::from(l.unsigned_abs()-1)];for i in 0..4{a[i]|=if l<0{!v[i]}else{v[i]};}}for i in 0..4{s[i]&=a[i];}}
 let mut count=[0;4];let mut wit=[None;4];for j in 0..4{for(i,&x)in s.iter().enumerate(){let q=x&m.1[j][i];count[j]+=q.count_ones()as u8;if wit[j].is_none()&&q!=0{wit[j]=Some((64*i+q.trailing_zeros()as usize)as u8);}}}(count,wit)
}
fn sat(c:&Cnf,w:u8)->bool{c.iter().all(|cl|cl.iter().any(|&x|((w>>(x.unsigned_abs()-1))&1==1)==(x>0)))}
fn scalar(c:&Cnf)->[u8;4]{let mut counts=[0;4];for w in 0u8..=255{if sat(c,w){counts[usize::from(2*(w&1)+((w>>1)&1))]+=1;}}counts}
fn verify(c:&Cnf,a:Answer,truth:[u8;4])->usize{
 assert_eq!(a.0,truth);let mut n=0;for j in 0..4{assert_eq!(a.0[j]==0,a.1[j].is_none());if let Some(w)=a.1[j]{assert_eq!(usize::from(2*(w&1)+((w>>1)&1)),j);assert!(sat(c,w));n+=1;}}n
}
fn identify(c:&Cnf,bank:&[Module],index:&BTreeMap<Sig,usize>)->Option<(usize,Perm)>{
 let(s,p)=address(c)?;let &k=index.get(&s)?;if image(&bank[k].cnf,p)!=*c{return None;}Some((k,p))
}
fn median<F:FnMut()->Vec<Answer>>(mut f:F)->(u128,Vec<Answer>){
 let mut times=[0u128;5];let mut o=Vec::new();for t in &mut times{let a=Instant::now();o=std::hint::black_box(f());*t=a.elapsed().as_nanos();}times.sort_unstable();(times[2],o)
}
fn main()->io::Result<()>{
 let args:Vec<String>=std::env::args().collect();assert_eq!(args.len(),2);let raw=fs::read(&args[1])?;assert_eq!(raw.len(),399);
 let t=Instant::now();let modules=bank(&raw);let index:BTreeMap<Sig,usize>=modules.iter().enumerate().map(|(i,m)|(address(&m.cnf).unwrap().0,i)).collect();assert_eq!(index.len(),9);let build=t.elapsed().as_nanos();
 let m=masks();for r in &modules{assert_eq!(cold(&r.cnf,&m),r.answer);verify(&r.cnf,r.answer,scalar(&r.cnf));}
 // Fixed coprime traversal of all calculated addresses. No expanded index in the player.
 let ids:Vec<usize>=(0..N).map(|i|(i*4999+17)%N).collect();assert_eq!(ids.iter().copied().collect::<BTreeSet<_>>().len(),N);
 let targets:Vec<Cnf>=ids.iter().map(|&n|image(&modules[n/720].cnf,unrank(n%720))).collect();assert_eq!(targets.iter().cloned().collect::<BTreeSet<_>>().len(),N);
 for(&n,c)in ids.iter().zip(&targets){let(k,p)=identify(c,&modules,&index).unwrap();assert_eq!(720*k+rank(p),n);}
 let (cold_ns,co)=median(||targets.iter().map(|c|cold(c,&m)).collect());
 let (raw_ns,ro)=median(||targets.iter().map(|c|{let(k,p)=identify(c,&modules,&index).unwrap();answer(&modules[k],p)}).collect());
 let (address_ns,ao)=median(||ids.iter().map(|&n|answer(&modules[n/720],unrank(n%720))).collect());
 assert_eq!(ro,ao);
 let t=Instant::now();let truth:Vec<_>=targets.iter().map(scalar).collect();let oracle_ns=t.elapsed().as_nanos();
 let mut counts=0;let mut witnesses=0;
 for out in [&co,&ro,&ao]{for (c,(a,q))in targets.iter().zip(out.iter().zip(&truth)){witnesses+=verify(c,*a,*q);counts+=4;}}
 // Negative controls: signed-literal change and same-incidence-signature structural mutations.
 let mut polarity=0;let mut collision=BTreeSet::new();
 for c in &targets{let q=norm(c.iter().map(|cl|cl.map(|x|if x.unsigned_abs()==3{-x}else{x})).collect());assert!(identify(&q,&modules,&index).is_none());assert_eq!(cold(&q,&m).0,scalar(&q));polarity+=1;}
 for r in &modules{let c=&r.cnf;let sig=address(c).unwrap().0;
  for i in 0..c.len(){for j in i+1..c.len(){let a=c[i];let b=c[j];let bd=|x:Clause|x.into_iter().filter(|l|l.unsigned_abs()<=2).collect::<Vec<_>>();if bd(a)!=bd(b){continue;}
   for x in 0..3{for y in 0..3{let u=a[x];let v=b[y];if u.unsigned_abs()<3||v.unsigned_abs()<3||(u<0)!=(v<0)||u.unsigned_abs()==v.unsigned_abs(){continue;}
    let mut q=c.clone();q[i][x]=v;q[j][y]=u;let q=norm(q);if let Some((s,_))=address(&q){if s==sig&&identify(&q,&modules,&index).is_none(){collision.insert(q);}}
   }}
  }}
 }
 assert!(!collision.is_empty());for q in &collision{assert!(identify(q,&modules,&index).is_none());assert_eq!(cold(q,&m).0,scalar(q));}
 println!("CIPC82_ACCEPT|status=PASS|modules=9|addresses={N}|count_checks={counts}|witness_checks={witnesses}|polarity_misses={polarity}|same_signature_misses={}|bank_bytes={}|build_ns={build}|cold_ns={cold_ns}|raw_recognition_ns={raw_ns}|preaddressed_ns={address_ns}|oracle_ns={oracle_ns}|scope=enrolled_S6_families|general_p_np=NOT_PROVED",collision.len(),raw.len());
 Ok(())
}
