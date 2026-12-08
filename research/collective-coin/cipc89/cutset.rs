// CIPC89 bounded exact cutset conditioning of the flat CNF's residual core.
// Append to authenticated CIPC86 arithmetic before fn run(), and CIPC87 planner
// before fn run87(). Conventional exact partitioning; not a historical Omega port.
const CORE_CAP:usize=128;
const TARGET89:usize=22;
const CUT_CAP:usize=12;
struct Core89{factors:Vec<Factor>,scale:Vec<u64>,n:usize,prefix:usize}
fn prefix89(n:usize,c:Vec<Vec<i32>>)->Res<Core89>{
    let(f,_)=initial(n,c.clone())?;
    if f.iter().any(Factor::zero){return Ok(Core89{factors:Vec::new(),scale:vec![0],n:0,prefix:n});}
    let(o,_)=plan87(n,&c)?;
    let mut pos=vec![0;n];for(i,&v)in o.iter().enumerate(){pos[v]=i;}
    let mut b:Vec<Vec<Factor>>=(0..n).map(|_|Vec::new()).collect();let mut g=vec![1];
    for t in f{place(t,&mut b,&pos,&mut g);}
    let mut stop=n;
    for(i,&v)in o.iter().enumerate(){
        let scope:BTreeSet<_>=b[i].iter().flat_map(|f|f.vars.iter().copied()).filter(|&u|u!=v).collect();
        if scope.len()>8{stop=i;break;}
        let fs=std::mem::take(&mut b[i]);
        if fs.is_empty(){g=multiply(&g,&[2]);continue;}
        let t=contract(v,&fs)?;
        if t.zero(){return Ok(Core89{factors:Vec::new(),scale:vec![0],n:0,prefix:i+1});}
        place(t,&mut b,&pos,&mut g);
    }
    let nn=n-stop;if nn>CORE_CAP{return Err(refusal("residual_core_exceeds_128"));}
    let mut rem=o[stop..].to_vec();rem.sort_unstable();
    let mut f=Vec::new();
    for mut t in b.into_iter().flatten(){
        for v in &mut t.vars{*v=rem.binary_search(v).unwrap();}
        f.push(t);
    }
    Ok(Core89{factors:f,scale:g,n:nn,prefix:stop})
}
fn mask89(n:usize)->u128{if n==128{u128::MAX}else{(1u128<<n)-1}}
fn bits89(mut m:u128)->Vec<usize>{let mut v=Vec::new();while m!=0{v.push(m.trailing_zeros()as usize);m&=m-1;}v}
fn graph89(n:usize,f:&[Factor])->Vec<u128>{
    let mut g=vec![0;n];
    for t in f{let m=t.vars.iter().fold(0,|m,&v|m|(1u128<<v));for &v in &t.vars{g[v]|=m&!(1u128<<v);}}g
}
#[derive(Clone)]
struct Order89{vars:Vec<usize>,width:usize,work:u128}
fn order89(g:&[u128],cut:u128,style:usize)->Order89{
    let mut live=mask89(g.len())&!cut;let mut a=g.to_vec();
    for x in &mut a{*x&=live;}
    let mut o=Vec::new();let mut width=0;let mut work=0u128;
    while live!=0{
        let v=bits89(live).into_iter().min_by_key(|&v|{
            let d=a[v].count_ones();
            let fill=bits89(a[v]).iter().map(|&u|(a[v]&!a[u]&!(1u128<<u)).count_ones()).sum::<u32>()/2;
            match style{0=>(fill,d,v),1=>(d,fill,v),_=>(fill,d,g.len()-v)}
        }).unwrap();
        let m=a[v];let d=m.count_ones()as usize;width=width.max(d);
        work=work.saturating_add(1u128.checked_shl(d as u32).unwrap_or(u128::MAX));
        live&=!(1u128<<v);o.push(v);
        for u in bits89(m){a[u]=(a[u]|m)&live&!(1u128<<u);}
        a[v]=0;
    }Order89{vars:o,width,work}
}
fn best89(g:&[u128],cut:u128)->Order89{
    (0..3).map(|s|order89(g,cut,s)).min_by_key(|o|(o.width,o.work)).unwrap()
}
struct Plan89{cut:Vec<usize>,order:Order89,original_width:usize}
fn choose89(c:&Core89,target:usize)->Res<Plan89>{
    let g=graph89(c.n,&c.factors);let first=best89(&g,0);let original_width=first.width;
    let mut o=first;let mut cut=0u128;let mut selected=Vec::new();
    while o.width>target{
        if selected.len()>=CUT_CAP{return Err(refusal("cutset_exceeds_12"));}
        let (v,next)=bits89(mask89(c.n)&!cut).into_iter().map(|v|(v,best89(&g,cut|(1u128<<v))))
            .min_by_key(|(v,q)|(q.width,q.work,std::cmp::Reverse((g[*v]&!cut).count_ones()),*v)).unwrap();
        cut|=1u128<<v;selected.push(v);o=next;
    }
    Ok(Plan89{cut:selected,order:o,original_width})
}
fn restrict89(f:&Factor,fixed:&[Option<bool>])->Factor{
    let vars:Vec<_>=f.vars.iter().copied().filter(|&v|fixed[v].is_none()).collect();
    if vars.len()==f.vars.len(){return f.clone();}
    let mut base=0;let mut axes=Vec::new();
    for(i,&v)in f.vars.iter().enumerate(){
        match fixed[v]{Some(true)=>base|=1usize<<i,Some(false)=>{},None=>axes.push(i)}
    }
    let mut d=Vec::with_capacity((1usize<<vars.len())*f.stride);
    for y in 0..1usize<<vars.len(){
        let x=axes.iter().enumerate().fold(base,|a,(i,&j)|a|(((y>>i)&1)<<j));
        d.extend_from_slice(f.get(x));
    }Factor::new(vars,d,f.stride)
}
fn sum89(a:&[u64],b:&[u64])->Vec<u64>{
    let mut z=vec![0;a.len().max(b.len())+1];z[..a.len()].copy_from_slice(a);add(&mut z,b);
    z.truncate(trimmed(&z).len().max(1));z
}
fn slice89(c:&Core89,p:&Plan89,id:usize)->Res<(Vec<u64>,usize)>{
    assert!(id<(1usize<<p.cut.len()));
    let mut fixed=vec![None;c.n];
    for(i,&v)in p.cut.iter().enumerate(){fixed[v]=Some(id>>i&1!=0);}
    let mut pos=vec![usize::MAX;c.n];
    for(i,&v)in p.order.vars.iter().enumerate(){pos[v]=i;}
    let mut b:Vec<Vec<Factor>>=(0..p.order.vars.len()).map(|_|Vec::new()).collect();
    let mut g=vec![1];let mut peak=0;
    // All input factors are restricted before contraction; constants count once.
    for t in &c.factors{let f=restrict89(t,&fixed);if f.zero(){return Ok((vec![0],0));}place(f,&mut b,&pos,&mut g);}
    for(i,&v)in p.order.vars.iter().enumerate(){
        let f=std::mem::take(&mut b[i]);
        if f.is_empty(){g=multiply(&g,&[2]);continue;}
        let r=contract(v,&f)?;peak=peak.max(r.data.len()*8);
        if r.zero(){return Ok((vec![0],peak));}
        place(r,&mut b,&pos,&mut g);
    }
    Ok((multiply(&g,&c.scale),peak))
}
fn run89()->Res<()>{
    let a:Vec<_>=std::env::args().collect();
    if a.len()!=5{return Err(refusal("usage: cutset FILE SHARD SHARDS TARGET_WIDTH"));}
    let shard=a[2].parse::<usize>().map_err(|_|refusal("bad_shard"))?;
    let shards=a[3].parse::<usize>().map_err(|_|refusal("bad_shards"))?;
    let target=a[4].parse::<usize>().map_err(|_|refusal("bad_target"))?;
    if shards==0||shard>=shards||target>TARGET89{return Err(refusal("bad_parameters"));}
    let start=Instant::now();let s=fs::read_to_string(&a[1]).map_err(|_|refusal("read"))?;let(n,c)=parse(&s)?;
    let core=prefix89(n,c)?;let p=choose89(&core,target)?;let assignments=1usize<<p.cut.len();
    println!("CIPC89_PLAN|n={n}|prefix={}|core={}|factors={}|original_width={}|slice_width={}|cut={}|assignments={assignments}|work_per_slice={}|plan_ns={}|shard={shard}|shards={shards}|cut_ids={:?}|order={:?}",
        core.prefix,core.n,core.factors.len(),p.original_width,p.order.width,p.cut.len(),p.order.work,start.elapsed().as_nanos(),p.cut,p.order.vars);
    let mut total=vec![0];let mut completed=0;let mut peak=0;let mut elapsed=0u128;
    for id in (shard..assignments).step_by(shards){
        let t=Instant::now();let(q,mem)=slice89(&core,&p,id)?;let ns=t.elapsed().as_nanos();
        total=sum89(&total,&q);completed+=1;peak=peak.max(mem);elapsed+=ns;
        println!("CIPC89_SLICE|id={id}|count={}|peak_factor_bytes={mem}|elapsed_ns={ns}",decimal(&q));
    }
    println!("CIPC89_SHARD|shard={shard}|shards={shards}|assignments={assignments}|completed={completed}|count={}|peak_factor_bytes={peak}|slice_ns={elapsed}|wall_ns={}",decimal(&total),start.elapsed().as_nanos());
    if shards==1{println!("c s exact arb int {}",decimal(&total));}
    Ok(())
}
fn main(){if let Err(e)=run89(){println!("c s REFUSED {e}");std::process::exit(3);}}
#[cfg(test)]
mod tests89{
    use super::*;
    fn test_count(n:usize,c:Vec<Vec<i32>>,target:usize)->String{
        let f=prefix89(n,c).unwrap();let p=choose89(&f,target).unwrap();let mut t=vec![0];
        for i in 0..1usize<<p.cut.len(){t=sum89(&t,&slice89(&f,&p,i).unwrap().0);}
        decimal(&t)
    }
    #[test]fn exact_random_and_free(){
        let mut s=890043046721u64;
        for n in 1..=12{for _ in 0..12{
            let mut c=Vec::new();for _ in 0..20{let mut q=Vec::new();for _ in 0..3{s=s.wrapping_mul(6364136223846793005).wrapping_add(1);let v=((s>>32)%n as u64+1)as i32;q.push(if s>>63==0{v}else{-v});}c.push(q);}
            let truth=(0..1u64<<n).filter(|&w|c.iter().all(|q|q.iter().any(|&x|((w>>(x.unsigned_abs()-1))&1==1)==(x>0)))).count().to_string();
            assert_eq!(test_count(n,c,3),truth);
        }}
        assert_eq!(test_count(400,vec![],3),decimal(&pow2(400)));
        assert_eq!(test_count(12,vec![vec![]],3),"0");
    }
    #[test]fn force_cut_and_partition(){
        // Fully connected pair constraints (not generated from enrolled modules).
        let n=12;let c:Vec<_>=(1..=n).flat_map(|i|(i+1..=n).map(move|j|vec![-(i as i32),-(j as i32)])).collect();
        let f=prefix89(n,c.clone()).unwrap();assert_eq!(f.n,n);
        let p=choose89(&f,5).unwrap();assert_eq!(p.original_width,11);assert_eq!(p.cut.len(),6);
        assert_eq!(p.order.width,5);
        assert_eq!(test_count(n,c,5),"13");
        let mut seen=BTreeSet::new();let mut totals=vec![0];
        for shard in 0..7{for i in (shard..1usize<<p.cut.len()).step_by(7){assert!(seen.insert(i));totals=sum89(&totals,&slice89(&f,&p,i).unwrap().0);}}
        assert_eq!(seen.len(),64);assert_eq!(totals,vec![13]);
    }
    #[test]fn restriction_matches_full_table(){
        let f=Factor::new(vec![0,1,2],(0..8).collect(),1);
        let r=restrict89(&f,&[Some(true),None,Some(false)]);assert_eq!(r.vars,vec![1]);assert_eq!(r.data,vec![1,3]);
    }
}
