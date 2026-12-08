// CIPC84 flat-CNF separator discovery. Appended to pinned CIPC82/83 sources.
#[derive(Clone)]
struct Flat{n:usize,c:Cnf}
#[derive(Clone)]
struct Block{inside:u128,ends:[usize;2],ids:Vec<usize>,local:Cnf,vars:Vec<usize>}
#[derive(Clone)]
struct Plan{net:Network,blocks:Vec<Block>,map:Vec<usize>}
fn bits(mut x:u128)->Vec<usize>{let mut v=Vec::new();while x!=0{let i=x.trailing_zeros()as usize;v.push(i);x&=x-1;}v}
fn mask(c:Clause)->u128{c.iter().fold(0,|m,x|m|(1u128<<(x.unsigned_abs()-1)))}
fn candidates(f:&Flat)->Vec<Block>{
 let all=(1u128<<f.n)-1;let mut adj=vec![0u128;f.n];let cm:Vec<_>=f.c.iter().copied().map(mask).collect();
 for &m in &cm{for i in bits(m){adj[i]|=m&!(1u128<<i);}}
 let mut out=Vec::new();
 for a in 0..f.n{for b in a+1..f.n{
  let ends=(1u128<<a)|(1u128<<b);let mut unseen=all&!ends;
  while unseen!=0{
   let mut todo=unseen&unseen.wrapping_neg();let mut comp=0;
   while todo!=0{let i=todo.trailing_zeros()as usize;let bit=1u128<<i;todo&=!bit;if comp&bit!=0{continue;}comp|=bit;todo|=adj[i]&!ends&!comp;}
   unseen&=!comp;
   if comp.count_ones()!=6{continue;}
   let border=bits(comp).iter().fold(0u128,|x,&i|x|adj[i])&!comp;
   if border!=ends{continue;}
   let ids:Vec<_>=cm.iter().enumerate().filter_map(|(i,&x)|if x&comp!=0{Some(i)}else{None}).collect();
   if ids.is_empty()||ids.iter().any(|&i|cm[i]&!(comp|ends)!=0){continue;}
   let mut vars=vec![a,b];vars.extend(bits(comp));
   let local=norm(ids.iter().map(|&i|f.c[i].map(|l|{let pos=vars.iter().position(|&x|x==usize::from(l.unsigned_abs()-1)).unwrap()+1;if l<0{-(pos as i8)}else{pos as i8}})).collect());
   if local.len()!=ids.len(){continue;}
   out.push(Block{inside:comp,ends:[a,b],ids,local,vars});
  }
 }}
 out
}
fn search_cover(c:&[Block],by:&[Vec<usize>],used:&mut[bool],inside:u128,bound:u128,picked:&mut Vec<usize>,budget:&mut usize)->bool{
 if *budget==0{return false;}*budget-=1;
 let eligible=|z:&Block|{let e=(1u128<<z.ends[0])|(1u128<<z.ends[1]);z.inside&(inside|bound)==0&&e&inside==0&&(bound|e).count_ones()<=7&&z.ids.iter().all(|&i|!used[i])};
 let next=used.iter().enumerate().filter(|(_,v)|!**v).min_by_key(|(i,_)|by[*i].iter().filter(|&&j|eligible(&c[j])).count()).map(|(i,_)|i);
 let Some(i)=next else{return true;};if picked.len()>=12{return false;}
 let options:Vec<_>=by[i].iter().copied().filter(|&j|eligible(&c[j])).collect();
 for j in options{let z=&c[j];for &i in &z.ids{used[i]=true;}picked.push(j);
  let e=(1u128<<z.ends[0])|(1u128<<z.ends[1]);
  if search_cover(c,by,used,inside|z.inside,bound|e,picked,budget){return true;}
  picked.pop();for &i in &z.ids{used[i]=false;}
 }false
}
fn discover(f:&Flat)->Option<Plan>{
 if f.n==0||f.n>79||f.c.is_empty(){return None;}
 let c=candidates(f);let mut by=vec![Vec::new();f.c.len()];
 for(j,z)in c.iter().enumerate(){for &i in &z.ids{by[i].push(j);}}
 let mut picked=Vec::new();if !search_cover(&c,&by,&mut vec![false;f.c.len()],0,0,&mut picked,&mut 5000){return None;}
 let blocks:Vec<_>=picked.iter().map(|&i|c[i].clone()).collect();
 let mut map:Vec<_>=blocks.iter().flat_map(|z|z.ends).collect();map.sort_unstable();map.dedup();
 let v=map.len();let mut edges=Vec::new();
 for z in &blocks{edges.push(Edge{module:0,a:map.iter().position(|&i|i==z.ends[0]).unwrap()as u8,b:map.iter().position(|&i|i==z.ends[1]).unwrap()as u8,flags:0,permutation:0});}
 for z in &blocks{map.extend(&z.vars[2..]);}
 if map.len()!=f.n||map.iter().copied().collect::<BTreeSet<_>>().len()!=f.n{return None;}
 // Exact flattening guard: every clause reconstructed, no hidden cross edge.
 let net=Network{vertices:v as u8,edges};let local:Vec<_>=blocks.iter().map(|z|z.local.clone()).collect();
 let reconstructed=norm(flat(&net,&local).iter().map(|cl|cl.map(|l|{let x=(map[usize::from(l.unsigned_abs()-1)]+1)as i8;if l<0{-x}else{x}})).collect());
 if reconstructed!=f.c{return None;}Some(Plan{net,blocks,map})
}
fn recognize(c:&Cnf,bank:&[Module],index:&BTreeMap<Sig,usize>)->Option<Answer>{
 for flags in 0..8u8{
  let q=norm(c.iter().map(|cl|cl.map(|l|{
   let mut x=l.unsigned_abs();let mut neg=l<0;
   if x<=2{if flags&4!=0{x=3-x;}neg^=flags&(1<<(x-1))!=0;}
   if neg{-(x as i8)}else{x as i8}
  })).collect());
  if let Some((k,p))=identify(&q,bank,index){
   let e=Edge{module:k as u8,a:0,b:1,flags,permutation:rank(p)as u16};
   if local_cnf(&bank[k],e)==*c{return Some(inherited(&bank[k],e));}
  }
 }None
}
fn global(p:&Plan,t:&[Answer])->Global{
 let (n,w)=compose(&p.net,t);(n,w.map(|x|p.map.iter().enumerate().fold(0u128,|a,(i,&j)|a|(((x>>i)&1)<<j))))
}
fn brute(f:&Flat)->Global{
 assert!(f.n<=16);let mut n=0;let mut w=None;
 for x in 0..1u128<<f.n{if valid(&f.c,x){n+=1;if w.is_none(){w=Some(x);}}}(n,w)
}
fn solve(f:&Flat,bank:&[Module],index:&BTreeMap<Sig,usize>,m:&([Bits;8],[Bits;4]),warm:bool)->(Option<Global>,usize,usize){
 if let Some(p)=discover(f){
  let mut hits=0;let mut t=Vec::new();
  for z in &p.blocks{let a=if warm{recognize(&z.local,bank,index)}else{None};if a.is_some(){hits+=1;}t.push(a.unwrap_or_else(||cold(&z.local,m)));}
  (Some(global(&p,&t)),p.blocks.len(),hits)
 }else if f.n<=16{(Some(brute(f)),0,0)}else{(None,0,0)}
}
fn fresh(bank:&[Module])->(Vec<Flat>,Vec<u128>){
 let mut s=840043046721u64;let mut fs=Vec::new();let mut truth=Vec::new();
 for k in SIZES{for trial in 0..16{
  let v=(k+1).min(7);let mut edges=Vec::new();
  for j in 0..k{let(a,b)=if j<v-1{(if trial%3==0{0}else{j},j+1)}else{let a=(rng(&mut s)as usize)%v;(a,(a+1+(rng(&mut s)as usize)%(v-1))%v)};
   edges.push(Edge{module:(rng(&mut s)%9)as u8,a:a as u8,b:b as u8,flags:(rng(&mut s)%8)as u8,permutation:(rng(&mut s)%720)as u16});}
  let n=Network{vertices:v as u8,edges};let local:Vec<_>=n.edges.iter().map(|&e|local_cnf(&bank[usize::from(e.module)],e)).collect();
  let tables:Vec<_>=local.iter().map(audit_local).collect();truth.push(eliminate(&n,&tables));
  let nv=v+6*k;let mut perm:Vec<_>=(1..=nv).collect();for i in (1..nv).rev(){let j=(rng(&mut s)as usize)%(i+1);perm.swap(i,j);}
  let c=norm(flat(&n,&local).iter().map(|cl|cl.map(|l|{let x=perm[usize::from(l.unsigned_abs()-1)]as i8;if l<0{-x}else{x}})).collect());fs.push(Flat{n:nv,c});
 }}
 // Independent unstructured controls. No supplied decomposition or answer hints.
 for trial in 0..16{let n=12;let mut c=Vec::new();for _ in 0..(if trial%2==0{44}else{60}){
  let mut ids=BTreeSet::new();while ids.len()<3{ids.insert((rng(&mut s)%12+1)as i8);}
  let row:Vec<_>=ids.into_iter().map(|v|if rng(&mut s)&1==0{v}else{-v}).collect();c.push(row.try_into().unwrap());
 }let f=Flat{n,c:norm(c)};truth.push(brute(&f).0);fs.push(f);}
 (fs,truth)
}
// Explicit per-record extents and bounded fields. Shared with acquisition.
fn encode(fs:&[Flat])->Vec<u8>{
 let mut b=b"PNF84002".to_vec();b.extend(u16::try_from(fs.len()).unwrap().to_le_bytes());
 for (i,f) in fs.iter().enumerate(){
  assert!((1..=79).contains(&f.n)&&!f.c.is_empty(),"invalid generated record {i}: n={} clauses={}",f.n,f.c.len());
  assert!(f.c.iter().all(|r|r.iter().all(|x|x.unsigned_abs()>0&&usize::from(x.unsigned_abs())<=f.n)&&mask(*r).count_ones()==3));
  let len=u32::try_from(6+3*f.c.len()).unwrap();b.extend(len.to_le_bytes());b.extend(u16::try_from(f.n).unwrap().to_le_bytes());b.extend(u32::try_from(f.c.len()).unwrap().to_le_bytes());
  for c in &f.c{for &l in c{b.push(l as u8);}}
 }b
}
fn decode_count(b:&[u8],expected:usize)->Vec<Flat>{
 assert_eq!(&b[..8],b"PNF84002");let count=usize::from(u16::from_le_bytes(b[8..10].try_into().unwrap()));assert_eq!(count,expected);
 let mut p=10;let mut out=Vec::new();
 for i in 0..count{
  assert!(b.len()-p>=10,"truncated frame {i} offset {p}");
  let len=u32::from_le_bytes(b[p..p+4].try_into().unwrap())as usize;p+=4;
  assert!(len>=9&&len<=b.len()-p,"bad extent frame {i} offset {p}: {len}");
  let n=usize::from(u16::from_le_bytes(b[p..p+2].try_into().unwrap()));
  let k=u32::from_le_bytes(b[p+2..p+6].try_into().unwrap())as usize;
  assert!((1..=79).contains(&n)&&k>0&&len==6+3*k,"bad frame {i} at {p}: n={n} clauses={k} extent={len}");
  let c:Cnf=b[p+6..p+len].chunks_exact(3).map(|w|[w[0]as i8,w[1]as i8,w[2]as i8]).collect();p+=len;
  assert!(c.iter().all(|r|r.iter().all(|x|x.unsigned_abs()>0&&usize::from(x.unsigned_abs())<=n)&&mask(*r).count_ones()==3),"invalid clause frame {i}");assert_eq!(norm(c.clone()),c);out.push(Flat{n,c});
 }assert_eq!(p,b.len());out
}
fn decode(b:&[u8])->Vec<Flat>{decode_count(b,112)}
type Outcome=(Option<Global>,usize,usize);
fn bench<F:FnMut()->Vec<Outcome>>(mut f:F)->(u128,Vec<Outcome>){let mut t=[0;5];let mut o=Vec::new();for x in &mut t{let s=Instant::now();o=std::hint::black_box(f());*x=s.elapsed().as_nanos();}t.sort_unstable();(t[2],o)}
fn main()->io::Result<()>{
 let a:Vec<_>=std::env::args().collect();assert_eq!(a.len(),5);let raw=fs::read(&a[2])?;assert_eq!(raw.len(),399);let bank=bank(&raw);
 if a[1]=="generate"{let (fs,t)=fresh(&bank);let wire=encode(&fs);let restored=decode(&wire);assert!(fs.iter().zip(&restored).all(|(a,b)|a.n==b.n&&a.c==b.c));println!("CIPC84_FRAME|records={}|bytes={}|roundtrip=1",fs.len(),wire.len());fs::write(&a[3],wire)?;return fs::write(&a[4],t.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>());}
 assert_eq!(a[1],"play");let fs=decode(&fs::read(&a[3])?);let expected=fs::read(&a[4])?;assert_eq!(expected.len(),16*fs.len());
 let m=masks();let start=Instant::now();let index=bank.iter().enumerate().map(|(i,r)|(address(&r.cnf).unwrap().0,i)).collect::<BTreeMap<_,_>>();assert_eq!(index.len(),9);
 for r in &bank{assert_eq!(cold(&r.cnf,&m),r.answer);verify(&r.cnf,r.answer,scalar(&r.cnf));}
 let setup=start.elapsed().as_nanos();
 let (cold_ns,c)=bench(||fs.iter().map(|f|solve(f,&bank,&index,&m,false)).collect());
 let (warm_ns,w)=bench(||fs.iter().map(|f|solve(f,&bank,&index,&m,true)).collect());
 let mut solved=0;let mut held=0;let mut discovered=0;let mut blocks=0;let mut hits=0;let mut sat_n=0;let mut controls=0;
 for (i,f) in fs.iter().enumerate(){let truth=u128::from_le_bytes(expected[i*16..i*16+16].try_into().unwrap());assert_eq!(c[i].0.map(|x|x.0),w[i].0.map(|x|x.0));assert_eq!(c[i].1,w[i].1);
  if let Some((n,x))=w[i].0{assert_eq!(n,truth);solved+=1;sat_n+=usize::from(n>0);for r in [c[i].0.unwrap(),(n,x)]{assert_eq!(r.0==0,r.1.is_none());if let Some(v)=r.1{assert!(valid(&f.c,v));}}}else{held+=1;}
  if w[i].1>0{discovered+=1;blocks+=w[i].1;hits+=w[i].2;}
  if i>=96{assert!(w[i].0.is_some());controls+=1;}
 }
 assert!(discovered>0&&hits>0);assert_eq!(controls,16);
 println!("CIPC84_ACCEPT|status=PASS|inputs=112|solved={solved}|held={held}|discovered={discovered}|blocks={blocks}|inherited_hits={hits}|sat={sat_n}|unsat={}|controls={controls}|bank_bytes=399|setup_ns={setup}|cold_flat_ns={cold_ns}|inherited_flat_ns={warm_ns}|scope=bounded_two_vertex_discovery|general_p_np=NOT_PROVED",solved-sat_n);
 Ok(())
}
