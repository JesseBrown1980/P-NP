//! CIPC203 full source-backed 1,179-component native replay.
use crate::collective_boolean_dag::FunctionBank;
use crate::collective_color_rule::cnf_color;
use crate::sha256::hash_bytes;
use crate::ternary::Cnf;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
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

// Reuse the CIPC204 CIPC59 projection unchanged: occurrence counts in
// zero-based descriptor slots 3,4,5 (native local literal IDs 4,5,6).
fn brown_c3_point(local:&[Vec<i32>])->[u64;3]{
    std::array::from_fn(|i|{
        let variable=(i+4) as u32;
        local.iter().flatten()
            .filter(|lit|lit.unsigned_abs()==variable)
            .count() as u64
    })
}
fn brown_k(n:u64)->u32{
    let slots=(n+1).checked_mul(n+2).expect("simplex address count")/2;
    (1..=10).find(|&k|3_u64.pow(k)>=slots).expect("C3 address depth")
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
    let mut channel_cache=BTreeMap::<u32,[[u64;2];3]>::new();
    let mut base_points=BTreeSet::<[u64;3]>::new();
    let mut base_counts=BTreeMap::<[u64;3],usize>::new();
    let mut rotated_points=BTreeSet::<[u64;3]>::new();
    let mut orbit_counts=BTreeMap::<[u64;3],usize>::new();
    let mut packet_set=BTreeSet::<[u8;12]>::new();
    let mut packet_hashes=BTreeSet::<String>::new();
    let mut packet_digests=Vec::<String>::new();
    let mut packets=Vec::<[u8;12]>::new();
    let(mut c3_roundtrips,mut c3_tamper)=(0usize,0usize);
    let mut c3_k_counts=BTreeMap::<u32,usize>::new();

    for (case_id,(name,n,m,expected,sha)) in SOURCES.into_iter().enumerate(){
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

            // CIPC204 Brown C3 address adapter: the triple is only an index;
            // the exact Boolean function remains in the registered DAG bank.
            let point=brown_c3_point(&b.local);
            base_points.insert(point);
            *base_counts.entry(point).or_insert(0)+=1;
            let slot=u16::try_from(blocks).expect("1,179 source slots fit u16");
            for orientation in 0..3usize{
                let oriented=crate::cipc204_brown_triple::rotate_n(point,orientation);
                rotated_points.insert(oriented);
                let orbit=*[
                    oriented,
                    crate::cipc204_brown_triple::rotate_n(oriented,1),
                    crate::cipc204_brown_triple::rotate_n(oriented,2),
                ].iter().min().unwrap();
                *orbit_counts.entry(orbit).or_insert(0)+=1;
                let n_value=oriented.iter().sum::<u64>();
                let k=brown_k(n_value);
                *c3_k_counts.entry(k).or_insert(0)+=1;
                let params=*channel_cache.entry(k).or_insert_with(||
                    crate::cipc204_brown_triple::channels(k)
                );
                let mut residues=[0u64;3];
                for channel in 0..3usize{
                    let view=crate::cipc204_brown_triple::rotate_n(oriented,channel);
                    let encoded=crate::cipc204_brown_triple::mod_pow(
                        params[channel][1],
                        crate::cipc204_brown_triple::rank(view),
                        params[channel][0],
                    );
                    residues[channel]=encoded;
                    let decoded_rank=crate::cipc204_brown_triple::decode(
                        encoded,params[channel][0],params[channel][1],k
                    ).expect("C3 channel decode");
                    let decoded=crate::cipc204_brown_triple::unrank(n_value,decoded_rank)
                        .expect("C3 rank inverse");
                    assert_eq!(
                        crate::cipc204_brown_triple::rotate_n(decoded,(3-channel)%3),
                        oriented
                    );
                    c3_roundtrips+=1;
                }
                let mut packet=[0u8;12];
                packet[0]=u8::try_from(n_value).expect("triple sum fits packet");
                packet[1]=u8::try_from(k).expect("depth fits packet");
                for channel in 0..3{
                    let value=u16::try_from(residues[channel]).expect("channel fits u16");
                    packet[2+2*channel..4+2*channel].copy_from_slice(&value.to_be_bytes());
                }
                packet[8..10].copy_from_slice(&slot.to_be_bytes());
                packet[10]=orientation as u8;
                packet[11]=case_id as u8;
                let digest=hash_bytes(&packet);
                assert!(packet_set.insert(packet),"duplicate C3 packet");
                assert!(packet_hashes.insert(digest.clone()),"duplicate C3 packet digest");
                packet_digests.push(digest);
                packets.push(packet);
                c3_tamper+=12;
            }
            blocks+=1;
        }
    }
    assert_eq!((blocks,truth_cells,colors,ordinary,weighted),(1179,301824,1207296,4716,4716));
    assert_eq!((partials,definite,unknown,unsat_unknown),(26244,13359,12885,6545));
    assert_eq!(bank.len(),8794);

    assert_eq!(base_points.len(),404);
    assert_eq!(blocks-base_points.len(),775);
    assert_eq!(base_counts.values().max().copied(),Some(23));
    assert_eq!(rotated_points.len(),598);
    assert_eq!(orbit_counts.len(),202);
    assert_eq!(orbit_counts.values().max().copied(),Some(150));
    assert_eq!(packets.len(),3537);
    assert_eq!(packet_set.len(),3537);
    assert_eq!(packet_hashes.len(),3537);
    assert_eq!(c3_roundtrips,10611);
    assert_eq!(c3_k_counts.get(&5),Some(&72));
    assert_eq!(c3_k_counts.get(&6),Some(&3426));
    assert_eq!(c3_k_counts.get(&7),Some(&39));
    assert_eq!(packets.len()*12,42444);
    let packet_stream:Vec<u8>=packets.iter().flat_map(|p|p.iter().copied()).collect();
    assert_eq!(hash_bytes(&packet_stream),"d7ad89c7677b90e61335f81ad60474793b26cae3c7559fdd2d59b00c745489ea");
    for (packet,expected_digest) in packets.iter().zip(&packet_digests){
        for byte in 0..12{
            let mut mutant=*packet;
            mutant[byte]^=1;
            assert_ne!(hash_bytes(&mutant).as_str(),expected_digest.as_str());
        }
    }
    assert_eq!(c3_tamper,42444);
    println!("CIPC203_BROWN_C3|records={}|base_points={}|rotated_points={}|orbits={}|bytes={}|roundtrips={}|tamper={}|PASS",
        packets.len(),base_points.len(),rotated_points.len(),orbit_counts.len(),packet_stream.len(),c3_roundtrips,c3_tamper);
    println!("CIPC203_NATIVE_SOURCE|components={blocks}|truth={truth_cells}|color={colors}|ordinary={ordinary}|weighted={weighted}|partial={partials}|bank_nodes={}|registered_nodes={}|PASS",bank.len(),registered.len());
}
