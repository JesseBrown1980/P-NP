// CIPC85: recursive acquisition of exact boundary functions from flat CNFs.
// Uses the pinned CIPC84 bounded discovery routine. New canonical encoding,
// not a claim of recovery of the historical Quant implementation.
type Learned=BTreeMap<Cnf,Answer>;
// Canonicalize internal variable order and eight signed boundary orientations.
// Return a verified forward transform from the canonical module to the input.
fn canonical85(c:&Cnf)->Option<(Cnf,Edge)>{
 let mut best:Option<(Cnf,Edge)>=None;
 for flags in 0..8u8{
  let q=norm(c.iter().map(|cl|cl.map(|l|{
   let mut x=l.unsigned_abs();let mut neg=l<0;
   if x<=2{if flags&4!=0{x=3-x;}neg^=flags&(1<<(x-1))!=0;}
   if neg{-(x as i8)}else{x as i8}
  })).collect());
  let Some((_,p))=address(&q)else{continue;};
  let mut inv=I;for(i,&v)in p.iter().enumerate(){inv[usize::from(v-3)]=I[i];}
  let k=image(&q,inv);
  let e=Edge{module:0,a:0,b:1,flags,permutation:rank(p)as u16};
  let dummy=Module{cnf:k.clone(),answer:([0;4],[None;4])};
  assert_eq!(local_cnf(&dummy,e),*c);
  if best.as_ref().map_or(true,|(old,_)|k<*old){best=Some((k,e));}
 }best
}
fn inherited85(k:&Cnf,a:Answer,e:Edge)->Answer{
 inherited(&Module{cnf:k.clone(),answer:a},e)
}
fn lookup85(c:&Cnf,l:&Learned)->Option<Answer>{
 let(k,e)=canonical85(c)?;Some(inherited85(&k,*l.get(&k)?,e))
}
fn novel85(parent:&[Module])->Vec<Module>{
 let index=parent.iter().enumerate().map(|(i,m)|(address(&m.cnf).unwrap().0,i)).collect();
 let mut keys=BTreeSet::new();let mut out=Vec::new();
 for m in parent{
  let mut chosen=None;
  for v in 3..=8u8{
   let q=norm(m.cnf.iter().map(|cl|cl.map(|l|if l.unsigned_abs()==v{-l}else{l})).collect());
   if recognize(&q,parent,&index).is_some(){continue;}
   if let Some((key,_))=canonical85(&q){if keys.insert(key){chosen=Some(q);break;}}
  }
  let q=chosen.expect("independent novel orientation");let answer=audit_local(&q);
  out.push(Module{cnf:q,answer});
 }assert_eq!(out.len(),9);out
}
fn cases85(parent:&[Module],train:bool)->(Vec<Flat>,Vec<u128>){
 let mut pool=parent.to_vec();pool.extend(novel85(parent));
 let mut s=if train{850043046721u64}else{850043046722u64};
 let mut cases=Vec::new();let mut truth=Vec::new();
 let count=if train{48}else{96};
 for i in 0..count{
  let k=if train{2+i%3}else{SIZES[i%6]};
  let v=(k+1).min(7);
  let mut edges=Vec::new();
  for j in 0..k{
   let(a,b)=if j<v-1{(if i%3==0{0}else{j},j+1)}else{let a=(rng(&mut s)as usize)%v;(a,(a+1+(rng(&mut s)as usize)%(v-1))%v)};
   let module=if j==0{9+i%9}else{(rng(&mut s)%18)as usize};
   edges.push(Edge{module:module as u8,a:a as u8,b:b as u8,flags:(rng(&mut s)%8)as u8,permutation:(rng(&mut s)%720)as u16});
  }
  let n=Network{vertices:v as u8,edges};
  let local:Vec<_>=n.edges.iter().map(|&e|local_cnf(&pool[usize::from(e.module)],e)).collect();
  let tables:Vec<_>=local.iter().map(audit_local).collect();
  truth.push(eliminate(&n,&tables));
  let nv=v+6*k;let mut perm:Vec<_>=(1..=nv).collect();
  for j in (1..nv).rev(){let r=(rng(&mut s)as usize)%(j+1);perm.swap(j,r);}
  let c=norm(flat(&n,&local).iter().map(|cl|cl.map(|l|{let x=perm[usize::from(l.unsigned_abs()-1)]as i8;if l<0{-x}else{x}})).collect());
  cases.push(Flat{n:nv,c});
 }(cases,truth)
}
fn decode85(b:&[u8],count:usize)->Vec<Flat>{
 assert_eq!(&b[..8],b"PNF84001");
 assert_eq!(usize::from(u16::from_le_bytes(b[8..10].try_into().unwrap())),count);
 let mut p=10;let mut out=Vec::new();
 for _ in 0..count{
  let n=usize::from(b[p]);let k=usize::from(u16::from_le_bytes(b[p+1..p+3].try_into().unwrap()));p+=3;
  assert!((1..=79).contains(&n)&&k>0);
  let c:Cnf=b[p..p+3*k].chunks_exact(3).map(|w|[w[0]as i8,w[1]as i8,w[2]as i8]).collect();p+=3;
  assert!(c.iter().all(|r|r.iter().all(|x|x.unsigned_abs()>0&&usize::from(x.unsigned_abs())<=n)&&mask(*r).count_ones()==3));
  assert_eq!(norm(c.clone()),c);out.push(Flat{n,c});
 }assert_eq!(p,b.len());out
}
fn pack85(l:&Learned)->Vec<u8>{
 assert!(l.len()<=255);let mut b=b"PNL85001".to_vec();b.push(l.len()as u8);
 for(c,a)in l{
  assert!(c.len()<=255);b.push(c.len()as u8);
  let nibbles:Vec<u8>=c.iter().flatten().map(|x|(x.unsigned_abs()-1)|if *x<0{8}else{0}).collect();
  for z in nibbles.chunks(2){b.push(z[0]|(z.get(1).copied().unwrap_or(0)<<4));}
  b.extend(a.0);b.extend(a.1.map(|x|x.unwrap_or(0)));
 }b
}
fn load85(b:&[u8])->Learned{
 assert_eq!(&b[..8],b"PNL85001");let mut p=9;let mut l=Learned::new();
 for _ in 0..b[8]{
  let k=usize::from(b[p]);p+=1;let n=(3*k).div_ceil(2);let raw=&b[p..p+n];p+=n;
  if k%2!=0{assert_eq!(raw[n-1]>>4,0);}
  let c:Cnf=(0..k).map(|i|std::array::from_fn(|j|{let x=i*3+j;let t=(raw[x/2]>>(4*(x%2)))&15;let a=((t&7)+1)as i8;if t&8!=0{-a}else{a}})).collect();
  let counts:[u8;4]=b[p..p+4].try_into().unwrap();
  let witnesses=std::array::from_fn(|j|{let x=b[p+4+j];if counts[j]==0{assert_eq!(x,0);None}else{Some(x)}});p+=8;
  assert_eq!(canonical85(&c).unwrap().0,c);verify(&c,(counts,witnesses),scalar(&c));assert!(l.insert(c,(counts,witnesses)).is_none());
 }assert_eq!(p,b.len());assert_eq!(pack85(&l),b);l
}
#[derive(Clone,Copy,Default)]
struct Stats85{solved:usize,held:usize,blocks:usize,parent:usize,learned:usize,cold:usize,acquired:usize}
fn process85(f:&Flat,parent:&[Module],index:&BTreeMap<Sig,usize>,m:&([Bits;8],[Bits;4]),l:&mut Learned,mode:u8,stats:&mut Stats85)->Option<Global>{
 let Some(p)=discover(f)else{
  if f.n<=16{stats.solved+=1;return Some(brute(f));}stats.held+=1;return None;
 };
 let mut tables=Vec::new();
 for z in &p.blocks{
  stats.blocks+=1;
  if mode>0{if let Some(a)=recognize(&z.local,parent,index){stats.parent+=1;tables.push(a);continue;}}
  if mode>=2{if let Some(a)=lookup85(&z.local,l){stats.learned+=1;tables.push(a);continue;}}
  stats.cold+=1;
  let a=cold(&z.local,m);
  if mode==3{if let Some((k,e))=canonical85(&z.local){
   let q=cold(&k,m);verify(&k,q,scalar(&k));let q_local=inherited85(&k,q,e);verify(&z.local,q_local,a.0);
   // Only a fully verified canonical function enters the bank.
   assert_eq!(q_local.0,a.0);
   if l.insert(k,q).is_none(){stats.acquired+=1;}
  }}
  tables.push(a);
 }
 stats.solved+=1;Some(global(&p,&tables))
}
fn oracle85(fs:&[Flat],r:&[Option<Global>],b:&[u8]){
 assert_eq!(b.len(),16*fs.len());
 for(i,(f,x))in fs.iter().zip(r).enumerate(){if let Some((n,w))=x{
  let want=u128::from_le_bytes(b[i*16..i*16+16].try_into().unwrap());assert_eq!(*n,want);
  assert_eq!(*n==0,w.is_none());if let Some(v)=w{assert!(valid(&f.c,*v));}
 }}
}
fn bench85(fs:&[Flat],parent:&[Module],index:&BTreeMap<Sig,usize>,m:&([Bits;8],[Bits;4]),learned:&Learned,mode:u8)->(u128,Vec<Option<Global>>,Stats85){
 let mut times=[0u128;5];let mut out=Vec::new();let mut stats=Stats85::default();
 for t in &mut times{let mut l=learned.clone();stats=Stats85::default();let start=Instant::now();
  out=std::hint::black_box(fs.iter().map(|f|process85(f,parent,index,m,&mut l,mode,&mut stats)).collect());
  *t=start.elapsed().as_nanos();assert_eq!(&l,learned);
 }times.sort_unstable();(times[2],out,stats)
}
fn main()->io::Result<()>{
 let a:Vec<_>=std::env::args().collect();assert!(a.len()>=3);
 let raw=fs::read(&a[2])?;assert_eq!(raw.len(),399);let parent=bank(&raw);let m=masks();
 let index=parent.iter().enumerate().map(|(i,r)|(address(&r.cnf).unwrap().0,i)).collect::<BTreeMap<_,_>>();
 for r in &parent{verify(&r.cnf,r.answer,scalar(&r.cnf));}
 match a[1].as_str(){
 "generate"=>{assert_eq!(a.len(),7);for(train,ip,op)in[(true,3,4),(false,5,6)]{let(c,t)=cases85(&parent,train);fs::write(&a[ip],encode(&c))?;fs::write(&a[op],t.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>())?;}}
 "train"=>{assert_eq!(a.len(),6);let fs=decode85(&fs::read(&a[3])?,48);let mut learned=Learned::new();let mut st=Stats85::default();let now=Instant::now();
 let result:Vec<_>=fs.iter().map(|f|process85(f,&parent,&index,&m,&mut learned,3,&mut st)).collect();let ns=now.elapsed().as_nanos();
 oracle85(&fs,&result,&std::fs::read(&a[4])?);let wire=pack85(&learned);assert_eq!(load85(&wire),learned);assert!(st.acquired>0&&st.learned>0);
 std::fs::write(&a[5],&wire)?;
 println!("CIPC85_TRAIN|inputs=48|solved={}|held={}|blocks={}|parent_hits={}|acquired={}|reuse_hits={}|cold_compiles={}|learned_bytes={}|train_ns={ns}",st.solved,st.held,st.blocks,st.parent,st.acquired,st.learned,st.cold,wire.len());}
 "play"=>{assert_eq!(a.len(),6);let fs=decode85(&fs::read(&a[3])?,96);let expected=std::fs::read(&a[4])?;let wire=std::fs::read(&a[5])?;let now=Instant::now();let learned=load85(&wire);let setup=now.elapsed().as_nanos();
 let(cn,c,cs)=bench85(&fs,&parent,&index,&m,&learned,0);let(pn,p,ps)=bench85(&fs,&parent,&index,&m,&learned,1);let(ln,l,ls)=bench85(&fs,&parent,&index,&m,&learned,2);
 for r in [&c,&p,&l]{oracle85(&fs,r,&expected);}assert_eq!(c.iter().map(|x|x.map(|r|r.0)).collect::<Vec<_>>(),l.iter().map(|x|x.map(|r|r.0)).collect::<Vec<_>>());assert_eq!(cs.solved,ls.solved);assert_eq!(cs.held,ls.held);assert_eq!(ps.solved,ls.solved);assert_eq!(ps.held,ls.held);assert!(ls.learned>0&&ls.cold<ps.cold);
 println!("CIPC85_ACCEPT|status=PASS|heldout=96|solved={}|held={}|blocks={}|parent_hits={}|learned_hits={}|parent_cold={}|learned_cold={}|learned_functions={}|parent_bytes=399|learned_bytes={}|cold_ns={cn}|parent_ns={pn}|learned_ns={ln}|load_audit_ns={setup}|no_test_updates=1|scope=bounded_flat_cnf|general_p_np=NOT_PROVED",ls.solved,ls.held,ls.blocks,ls.parent,ls.learned,ps.cold,ls.cold,learned.len(),wire.len());}
 _=>panic!("unknown mode"),
 }Ok(())
}
