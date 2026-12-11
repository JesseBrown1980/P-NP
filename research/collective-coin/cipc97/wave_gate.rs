// CIPC97: exact incremental Gray enumeration vs CIPC89 elimination.
// Appended to authenticated player.rs, diagram.rs, cutset.rs before their mains.
fn scale97(a:&mut Vec<u64>,b:u64,limbs:&mut u128){
    assert!(b>0);
    let mut carry=0u128;
    for x in a.iter_mut(){let z=u128::from(*x)*u128::from(b)+carry;*x=z as u64;carry=z>>64;*limbs+=1;}
    if carry!=0{a.push(carry as u64);}
}
fn divide97(a:&mut Vec<u64>,b:u64,limbs:&mut u128){
    assert!(b>0);let mut rem=0u128;
    for x in a.iter_mut().rev(){let z=(rem<<64)|u128::from(*x);*x=(z/u128::from(b))as u64;rem=z%u128::from(b);*limbs+=1;}
    assert_eq!(rem,0);a.truncate(trimmed(a).len().max(1));
}
fn reads97(c:&Core89,seq:&[usize],fixed:u128)->(u128,u128){
    let mut active:Vec<u128>=c.factors.iter().map(|f|f.vars.iter().fold(0u128,|a,&v|a|(1u128<<v))&!fixed).filter(|&s|s!=0).collect();
    let(mut entries,mut reads)=(0,0);
    for &v in seq{
        let bit=1u128<<v;let(mut scope,mut fanin)=(0u128,0u128);
        active.retain(|&s|{if s&bit!=0{scope|=s;fanin+=1;false}else{true}});
        scope&=!bit;let size=1u128<<scope.count_ones();entries+=size;reads+=2*fanin*size;
        if scope!=0{active.push(scope);}
    }assert!(active.is_empty());(entries,reads)
}
fn eval97(c:&Core89,p:&Plan89,id:usize)->(Vec<u64>,u128,u128){
    let mut fixed=vec![None;c.n];for(i,&v)in p.cut.iter().enumerate(){fixed[v]=Some(id>>i&1!=0);}
    let factors:Vec<_>=c.factors.iter().map(|f|restrict89(f,&fixed)).collect();
    assert!(factors.iter().all(|f|f.stride==1));
    let mut incidence=vec![Vec::new();c.n];
    for(i,f)in factors.iter().enumerate(){for(j,&v)in f.vars.iter().enumerate(){incidence[v].push((i,1usize<<j));}}
    let mut order=p.order.vars.clone();order.sort_by_key(|&v|(incidence[v].len(),v));
    assert!(order.len()<=14);
    let mut index=vec![0;factors.len()];let mut previous:Vec<_>=factors.iter().map(|f|f.get(0)[0]).collect();let mut product=vec![1];let mut zeros=0usize;let mut limbs=0u128;let mut reads=factors.len()as u128;
    for &x in &previous{if x==0{zeros+=1;}else if x!=1{scale97(&mut product,x,&mut limbs);}}
    let mut total=vec![0];
    for step in 0..1usize<<order.len(){
        if step!=0{
            let v=order[step.trailing_zeros()as usize];
            for &(i,b) in &incidence[v]{
                let old=previous[i];index[i]^=b;let new=factors[i].get(index[i])[0];previous[i]=new;reads+=1;
                if old==new{continue;}
                if old==0{zeros-=1;}else if old!=1{divide97(&mut product,old,&mut limbs);}
                if new==0{zeros+=1;}else if new!=1{scale97(&mut product,new,&mut limbs);}
            }
        }
        if zeros==0{total=sum89(&total,&product);}
    }
    let predicted=factors.len()as u128+order.iter().enumerate().map(|(j,&v)|(incidence[v].len()as u128)<<(order.len()-1-j)).sum::<u128>();
    assert_eq!(reads,predicted);(multiply(&total,&c.scale),reads,limbs)
}
fn run97()->Res<()>{
    let args:Vec<_>=std::env::args().collect();assert_eq!(args.len(),3);
    let start=Instant::now();let raw=fs::read_to_string(&args[1]).unwrap();let mut t=raw.split_whitespace();
    let n:usize=t.next().unwrap().parse().unwrap();let m:usize=t.next().unwrap().parse().unwrap();let free:usize=t.next().unwrap().parse().unwrap();assert!(n<=56);
    let seq:Vec<usize>=(0..n).map(|_|t.next().unwrap().parse().unwrap()).collect();
    assert_eq!(seq.iter().copied().collect::<BTreeSet<_>>(),(0..n).collect());
    let mut factors=Vec::new();
    for _ in 0..m{let a:usize=t.next().unwrap().parse().unwrap();assert!(a<=2);let vars:Vec<usize>=(0..a).map(|_|t.next().unwrap().parse().unwrap()).collect();
        assert!(vars.windows(2).all(|x|x[0]<x[1])&&vars.iter().all(|&v|v<n));
        let data:Vec<u64>=(0..1<<a).map(|_|t.next().unwrap().parse().unwrap()).collect();factors.push(Factor::new(vars,data,1));}
    assert!(t.next().is_none());let c=Core89{factors,scale:pow2(free),n,prefix:0};
    let g=graph89(n,&c.factors);
    let mut degrees=vec![0u128;n];for f in &c.factors{for &v in &f.vars{degrees[v]+=1;}}
    let mut sorted:Vec<_>=(0..n).collect();sorted.sort_by_key(|&v|(degrees[v],v));
    let full_reads=m as u128+sorted.iter().enumerate().map(|(j,&v)|degrees[v]<<(n-1-j)).sum::<u128>();
    let (entries,reads)=reads97(&c,&seq,0);
    println!("CIPC97_PLAN|n={n}|factors={m}|full_gray_reads={full_reads}|ve_entries={entries}|ve_operand_reads={reads}|full_assignments={}|plan_ns={}",1u64<<n,start.elapsed().as_nanos());
    let live=if n<=14{n}else{12};
    let cut:Vec<_>=sorted[live..].to_vec();let mask=cut.iter().fold(0u128,|s,&v|s|(1u128<<v));
    let p=Plan89{cut,order:best89(&g,mask),original_width:0};
    let ids=if p.cut.is_empty(){vec![0]}else{vec![0,(1usize<<p.cut.len())-1,((1usize<<p.cut.len())-1)/3]};
    let mut sum=vec![0];
    for id in ids{
        let t=Instant::now();let (a,updates,limbs)=eval97(&c,&p,id);let gray_ns=t.elapsed().as_nanos();
        let t=Instant::now();let (b,peak)=slice89(&c,&p,id)?;let ve_ns=t.elapsed().as_nanos();
        assert_eq!(a,b);let (ve_entries,ve_reads)=reads97(&c,&p.order.vars,mask);
        sum=sum89(&sum,&a);
        println!("CIPC97_CUBE|id={id}|live={live}|assignments={}|gray_reads={updates}|gray_mul_div_limbs={limbs}|ve_entries={ve_entries}|ve_operand_reads={ve_reads}|gray_ns={gray_ns}|ve_ns={ve_ns}|ve_peak_bytes={peak}|count={}|status=EXACT_MATCH",1u64<<live,decimal(&a));
    }
    if p.cut.is_empty(){assert_eq!(decimal(&sum),args[2]);println!("CIPC97_FULL|count={}|status=EXACT_MATCH",decimal(&sum));}
    else{println!("CIPC97_FULL|status=HOLD_WORK_CAP|full_count_not_computed=1");}
    Ok(())
}
fn main(){if let Err(e)=run97(){eprintln!("{e}");std::process::exit(3);}}
#[cfg(test)]
mod tests97{
    use super::*;
    #[test]fn zero_and_large_exact(){
        let c=Core89{n:4,prefix:0,scale:pow2(100),factors:vec![Factor::new(vec![0,1],vec![0,2,3,4],1),Factor::new(vec![1,2],vec![5,0,7,11],1),Factor::new(vec![2,3],vec![13,17,19,23],1)]};
        let p=Plan89{cut:vec![],order:best89(&graph89(c.n,&c.factors),0),original_width:1};
        assert_eq!(eval97(&c,&p,0).0,slice89(&c,&p,0).unwrap().0);
        let mut a=pow2(1200);let original=a.clone();let mut l=0;scale97(&mut a,63,&mut l);divide97(&mut a,63,&mut l);assert_eq!(a,original);
    }
}
