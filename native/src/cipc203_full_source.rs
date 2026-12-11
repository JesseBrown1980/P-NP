//! CIPC203 full source-backed 1,179-component native replay.
use crate::collective_boolean_dag::FunctionBank;
use crate::collective_color_rule::cnf_color;
use crate::sha256::hash_bytes;
use crate::ternary::Cnf;
use std::collections::{BTreeSet, VecDeque};
use std::path::Path;

const ARCHIVE_SHA: &str = "4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5";
const SOURCES: [(&str, usize, usize, usize, &str); 4] = [
    ("net_dense_w28_bank_r0",1216,4356,198,"82a0e1ae8a00ef5c4c4edeb83291fe7386d2fd9877adcc83cb8da69003527f89"),
    ("net_dense_w28_unseen_r1",1252,4789,204,"71e9763fc234d221e771f0127e40c8f800775ef8af93416006a9d855e2e60d1e"),
    ("net_dense_w28_unseen_r2",1258,4776,205,"0552a26b43b19577cbe1e2bdedaf66c06ef7d206199c10957770754caf67f0de"),
    ("net_dense_w48_unseen_r2",3480,13543,572,"7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9"),
];

struct Block { clauses: Vec<Vec<i32>>, registration: [usize;8], local: Vec<Vec<i32>> }

fn split(cnf:&Cnf)->Vec<Block> {
    let n=cnf.variables;
    let mut adj=vec![BTreeSet::<usize>::new();n+1];
    for clause in &cnf.clauses {
        let vars:Vec<usize>=clause.iter().map(|x|x.unsigned_abs() as usize).collect();
        for &a in &vars { for &b in &vars { if a!=b {adj[a].insert(b);} } }
    }
    let boundary:BTreeSet<usize>=(1..=n).filter(|&v|adj[v].len()>7).collect();
    let mut seen=boundary.clone();
    let mut owner=vec![None;n+1];
    let mut raw:Vec<(Vec<usize>,Vec<Vec<i32>>)>=Vec::new();
    for start in 1..=n {
        if seen.contains(&start) {continue;}
        let mut q=VecDeque::from([start]); seen.insert(start);
        let mut inside=Vec::new();
        while let Some(v)=q.pop_front() {
            inside.push(v);
            for &u in &adj[v] {if seen.insert(u){q.push_back(u);}}
        }
        inside.sort_unstable();
        let id=raw.len();
        for &v in &inside {owner[v]=Some(id);}
        raw.push((inside,Vec::new()));
    }
    for clause in &cnf.clauses {
        let ids:BTreeSet<usize>=clause.iter().filter_map(|lit|{
            let v=lit.unsigned_abs() as usize;
            if boundary.contains(&v){None}else{owner[v]}
        }).collect();
        assert_eq!(ids.len(),1);
        raw[*ids.iter().next().unwrap()].1.push(clause.clone());
    }
    raw.into_iter().map(|(inside,clauses)|{
        assert_eq!(inside.len(),6);
        let ext:BTreeSet<usize>=clauses.iter().flatten()
            .map(|x|x.unsigned_abs() as usize).filter(|v|boundary.contains(v)).collect();
        assert_eq!(ext.len(),2);
        let e:Vec<usize>=ext.into_iter().collect();
        let reg=[e[0],e[1],inside[0],inside[1],inside[2],inside[3],inside[4],inside[5]];
        let local=clauses.iter().map(|c|c.iter().map(|&lit|{
            let v=lit.unsigned_abs() as usize;
            let k=reg.iter().position(|&x|x==v).unwrap()+1;
            if lit>0{k as i32}else{-(k as i32)}
        }).collect()).collect();
        Block{clauses,registration:reg,local}
    }).collect()
}

fn bits(a:usize)->[u8;8]{std::array::from_fn(|i|((a>>(7-i))&1) as u8)}
fn valid(c:&[Vec<i32>],b:&[u8;8])->bool{
    c.iter().all(|cl|cl.iter().any(|&x|{
        (b[x.unsigned_abs() as usize-1]==1)==(x>0)
    }))
}
fn table(c:&[Vec<i32>],w:&[[u128;2];6])->[u128;4]{
    let mut out=[0u128;4];
    for a in 0..256{
        let b=bits(a);
        if valid(c,&b){
            let mut v=1u128;
            for i in 0..6{v=v.checked_mul(w[i][b[i+2] as usize]).unwrap();}
            out[a/64]=out[a/64].checked_add(v).unwrap();
        }
    }
    out
}
fn partial_digits(mut x:usize)->[u8;8]{
    let mut b=[0u8;8];
    for i in (0..8).rev(){b[i]=(x%3) as u8;x/=3;}
    b
}

