// CIPC83: appended to the authenticated CIPC82 native source before its main.
// New composition experiment. Supplied separators, signed embeddings; no hidden
// target answer table. Native count arithmetic is exact u128.
#[derive(Clone,Copy,Debug)]
struct Edge{module:u8,a:u8,b:u8,flags:u8,permutation:u16}
#[derive(Clone,Debug)]
struct Network{vertices:u8,edges:Vec<Edge>}
type Global=(u128,Option<u128>);
const SIZES:[usize;6]=[2,3,4,6,9,12];
fn idx(w:u8)->usize{usize::from(2*(w&1)+((w>>1)&1))}
fn boundary(w:u8,f:u8)->u8{
    let b=(w&3)^(f&3);
    if f&4!=0{((b&1)<<1)|((b&2)>>1)}else{b}
}
fn local_cnf(m:&Module,e:Edge)->Cnf{
    let p=unrank(usize::from(e.permutation));
    let c=image(&m.cnf,p);
    norm(c.iter().map(|cl|cl.map(|l|{
        let u=l.unsigned_abs();let mut neg=l<0;let mut v=u;
        if u<=2{neg^=e.flags&(1<<(u-1))!=0;if e.flags&4!=0{v=3-u;}}
        if neg{-(v as i8)}else{v as i8}
    })).collect())
}
fn inherited(m:&Module,e:Edge)->Answer{
    let p=unrank(usize::from(e.permutation));
    let mut a=([0u8;4],[None;4]);
    for j in 0..4{
        let w=((j>>1)|((j&1)<<1))as u8;
        let dest=idx(boundary(w,e.flags));
        a.0[dest]=m.answer.0[j];
        a.1[dest]=m.answer.1[j].map(|v|(mapped(v,p)&!3)|boundary(v,e.flags));
    }a
}
fn embed(cl:Clause,e:Edge,v:usize,j:usize)->Clause{
    cl.map(|l|{let x=l.unsigned_abs();let q=match x{1=>usize::from(e.a)+1,2=>usize::from(e.b)+1,_=>v+6*j+usize::from(x)-2};if l<0{-(q as i8)}else{q as i8}})
}
fn flat(n:&Network,locals:&[Cnf])->Cnf{
    norm(n.edges.iter().zip(locals).enumerate().flat_map(|(j,(&e,c))|c.iter().map(move |&cl|embed(cl,e,usize::from(n.vertices),j))).collect())
}
fn valid(c:&Cnf,w:u128)->bool{c.iter().all(|cl|cl.iter().any(|&l|((w>>(l.unsigned_abs()-1))&1==1)==(l>0)))}
fn compose(n:&Network,t:&[Answer])->Global{
    assert_eq!(n.edges.len(),t.len());
    let v=usize::from(n.vertices);let mut sum=0u128;let mut witness=None;
    for state in 0..1u128<<v{
        let mut ways=1u128;let mut w=state;
        for(j,(&e,a))in n.edges.iter().zip(t).enumerate(){
            let k=(((state>>e.a)&1)*2+((state>>e.b)&1))as usize;
            ways=ways.checked_mul(u128::from(a.0[k])).unwrap();
            if ways==0{break;}
            let local=a.1[k].expect("positive local count");
            assert_eq!(idx(local),k);
            w|=u128::from(local>>2)<<(v+6*j);
        }
        sum=sum.checked_add(ways).unwrap();
        if ways!=0&&witness.is_none(){witness=Some(w);}
    }(sum,witness)
}
// Independent count contraction: eliminate one endpoint variable at a time
// from a list of explicit factors, using a distinct min-incidence order.
#[derive(Clone)]
struct Factor{scope:u8,table:Vec<u128>}
fn select_bits(x:usize,scope:u8)->usize{
    let mut q=0;let mut k=0;for i in 0..8{if scope&(1<<i)!=0{q|=((x>>i)&1)<<k;k+=1;}}q
}
fn scatter(x:usize,scope:u8)->usize{
    let mut q=0;let mut k=0;for i in 0..8{if scope&(1<<i)!=0{q|=((x>>k)&1)<<i;k+=1;}}q
}
fn eliminate(n:&Network,tab:&[Answer])->u128{
    let mut f=Vec::new();
    for (&e,t) in n.edges.iter().zip(tab){
        let scope=(1<<e.a)|(1<<e.b);
        let table=(0..4).map(|i|{let w=scatter(i,scope);u128::from(t.0[2*((w>>e.a)&1)+((w>>e.b)&1)])}).collect();
        f.push(Factor{scope,table});
    }
    let mut pending=(1u8<<n.vertices)-1;
    while pending!=0{
        let x=(0..n.vertices).filter(|&i|pending&(1<<i)!=0).min_by_key(|&i|{
            let mask=1<<i;f.iter().filter(|z|z.scope&mask!=0).fold(0u8,|a,z|a|z.scope).count_ones()
        }).unwrap();
        let bit=1<<x;pending^=bit;
        let (hit,rest):(Vec<_>,Vec<_>)=f.into_iter().partition(|z|z.scope&bit!=0);
        let scope=hit.iter().fold(0u8,|a,z|a|z.scope)&!bit;
        let table=(0..1usize<<scope.count_ones()).map(|i|{
            let w=scatter(i,scope);
            [w,w|usize::from(bit)].into_iter().map(|s|hit.iter().map(|z|z.table[select_bits(s,z.scope)]).try_fold(1u128,u128::checked_mul).unwrap()).try_fold(0u128,u128::checked_add).unwrap()
        }).collect();
        f=rest;f.push(Factor{scope,table});
    }
    f.iter().map(|z|{assert_eq!(z.scope,0);z.table[0]}).try_fold(1u128,u128::checked_mul).unwrap()
}
fn audit_local(c:&Cnf)->Answer{
    let mut a=([0u8;4],[None;4]);
    for w in 0u8..=255{if sat(c,w){let k=idx(w);a.0[k]+=1;if a.1[k].is_none(){a.1[k]=Some(w);}}}a
}
fn rng(s:&mut u64)->u64{*s=s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);*s>>32}
fn make()->Vec<Network>{
    let mut s=830043046721u64;let mut out=Vec::new();
    for k in SIZES{for trial in 0..16{
        let v=(k+1).min(7).min(if trial%2==0{k+1}else{k.max(3)});
        let mut edges=Vec::new();
        for j in 0..k{
            let(a,b)=if j<v-1{(if trial%3==0{0}else{j},j+1)}else{
                let a=(rng(&mut s)as usize)%v;let b=(a+1+(rng(&mut s)as usize)%(v-1))%v;(a,b)
            };
            edges.push(Edge{module:(rng(&mut s)%9)as u8,a:a as u8,b:b as u8,flags:(rng(&mut s)%8)as u8,permutation:(rng(&mut s)%720)as u16});
        }out.push(Network{vertices:v as u8,edges});
    }}out
}
fn encode_networks(ns:&[Network])->Vec<u8>{
    let mut b=b"PNC83001".to_vec();b.extend((ns.len()as u16).to_le_bytes());
    for n in ns{b.extend([n.vertices,n.edges.len()as u8]);for e in &n.edges{b.extend([e.module,e.a,e.b,e.flags]);b.extend(e.permutation.to_le_bytes());}}b
}
fn decode_networks(b:&[u8])->Vec<Network>{
    assert_eq!(&b[..8],b"PNC83001");let count=u16::from_le_bytes(b[8..10].try_into().unwrap());assert_eq!(count,96);let mut p=10;let mut out=Vec::new();
    for _ in 0..count{
        let v=b[p];let k=usize::from(b[p+1]);p+=2;assert!((2..=7).contains(&v)&&SIZES.contains(&k));let mut edges=Vec::new();
        for _ in 0..k{let e=Edge{module:b[p],a:b[p+1],b:b[p+2],flags:b[p+3],permutation:u16::from_le_bytes(b[p+4..p+6].try_into().unwrap())};p+=6;
            assert!(e.module<9&&e.a<v&&e.b<v&&e.a!=e.b&&e.flags<8&&e.permutation<720);edges.push(e);}
        let mut seen=1u8;for _ in 0..v{for e in &edges{let mask=(1<<e.a)|(1<<e.b);if seen&mask!=0{seen|=mask;}}}
        assert_eq!(seen,(1<<v)-1);out.push(Network{vertices:v,edges});
    }assert_eq!(p,b.len());out
}
fn timings<F:FnMut()->Vec<Global>>(mut f:F)->(u128,Vec<Global>){
    let mut times=[0u128;5];let mut a=Vec::new();for t in &mut times{let now=Instant::now();a=std::hint::black_box(f());*t=now.elapsed().as_nanos();}times.sort_unstable();(times[2],a)
}
fn main()->io::Result<()>{
    let a:Vec<String>=std::env::args().collect();
    if a.len()==3&&a[1]=="generate"{return fs::write(&a[2],encode_networks(&make()));}
    assert_eq!(a.len(),4);assert_eq!(a[1],"play");
    let b=fs::read(&a[2])?;assert_eq!(b.len(),399);
    let start=Instant::now();let bank=bank(&b);let masks=masks();
    for m in &bank{assert_eq!(cold(&m.cnf,&masks),m.answer);verify(&m.cnf,m.answer,scalar(&m.cnf));}
    let ns=decode_networks(&fs::read(&a[3])?);let build_ns=start.elapsed().as_nanos();
    let locals:Vec<Vec<Cnf>>=ns.iter().map(|n|n.edges.iter().map(|&e|local_cnf(&bank[usize::from(e.module)],e)).collect()).collect();
    let full:Vec<Cnf>=ns.iter().zip(&locals).map(|(n,c)|flat(n,c)).collect();
    let(warm_ns,warm)=timings(||ns.iter().map(|n|{let t:Vec<_>=n.edges.iter().map(|&e|inherited(&bank[usize::from(e.module)],e)).collect();compose(n,&t)}).collect());
    let(cold_ns,cold_results)=timings(||ns.iter().zip(&locals).map(|(n,c)|{let t:Vec<_>=c.iter().map(|cl|cold(cl,&masks)).collect();compose(n,&t)}).collect());
    let mut audit_assignments=0;let mut checks=0;let mut full_checks=0;let mut positive=0;let mut clauses=0;let mut max_vars=0;let mut occurrences=0;
    let start=Instant::now();
    for(i,n)in ns.iter().enumerate(){
        let mut t=Vec::new();occurrences+=n.edges.len();let nv=usize::from(n.vertices)+6*n.edges.len();max_vars=max_vars.max(nv);clauses+=full[i].len();
        for (&e,c)in n.edges.iter().zip(&locals[i]){
            let a=audit_local(c);let q=inherited(&bank[usize::from(e.module)],e);
            assert_eq!(a.0,q.0);verify(c,q,a.0);audit_assignments+=256;checks+=4;t.push(a);
        }
        let expected=eliminate(n,&t);
        for r in [warm[i],cold_results[i]]{assert_eq!(r.0,expected);assert_eq!(r.0==0,r.1.is_none());if let Some(w)=r.1{assert!(valid(&full[i],w));}}
        if expected>0{positive+=1;}
        if n.edges.len()==2{let direct=(0..1u128<<nv).filter(|&w|valid(&full[i],w)).count()as u128;assert_eq!(direct,expected);full_checks+=1;}
    }
    let audit_ns=start.elapsed().as_nanos();
    println!("CIPC83_ACCEPT|status=PASS|networks={}|modules={occurrences}|clauses={clauses}|max_vars={max_vars}|sat={positive}|unsat={}|boundary_checks={checks}|local_scalar_assignments={audit_assignments}|global_exhaustive={full_checks}|bank_bytes=399|build_ns={build_ns}|cold_separator_ns={cold_ns}|inherited_address_ns={warm_ns}|audit_ns={audit_ns}|scope=supplied_separators|general_p_np=NOT_PROVED",ns.len(),ns.len()-positive);
    Ok(())
}
