// CIPC91: exact conditional-dependency circuit, bounded modular diagnostic.
// No historical Omega/Brown operator is claimed. Parent prefix and cutset
// are unchanged except for a separate 32-bit cutset planning limit.
const P91:u64=2147483647;
const STORAGE91:u128=512*1024*1024;
fn residue91(a:&[u64])->u64{
    let mut r=0u128;for &x in a.iter().rev(){r=((r<<64)|u128::from(x))%u128::from(P91);}r as u64
}
fn mul91(a:u64,b:u64)->u64{(a*b)%P91}
enum Kind91{Input(usize),Sum{args:Vec<usize>,maps:Vec<Projection>}}
struct Node91{scope:Vec<usize>,dep:u64,work:u128,kind:Kind91}
struct Circuit91{nodes:Vec<Node91>,roots:Vec<usize>,cut_pos:Vec<Option<usize>>,gray:Vec<usize>,baseline:u128,reuse:u128,bytes:u128}
fn map91(vars:&[usize],scope:&[usize],v:usize)->Projection{
    let split=scope.len()/2;let mut low=Vec::new();let mut high=Vec::new();let mut bit=0;
    for(i,&u)in vars.iter().enumerate(){
        if u==v{bit=1<<i;}else{
            let j=scope.binary_search(&u).unwrap();
            if j<split{low.push((j,i));}else{high.push((j-split,i));}
        }
    }
    assert_ne!(bit,0);
    let table=|n:usize,m:&[(usize,usize)]|->Vec<usize>{(0..1usize<<n).map(|x|m.iter().fold(0,|r,&(a,b)|r|(((x>>a)&1)<<b))).collect()};
    Projection{lo:table(split,&low),hi:table(scope.len()-split,&high),bit}
}
fn place91(i:usize,nodes:&[Node91],pos:&[usize],b:&mut[Vec<usize>],roots:&mut Vec<usize>){
    if nodes[i].scope.is_empty(){roots.push(i);}else{
        let k=nodes[i].scope.iter().map(|&v|pos[v]).min().unwrap();assert!(k<b.len());b[k].push(i);
    }
}
fn circuit91(c:&Core89,p:&Plan89)->Res<Circuit91>{
    assert!(p.cut.len()<=32);
    let mut cut_pos=vec![None;c.n];for(i,&v)in p.cut.iter().enumerate(){cut_pos[v]=Some(i);}
    let mut pos=vec![usize::MAX;c.n];for(i,&v)in p.order.vars.iter().enumerate(){pos[v]=i;}
    let mut nodes=Vec::new();let mut roots=Vec::new();let mut b:Vec<Vec<usize>>=(0..p.order.vars.len()).map(|_|Vec::new()).collect();
    for(i,f)in c.factors.iter().enumerate(){
        let scope:Vec<_>=f.vars.iter().copied().filter(|&v|cut_pos[v].is_none()).collect();
        let dep=f.vars.iter().filter_map(|&v|cut_pos[v]).fold(0u64,|a,j|a|(1u64<<j));
        let work=1u128<<scope.len();
        let id=nodes.len();nodes.push(Node91{scope,dep,work,kind:Kind91::Input(i)});
        place91(id,&nodes,&pos,&mut b,&mut roots);
    }
    for(i,&v)in p.order.vars.iter().enumerate(){
        let args=std::mem::take(&mut b[i]);
        let mut scope:Vec<_>=args.iter().flat_map(|&j|nodes[j].scope.iter().copied()).filter(|&u|u!=v).collect();
        scope.sort_unstable();scope.dedup();
        if scope.len()>22{return Err(refusal("circuit_width"));}
        let dep=args.iter().fold(0,|d,&j|d|nodes[j].dep);
        let work=(1u128<<scope.len())*(2*args.len() as u128+1);
        let maps=args.iter().map(|&j|map91(&nodes[j].scope,&scope,v)).collect();
        let id=nodes.len();nodes.push(Node91{scope,dep,work,kind:Kind91::Sum{args,maps}});
        place91(id,&nodes,&pos,&mut b,&mut roots);
    }
    // Every node is used once by another bucket or the final product.
    let mut uses=vec![0;nodes.len()];for node in &nodes{if let Kind91::Sum{args,..}=&node.kind{for &i in args{uses[i]+=1;}}}
    for &i in &roots{uses[i]+=1;}assert!(uses.iter().all(|&u|u==1));
    let bytes=nodes.iter().map(|n|8u128<<n.scope.len()).sum::<u128>();
    if bytes>STORAGE91{return Err(refusal("circuit_table_storage_cap"));}
    let k=p.cut.len();let mut gray:Vec<_>=(0..k).collect();
    // Reflected binary Gray order flips position j exactly 2^(k-1-j)
    // times. Put inexpensive dependency bits in the fastest positions.
    let weight=|j:usize|nodes.iter().filter(|n|n.dep&(1<<j)!=0).map(|n|n.work).sum::<u128>();
    gray.sort_by_key(|&j|(weight(j),j));
    let slices=1u128<<k;let root_work=roots.len()as u128+1;
    let baseline=slices*(nodes.iter().map(|n|n.work).sum::<u128>()+root_work);
    let reuse=slices*root_work+nodes.iter().map(|n|{
        let misses=1+gray.iter().enumerate().filter(|&(_,&j)|n.dep&(1<<j)!=0).map(|(i,_)|1u128<<(k-1-i)).sum::<u128>();
        n.work*misses
    }).sum::<u128>();
    assert!(reuse<=baseline);
    Ok(Circuit91{nodes,roots,cut_pos,gray,baseline,reuse,bytes})
}
fn assignment91(i:u64,gray:&[usize])->u64{
    let g=i^(i>>1);
    gray.iter().enumerate().fold(0,|a,(j,&v)|a|(((g>>j)&1)<<v))
}
fn input91(f:&Factor,scope:&[usize],cut_pos:&[Option<usize>],a:u64)->Vec<u64>{
    let mut fixed=0;let mut axes=Vec::new();
    for(i,&v)in f.vars.iter().enumerate(){
        if let Some(j)=cut_pos[v]{fixed|=(((a>>j)&1)as usize)<<i;}else{axes.push(i);}
    }
    (0..1usize<<scope.len()).map(|y|{
        let x=axes.iter().enumerate().fold(fixed,|x,(j,&i)|x|(((y>>j)&1)<<i));
        residue91(f.get(x))
    }).collect()
}
fn contract91(scope:&[usize],args:&[usize],maps:&[Projection],slots:&[Option<Vec<u64>>])->Vec<u64>{
    if args.is_empty(){assert!(scope.is_empty());return vec![2];}
    let split=scope.len()/2;let mask=(1usize<<split)-1;let mut d=vec![0;1usize<<scope.len()];
    let ins:Vec<_>=args.iter().map(|&i|slots[i].as_ref().unwrap()).collect();
    for(y,x)in d.iter_mut().enumerate(){
        let(mut lo,mut hi)=(1,1);
        for(f,m)in ins.iter().zip(maps){
            let i=m.lo[y&mask]|m.hi[y>>split];
            lo=mul91(lo,f[i]);hi=mul91(hi,f[i|m.bit]);
        }
        *x=(lo+hi)%P91;
    }d
}
#[derive(Debug)]
struct Run91{values:Vec<(u64,u64)>,work:u128,hits:u128,misses:u128,ns:u128}
fn run_circuit91(c:&Core89,q:&Circuit91,limit:u64,reuse:bool)->Run91{
    let start=Instant::now();let mut slots:Vec<Option<Vec<u64>>>=q.nodes.iter().map(|_|None).collect();
    let mut keys=vec![0u64;q.nodes.len()];let mut work=0;let mut hits=0;let mut misses=0;let mut values=Vec::new();
    for step in 0..limit{
        let a=assignment91(step,&q.gray);
        for(i,n)in q.nodes.iter().enumerate(){
            let key=a&n.dep;
            if reuse&&slots[i].is_some()&&key==keys[i]{hits+=1;continue;}
            let d=match &n.kind{
                Kind91::Input(j)=>input91(&c.factors[*j],&n.scope,&q.cut_pos,a),
                Kind91::Sum{args,maps}=>contract91(&n.scope,args,maps,&slots)
            };
            assert_eq!(d.len(),1usize<<n.scope.len());slots[i]=Some(d);keys[i]=key;work+=n.work;misses+=1;
        }
        let mut z=residue91(&c.scale);
        for &i in &q.roots{let d=slots[i].as_ref().unwrap();assert_eq!(d.len(),1);z=mul91(z,d[0]);}
        work+=q.roots.len()as u128+1;values.push((a,z));
    }
    Run91{values,work,hits,misses,ns:start.elapsed().as_nanos()}
}
fn run91()->Res<()>{
    let a:Vec<_>=std::env::args().collect();
    if a.len()!=4{return Err(refusal("usage: dependency FILE TARGET_WIDTH MAX_SLICES"));}
    let target=a[2].parse::<usize>().map_err(|_|refusal("target"))?;
    let max=a[3].parse::<u64>().map_err(|_|refusal("slices"))?;
    if target>22||max>4096{return Err(refusal("limits"));}
    let start=Instant::now();let(n,clauses)=parse(&fs::read_to_string(&a[1]).map_err(|_|refusal("read"))?)?;
    let c=prefix89(n,clauses)?;let p=choose89(&c,target)?;let q=circuit91(&c,&p)?;
    let total=1u64<<p.cut.len();let limit=max.min(total);
    println!("CIPC91_PLAN|n={n}|core={}|prefix={}|original_width={}|slice_width={}|cut={}|slices={total}|nodes={}|all_cold_work={}|all_cached_work={}|retained_table_bytes={}|plan_ns={}|gray_bits={:?}",c.n,c.prefix,p.original_width,p.order.width,p.cut.len(),q.nodes.len(),q.baseline,q.reuse,q.bytes,start.elapsed().as_nanos(),q.gray);
    if limit==0{return Ok(());}
    let cold=run_circuit91(&c,&q,limit,false);let cached=run_circuit91(&c,&q,limit,true);
    assert_eq!(cold.values,cached.values);
    assert!(cached.work<=cold.work);
    let start_check=Instant::now();
    let exact=slice89(&c,&p,cold.values[0].0 as usize)?.0;
    assert_eq!(residue91(&exact),cold.values[0].1);
    println!("CIPC91_FIRST_SLICE_CHECK|id={}|status=EXACT_INTEGER_MOD_MATCH|check_ns={}",cold.values[0].0,start_check.elapsed().as_nanos());
    if limit==total{assert_eq!(cold.work,q.baseline);assert_eq!(cached.work,q.reuse);}
    let sum=cold.values.iter().fold(0,|a,&(_,z)|(a+z)%P91);
    println!("CIPC91_TRIAL|slices={limit}/{total}|prime={P91}|sum_mod={sum}|cold_work={}|cached_work={}|cold_ns={}|cached_ns={}|hits={}|misses={}|status=EXACT_MATCH",cold.work,cached.work,cold.ns,cached.ns,cached.hits,cached.misses);
    for(a,z)in cold.values{println!("CIPC91_SLICE|id={a}|residue={z}");}
    Ok(())
}
fn main(){if let Err(e)=run91(){println!("c s REFUSED {e}");std::process::exit(3);}}
#[cfg(test)]
mod tests91{
    use super::*;
    #[test]fn random_against_exact(){
        let mut seed=910043046721u64;
        for n in 1..=10{for _ in 0..20{
            let mut clauses=Vec::new();for _ in 0..18{let mut q=Vec::new();for _ in 0..3{
                seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);let v=((seed>>32)%n as u64+1)as i32;
                q.push(if seed>>63==0{v}else{-v});
            }clauses.push(q);}
            let exact=solve(n,clauses.clone(),false).unwrap().0;let c=prefix89(n,clauses).unwrap();let p=choose89(&c,2).unwrap();let q=circuit91(&c,&p).unwrap();
            let r=run_circuit91(&c,&q,1<<p.cut.len(),true);
            assert_eq!(r.values.iter().fold(0,|a,&(_,z)|(a+z)%P91),residue91(&exact));assert_eq!(r.work,q.reuse);
        }}
    }
    #[test]fn forced_dependency_and_gray(){
        let c=Core89{n:5,prefix:0,scale:vec![1],factors:vec![
            Factor::new(vec![0,2],vec![1,2,3,4],1),Factor::new(vec![1,3],vec![5,6,7,8],1),Factor::new(vec![3,4],vec![1,2,4,8],1)]};
        let p=Plan89{cut:vec![0,1],order:Order89{vars:vec![2,3,4],width:1,work:5},original_width:1};
        let q=circuit91(&c,&p).unwrap();let r=run_circuit91(&c,&q,4,true);
        assert!(r.hits>0&&q.reuse<q.baseline);assert_eq!(r.work,q.reuse);
        let mut seen=BTreeSet::new();for(a,z)in r.values{assert!(seen.insert(a));assert_eq!(z,residue91(&slice89(&c,&p,a as usize).unwrap().0));}
        assert_eq!(seen.len(),4);
    }
    #[test]fn high_limb_mod(){
        assert_eq!(residue91(&pow2(310)),1); // 2^31 == 1 mod P91.
        assert_eq!(mul91(P91-1,P91-1),1);
    }
}