#[test]
fn source_backed_1179_component_replay(){
    let ap=std::env::var("CIPC203_ARCHIVE_PATH");
    let sp=std::env::var("CIPC203_SOURCE_DIR");
    if ap.is_err()||sp.is_err(){
        if std::env::var("CIPC203_REQUIRED").as_deref()==Ok("1"){panic!("CIPC203 source paths required");}
        eprintln!("CIPC203 source replay skipped outside dedicated workflow");return;
    }
    let archive=std::fs::read(ap.unwrap()).expect("read source archive");
    assert_eq!(hash_bytes(&archive),ARCHIVE_SHA);
    let source_dir=sp.unwrap();
    let root=Path::new(&source_dir);
    let unit=[[1u128,1u128];6];
    let weights:[[u128;2];6]=std::array::from_fn(|i|[1+(i%3) as u128,2+((i+1)%4) as u128]);
    let mut bank=FunctionBank::default();
    let mut registered=FunctionBank::default();
    let(mut blocks,mut truth_cells,mut colors,mut ordinary,mut weighted)=(0usize,0usize,0usize,0usize,0usize);
    let(mut partials,mut definite,mut unknown,mut unsat_unknown)=(0usize,0usize,0usize,0usize);

    for (name,n,m,expected,sha) in SOURCES{
        let bytes=std::fs::read(root.join(format!("{name}.cnf"))).expect("read source CNF");
        assert_eq!(hash_bytes(&bytes),sha);
        let cnf=Cnf::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
        assert_eq!((cnf.variables,cnf.clauses.len()),(n,m));
        let comps=split(&cnf);assert_eq!(comps.len(),expected);
        for (ci,b) in comps.iter().enumerate(){
            let r=bank.compile(&b.clauses,b.registration).expect("compile source block");
            let rr=registered.compile_registered(&b.clauses,b.registration).expect("compile 48-view block");
            assert!(rr.view()<48);
            let u=table(&b.local,&unit);
            assert_eq!(bank.play(r,&unit),Some(u));
            assert_eq!(registered.play_registered(rr,&unit),Some(u));ordinary+=4;
            let wt=table(&b.local,&weights);
            assert_eq!(bank.play(r,&weights),Some(wt));
            assert_eq!(registered.play_registered(rr,&weights),Some(wt));weighted+=4;
            for a in 0..256{
                let bts=bits(a);let t=u8::from(valid(&b.local,&bts));
                for reference in [0u8,1,2,(a%3) as u8]{
                    assert_eq!(cnf_color(&b.local,bts,reference),Some(t));colors+=1;
                }
                truth_cells+=1;
            }
            if ci==0{
                for ix in 0..6561{
                    let p=partial_digits(ix);let result=cnf_color(&b.local,p,(ix%3) as u8).unwrap();
                    let(mut completions,mut yes)=(0usize,0usize);
                    for a in 0..256{
                        let x=bits(a);
                        if p.iter().enumerate().all(|(i,&v)|v==2||v==x[i]){
                            completions+=1;yes+=usize::from(valid(&b.local,&x));
                        }
                    }
                    if result==0{assert_eq!(yes,0);definite+=1;}
                    else if result==1{assert_eq!(yes,completions);definite+=1;}
                    else{assert_eq!(result,2);unknown+=1;unsat_unknown+=usize::from(yes==0);}
                    partials+=1;
                }
            }
            blocks+=1;
        }
    }
    assert_eq!((blocks,truth_cells,colors,ordinary,weighted),(1179,301824,1207296,4716,4716));
    assert_eq!((partials,definite,unknown,unsat_unknown),(26244,13359,12885,6545));
    assert_eq!(bank.len(),8794);
    println!("CIPC203_NATIVE_SOURCE|components={blocks}|truth={truth_cells}|color={colors}|ordinary={ordinary}|weighted={weighted}|partial={partials}|bank_nodes={}|registered_nodes={}|PASS",bank.len(),registered.len());
}
