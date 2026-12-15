//! CIPC203 full source-backed 1,179-component native replay.
use crate::collective_boolean_dag::FunctionBank;
use crate::collective_color_rule::cnf_color;
use crate::sha256::hash_bytes;
use crate::ternary::Cnf;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;


// CIPC217: source-scale degree-balanced label and compact packet census.
// This is a bounded graph diagnostic, not the paper's uniform padding lemma.
#[derive(Clone)]
struct RegisteredPacket217{
    key:[[usize;2];2],
    slots:[Option<usize>;4],
}
fn balanced_labels217(degrees:&[usize],r:usize,coord:usize)->(Vec<usize>,Vec<usize>){
    let mut order:Vec<_>=(0..degrees.len()).collect();
    order.sort_by_key(|&i|(std::cmp::Reverse(degrees[i]),if coord==0{i as u32}else{
        (i as u32).wrapping_mul(2654435761).wrapping_add(1013904223)
    }));
    let mut labels=vec![0;degrees.len()];
    let mut loads=vec![0usize;r];
    let total=degrees.iter().sum::<usize>();
    for i in order{
        let g=(0..r).min_by_key(|&g|(loads[g],g)).unwrap();
        assert!(loads[g]<=(total-degrees[i])/r);
        labels[i]=g;
        loads[g]+=degrees[i];
    }
    let max_degree=degrees.iter().copied().max().unwrap_or(0);
    assert!(loads.iter().all(|&v|v<=(total-max_degree)/r+max_degree));
    (labels,loads)
}
fn register_packets217(edges:&[(usize,usize)],rows:&[[usize;2]],cols:&[[usize;2]],a:usize)
    ->(Vec<RegisteredPacket217>,usize){
    assert!((1..=2).contains(&a));
    let l=1usize<<a;
    let mut groups:BTreeMap<[[usize;2];2],BTreeMap<usize,Vec<usize>>>=BTreeMap::new();
    for (id,&(u,v)) in edges.iter().enumerate(){
        let(mut key,mut orientation)=([[0;2];2],0usize);
        for (i,pair) in key.iter_mut().take(a).enumerate(){
            let (x,y)=(rows[u][i],cols[v][i]);
            *pair=[x.min(y),x.max(y)];
            orientation|=usize::from(x>y)<<i;
        }
        groups.entry(key).or_default().entry(orientation).or_default().push(id);
    }
    let classes=groups.len();
    let mut packets=Vec::new();
    for (key,buckets) in groups{
        let different=key.iter().take(a).enumerate().fold(0,|m,(i,p)|m|(usize::from(p[0]!=p[1])<<i));
        let copies=l>>different.count_ones();
        let count=buckets.values().map(|v|v.len().div_ceil(copies)).max().unwrap();
        let mut cursor=BTreeMap::<usize,usize>::new();
        for _ in 0..count{
            let mut slots=[None;4];
            for (s,slot) in slots.iter_mut().take(l).enumerate(){
                let orientation=s&different;
                let c=cursor.entry(orientation).or_default();
                *slot=buckets.get(&orientation).and_then(|v|v.get(*c)).copied();
                *c+=1;
            }
            packets.push(RegisteredPacket217{key,slots});
        }
        assert!(buckets.iter().all(|(o,v)|cursor[o]>=v.len()));
    }
    (packets,classes)
}
fn verify_packets217(edges:&[(usize,usize)],rows:&[[usize;2]],cols:&[[usize;2]],a:usize,
    packets:&[RegisteredPacket217])->bool{
    let mut seen=vec![false;edges.len()];
    for packet in packets{
        if packet.slots[(1usize<<a)..].iter().any(Option::is_some){return false;}
        for (s,&id) in packet.slots.iter().take(1usize<<a).enumerate(){
            let Some(id)=id else{continue;};
            let Some(&(u,v))=edges.get(id) else{return false;};
            if seen[id]{return false;}
            seen[id]=true;
            for i in 0..a{
                let bit=(s>>i)&1;
                let pair=packet.key[i];
                if pair[0]>pair[1]||(rows[u][i],cols[v][i])!=(pair[bit],pair[1-bit]){
                    return false;
                }
            }
        }
    }
    seen.into_iter().all(|v|v)
}
#[test]
fn cipc217_full_source_packing_census(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    assert_eq!((base.len(),edges.len()),(572,1144));
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    assert_eq!((cd.iter().min(),cd.iter().max()),(Some(&14),Some(&31)));
    // Independent original-CNF incidence reconstruction fixed these metrics
    // before this native gate was authored.
    let expected=[
        (2,1,3,573,2,1145),(2,2,9,308,88,1145),
        (4,1,10,596,48,574),(4,2,100,442,624,574),
        (8,1,36,625,106,289),(8,2,664,933,2588,289),
        (16,1,136,691,238,145),(16,2,998,1108,3288,145),
        (32,1,468,846,548,81),(32,2,1109,1140,3416,81),
        (64,1,850,1016,888,49),(64,2,1132,1142,3424,49)
    ];
    let(mut controls,mut shrink8)=(0usize,0usize);
    for (r,a,classes,count,padding,max_child) in expected{
        let mut rows=vec![[0usize;2];base.len()];
        let mut cols=vec![[0usize;2];48];
        let mut largest=0;
        for i in 0..a{
            let (rl,rr)=balanced_labels217(&rd,r,i);
            let (cl,cc)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
            assert_eq!(rr.iter().sum::<usize>()+cc.iter().sum::<usize>(),2*edges.len());
            largest=largest.max(rr.iter().zip(&cc).map(|(x,y)|x+y).max().unwrap());
        }
        let (packets,n)=register_packets217(&edges,&rows,&cols,a);
        assert_eq!((n,packets.len(),packets.len()*(1usize<<a)-edges.len(),largest),
            (classes,count,padding,max_child));
        assert!(verify_packets217(&edges,&rows,&cols,a,&packets));
        let mut actual=vec![vec![0usize;r];a];
        for packet in &packets{
            for &id in packet.slots.iter().flatten(){
                let (u,v)=edges[id];
                for (i,loads) in actual.iter_mut().enumerate(){loads[rows[u][i]]+=1;loads[cols[v][i]]+=1;}
            }
        }
        assert_eq!(actual.iter().flatten().copied().max(),Some(largest));
        assert!(actual.iter().all(|v|v.iter().sum::<usize>()==2*edges.len()));
        // Rejection controls: remove a real incidence, introduce duplicate
        // ownership, and force a mixed-symbol edge into a wrong slot.
        let first=packets.iter().enumerate().find_map(|(k,p)|
            p.slots.iter().position(Option::is_some).map(|s|(k,s))).unwrap();
        let mut missing=packets.clone();
        missing[first.0].slots[first.1]=None;
        assert!(!verify_packets217(&edges,&rows,&cols,a,&missing));
        let mut duplicate=packets.clone();duplicate.push(packets[first.0].clone());
        assert!(!verify_packets217(&edges,&rows,&cols,a,&duplicate));
        let (k,s,i)=packets.iter().enumerate().find_map(|(k,p)|{
            let i=p.key.iter().take(a).position(|q|q[0]!=q[1])?;
            let s=p.slots.iter().position(Option::is_some)?;
            Some((k,s,i))
        }).unwrap();
        let mut wrong=packets.clone();
        wrong[k].slots.swap(s,s^(1<<i));
        assert!(!verify_packets217(&edges,&rows,&cols,a,&wrong));
        controls+=3;
        shrink8+=usize::from(largest*8<edges.len());
        println!("CIPC217_PACKING|groups={r}|coordinates={a}|real_edges=1144|classes={classes}|packets={count}|padding={padding}|largest_child={largest}|eightfold_shrink={}|status=PASS",usize::from(largest*8<edges.len()));
    }
    assert_eq!((controls,shrink8),(36,4));
    println!("CIPC217_CENSUS|configs=12|source_factors=572|real_edges=1144|core_vars=48|degree_min=14|degree_max=31|eightfold_configs={shrink8}|corruptions_rejected={controls}|status=PASS");
}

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


// CIPC205: source-wide universal extension and exact integer count envelopes.
// The local witness table is sufficient to lift ANY assignment of the core.
type LiftCase = (&'static str, usize, usize, usize, usize, &'static str, usize, usize, usize, &'static str);
const LIFT_CASES: [LiftCase;13] = [
("net_dense_w14_bank_r0",326,1144,14,52,"3dccd4960655e4d2f381ceccd2cae3bf3edd8ae5143b249215d8982f8d730d56",0,37,169,"a930719e4521bd87cc4b6440c7312282ffc9b59882151827352e552294f2b53d"),
("net_dense_w14_unseen_r1",332,1273,14,53,"1393b3fb0e9d195c0f3a32ce71ee4796ea784c1f6ef25740f8c62ed053f5e72f",0,38,140,"5e419ca957977a09f65362c35b7f57c30d48b0ba34f0b3f17ed7f45bcd94a724"),
("net_dense_w14_unseen_r2",314,1186,14,50,"a7c8742ae65669c021b037e8343e1f1a1fa8bdc6d0e417b789fbe1cea32764de",3,28,124,"0a767ee74427c9e8a6df8ca537444e41f99d38b24998bec678862c2d40870b79"),
("net_dense_w20_bank_r0",536,1892,20,86,"ff3b3da65d2213ae35cf80d06dce6d521bb2ad7a653d078ffa428dc7ca0c1945",0,52,271,"90486ba4024f8c715e7cf260fa6bbdda139e84ccd8e581ff3681b6048408cdcd"),
("net_dense_w20_unseen_r1",662,2435,20,107,"e46620556abff62031b2991361f81b5cd424fc6e1e5ce8e27ae5d955183b832d",10,79,270,"290a2992ae7184300822fd94a6ff5c95962793e2d5cf78fd7016cfd82196c3db"),
("net_dense_w20_unseen_r2",728,2838,20,118,"bb3c9b4ed1be4aef14a03a79ddb1760c8ef43c0f6c8dfba3e2ec7e8614e1fe9b",0,79,320,"6c171cee7a8741b14def543b6f8347b53b57928f8524d0d0071904345f75754c"),
("net_dense_w28_bank_r0",1216,4356,28,198,"82a0e1ae8a00ef5c4c4edeb83291fe7386d2fd9877adcc83cb8da69003527f89",0,91,610,"f87e773ceaade5012b809cdca4ce5803ccfe1bd87b756184e14a8ac5d046c99e"),
("net_dense_w28_unseen_r1",1252,4789,28,204,"71e9763fc234d221e771f0127e40c8f800775ef8af93416006a9d855e2e60d1e",40,154,494,"fd5aaccdc505ef7bdab6b18b5ffdaab44f8d832d67501f45fc594a7db5b21770"),
("net_dense_w28_unseen_r2",1258,4776,28,205,"0552a26b43b19577cbe1e2bdedaf66c06ef7d206199c10957770754caf67f0de",16,93,503,"45a58ab9c37b3f7b9c140cffabefa31e80ff836c28bfa614b0ac1dee57cce51e"),
("net_dense_w40_bank_r0",2548,9196,40,418,"340837cf9f49e408b39893ad3186981d14811779711450189b19b60610d0d6d8",0,174,1254,"97c219618b70433b09af111562fc8138cb4d0edb7eb01a0dc4539190ba872b1c"),
("net_dense_w40_unseen_r1",2500,9420,40,410,"99ad6132a91277515fb9cbb47fd968f22c07063f5c852adac18c16fab93dd841",0,223,1041,"ccb6e2821412dd725f28051afd739f6e46b32ea86d0a528aa498c89d8327b394"),
("net_dense_w40_unseen_r2",2458,9508,40,403,"42cf83bf0246c7b095bbc9bad3e58e6a9c849a4376d15f0af454c8f9fceeddd0",0,533,1047,"cc467b713bf5af2b647a75476392bd94b8212e03b52b555b525b7e07a8d67ba8"),
("net_dense_w48_unseen_r2",3480,13543,48,572,"7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9",0,363,1409,"b378faf32ed1018113138a05073409564a792a4c6430eac05c728f1544925cf4"),
];

fn multiply_small(words: &mut Vec<u32>, factor: u32) {
    assert!(factor>0);
    let mut carry=0u64;
    for word in words.iter_mut() {
        let v=u64::from(*word)*u64::from(factor)+carry;
        *word=v as u32;
        carry=v>>32;
    }
    if carry>0 { words.push(u32::try_from(carry).unwrap()); }
}

fn word_bits(words: &[u32]) -> usize {
    32*(words.len()-1)+32-words.last().unwrap().leading_zeros() as usize
}

fn lift_core(cnf: &Cnf, core: &[usize], blocks: &[Block], first: &[[u8;4]], choice: u64) {
    let mut model=vec![None;cnf.variables+1];
    for (i,&v) in core.iter().enumerate() {
        model[v]=Some((choice>>i)&1 != 0);
    }
    for (block,rows) in blocks.iter().zip(first) {
        let p=2*usize::from(model[block.registration[0]].unwrap())+
            usize::from(model[block.registration[1]].unwrap());
        let witness=rows[p];
        assert!(witness<64);
        for (i,&v) in block.registration[2..].iter().enumerate() {
            assert!(model[v].replace((witness>>(5-i))&1!=0).is_none());
        }
    }
    assert!(model[1..].iter().all(Option::is_some));
    assert!(cnf.clauses.iter().all(|cl|cl.iter().any(|&lit|
        model[lit.unsigned_abs() as usize]==Some(lit>0))));
}

#[test]
fn cipc205_universal_lifting_all_archived_dense_sources() {
    let ap=std::env::var("CIPC203_ARCHIVE_PATH");
    let sp=std::env::var("CIPC203_SOURCE_DIR");
    if ap.is_err()||sp.is_err(){
        if std::env::var("CIPC203_REQUIRED").as_deref()==Ok("1"){panic!("CIPC205 source paths required");}
        return;
    }
    assert_eq!(hash_bytes(&std::fs::read(ap.unwrap()).unwrap()),ARCHIVE_SHA);
    let root=sp.unwrap();
    let mut total_blocks=0;
    let mut total_rows=0;
    let mut total_lifts=0;
    let mut total_rankone=0;
    let mut total_variables=0;
    let mut total_clauses=0;
    let mut bank=FunctionBank::default();
    let unit=[[1u128,1u128];6];
    for (name,n,m,w,count,sha,rankone_expected,lo_bits,hi_bits,bank_sha) in LIFT_CASES {
        let bytes=std::fs::read(Path::new(&root).join(format!("{name}.cnf"))).unwrap();
        assert_eq!(hash_bytes(&bytes),sha);
        let cnf=Cnf::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
        assert_eq!((cnf.variables,cnf.clauses.len()),(n,m));
        let blocks=split(&cnf);
        assert_eq!(blocks.len(),count);
        let mut covered=BTreeSet::new();
        let mut core=BTreeSet::new();
        let mut stream=Vec::new();
        let mut first=Vec::new();
        let mut lower=vec![1u32];
        let mut upper=vec![1u32];
        let mut rankone=0;
        for block in &blocks {
            for &v in &block.registration[..2] {core.insert(v);}
            for &v in &block.registration[2..] {assert!(covered.insert(v));}
            let rows=table(&block.local,&unit);
            let registered=bank.compile_registered(&block.clauses,block.registration).unwrap();
            assert_eq!(bank.play_registered(registered,&unit),Some(rows));
            assert!(rows.iter().all(|&x|x>0));
            let witnesses:[u8;4]=std::array::from_fn(|p|
                (0u8..64).find(|&x|valid(&block.local,&bits(p*64+usize::from(x)))).unwrap());
            if rows[0]*rows[3]==rows[1]*rows[2] {rankone+=1;}
            multiply_small(&mut lower,u32::try_from(*rows.iter().min().unwrap()).unwrap());
            multiply_small(&mut upper,u32::try_from(*rows.iter().max().unwrap()).unwrap());
            for &v in &block.registration {
                stream.extend_from_slice(&u32::try_from(v).unwrap().to_be_bytes());
            }
            for &c in &rows {stream.push(u8::try_from(c).unwrap());}
            stream.extend_from_slice(&witnesses);
            first.push(witnesses);
        }
        assert!(core.is_disjoint(&covered));
        assert_eq!(core.len(),w);
        assert_eq!(core.len()+covered.len(),n);
        assert_eq!(hash_bytes(&stream),bank_sha);
        assert_eq!(rankone,rankone_expected);
        for _ in 0..w {multiply_small(&mut lower,2);multiply_small(&mut upper,2);}
        assert_eq!((word_bits(&lower),word_bits(&upper)),(lo_bits,hi_bits));
        let core:Vec<_>=core.into_iter().collect();
        let all=(1u64<<w)-1;
        lift_core(&cnf,&core,&blocks,&first,0);
        lift_core(&cnf,&core,&blocks,&first,all);
        for i in 0..w {
            lift_core(&cnf,&core,&blocks,&first,1u64<<i);
            lift_core(&cnf,&core,&blocks,&first,all^(1u64<<i));
        }
        let lifts=2+2*w;
        println!("CIPC205_LIFT|source={name}|variables={n}|clauses={m}|core={w}|components={count}|rows={}|forbidden=0|rankone={rankone}|lower_bits={lo_bits}|upper_bits={hi_bits}|lifts={lifts}|table_sha256={bank_sha}|status=PASS",4*count);
        total_blocks+=count;total_rows+=4*count;total_lifts+=lifts;
        total_rankone+=rankone;total_variables+=n;total_clauses+=m;
    }
    assert_eq!((total_blocks,total_rows,total_lifts,total_rankone,total_variables,total_clauses),
        (2876,11504,734,69,17610,66356));
    println!("CIPC205_UNIVERSAL|sources=13|components={total_blocks}|rows={total_rows}|forbidden=0|lifts={total_lifts}|rankone={total_rankone}|variables={total_variables}|clauses={total_clauses}|status=PASS");
}


// CIPC206: positive local tables do not imply easy exact counting.
// Each edge (u,v) has n+1 independent copies of the clause
// (!u || !v || z). Five additional private variables equal z, so
// each copy has exactly six connected private variables and table [2,2,2,1].
// If B=2^(n+1), the count is sum_S B^(m-bad(S)). Its highest base-B
// digit is the number of independent sets; no carries are possible.
#[test]
fn cipc206_positive_table_count_barrier() {
    let mut clauses=vec![vec![-1,-2,3]];
    for v in 4i32..=8 {
        clauses.push(vec![-3,v]);
        clauses.push(vec![3,-v]);
    }
    let unit=[[1u128,1u128];6];
    assert_eq!(table(&clauses,&unit),[2,2,2,1]);
    let mut bank=FunctionBank::default();
    let reg=bank.compile_registered(&clauses,[1,2,3,4,5,6,7,8]).unwrap();
    assert_eq!(bank.play_registered(reg,&unit),Some([2,2,2,1]));
    let mut graphs=0usize;
    let mut core_rows=0usize;
    let mut cnf_checks=0usize;
    for n in 1usize..=6 {
        let edges:Vec<_>=(0..n).flat_map(|u| ((u+1)..n).map(move |v|(u,v))).collect();
        let repeat=n+1;
        for graph in 0usize..(1usize<<edges.len()) {
            let active:Vec<_>=edges.iter().enumerate().filter_map(|(i,&e)|
                ((graph>>i)&1!=0).then_some(e)).collect();
            let m=active.len();
            let masks:Vec<_>=active.iter().map(|&(u,v)|(1usize<<u)|(1usize<<v)).collect();
            let mut adj=vec![0usize;n];
            for &(u,v) in &active {
                adj[u]|=1usize<<v;
                adj[v]|=1usize<<u;
            }
            let mut expected=0u128;
            let mut count=0u128;
            let mut digits=vec![0u128;m+1];
            for s in 0usize..(1usize<<n) {
                // Independent verifier: no selected vertex has a selected neighbor.
                let independent=adj.iter().enumerate().all(|(u,&neighbors)|
                    ((s>>u)&1==0) || (neighbors&s==0));
                expected+=u128::from(independent);
                let bad=masks.iter().filter(|&&e| s&e==e).count();
                digits[m-bad]+=1;
                count=count.checked_add(1u128<<(repeat*(m-bad))).unwrap();
                core_rows+=1;
            }
            assert!(digits.iter().all(|&d| d<(1u128<<repeat)));
            assert_eq!(count>>(repeat*m),expected);
            let mut rebuilt=0u128;
            for &d in digits.iter().rev() {
                rebuilt=(rebuilt<<repeat)+d;
            }
            assert_eq!(rebuilt,count);

            // Direct raw-clause enumeration on all graphs of at most three
            // vertices, before introducing the five uniquely forced copies.
            if n<=3 {
                let raw:Vec<_>=active.iter().flat_map(|&(u,v)|
                    std::iter::repeat((u,v)).take(repeat)).enumerate().map(|(i,(u,v))|
                    (u,v,n+i)).collect();
                let raw_count=(0usize..(1usize<<(n+raw.len()))).filter(|&s|
                    raw.iter().all(|&(u,v,z)| (s>>u)&1==0 || (s>>v)&1==0 || (s>>z)&1==1)
                ).count();
                assert_eq!(raw_count as u128,count);
                cnf_checks+=1;
            }
            graphs+=1;
        }
    }
    assert_eq!(graphs,33867);
    assert_eq!(core_rows,2131018);
    assert_eq!(cnf_checks,11);
    println!("CIPC206_POSITIVE_COUNT|graphs={graphs}|core_rows={core_rows}|raw_cnf_checks={cnf_checks}|local_table=2,2,2,1|carry_free=PASS|independent_set_digit=PASS|status=PASS");
}


// CIPC207: independent mod-11 source-factor contraction.
#[derive(Clone)]
struct Mod11Factor { scope:u64, values:Vec<u8> }
const MOD11_CUT:[usize;13]=[2,12,20,22,6,28,24,30,41,7,44,37,45];
const MOD11_ORDER:[usize;35]=[8,43,33,42,31,1,15,0,39,38,46,23,36,47,9,3,4,5,10,11,13,14,16,17,18,19,21,25,26,27,29,32,34,35,40];
fn mod11_mul(a:u8,b:u8)->u8 { ((u16::from(a)*u16::from(b))%11) as u8 }
fn mod11_add(a:u8,b:u8)->u8 { (a+b)%11 }
fn mod11_projection(outer:u64,inner:u64)->Vec<usize> {
    (0..64).filter(|&i|outer&(1u64<<i)!=0).map(|i|{
        let bit=1u64<<i;
        if inner&bit==0 {0} else {1usize<<(inner&(bit-1)).count_ones()}
    }).collect()
}
fn mod11_indices(bits:&[usize])->Vec<usize> {
    let mut out=vec![0];
    for &bit in bits {
        let len=out.len();
        for i in 0..len {out.push(out[i]|bit);}
    }
    out
}
fn mod11_restrict(f:&Mod11Factor,cut:u64,assignment:u64)->Mod11Factor {
    let scope=f.scope&!cut;
    let mut fixed=0;
    let mut original=f.scope;
    let mut i=0;
    while original!=0 {
        let bit=1u64<<original.trailing_zeros();
        if cut&assignment&bit!=0 {fixed|=1usize<<i;}
        original&=original-1;
        i+=1;
    }
    let values=mod11_indices(&mod11_projection(scope,f.scope)).into_iter()
        .map(|index|f.values[index|fixed]).collect();
    Mod11Factor{scope,values}
}
fn mod11_contract(factors:&[Mod11Factor],cut:&[usize],order:&[usize],branch:usize)->(u8,u64,u32) {
    assert!(branch < 1usize<<cut.len());
    let fixed=cut.iter().fold(0u64,|m,&v|m|(1u64<<v));
    let assignment=cut.iter().enumerate().fold(0u64,|m,(i,&v)|m|((((branch>>i)&1) as u64)<<v));
    let mut factors:Vec<_>=factors.iter().map(|f|mod11_restrict(f,fixed,assignment)).collect();
    let mut scale=1u8;
    let mut work=0u64;
    let mut width=0u32;
    for &v in order {
        let bit=1u64<<v;
        let (bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|f.scope&bit!=0);
        factors=rest;
        if bucket.is_empty(){scale=mod11_mul(scale,2);work+=1;continue;}
        let scope=bucket.iter().fold(0u64,|m,f|m|f.scope)&!bit;
        let w=scope.count_ones();
        assert!(w<=19,"mod11 memory bound");
        width=width.max(w);
        let size=1usize<<w;
        work+=size as u64;
        let mut zero=vec![1u8;size];
        let mut one=vec![1u8;size];
        for f in bucket {
            let projection=mod11_projection(scope,f.scope);
            let split=projection.len().min(10);
            let lo=mod11_indices(&projection[..split]);
            let hi=mod11_indices(&projection[split..]);
            let low_mask=lo.len()-1;
            let offset=1usize<<(f.scope&(bit-1)).count_ones();
            for (i,(a,b)) in zero.iter_mut().zip(one.iter_mut()).enumerate(){
                let index=lo[i&low_mask]|hi[i>>split];
                *a=mod11_mul(*a,f.values[index]);
                *b=mod11_mul(*b,f.values[index|offset]);
            }
        }
        for (a,b) in zero.iter_mut().zip(one) {*a=mod11_add(*a,b);}
        factors.push(Mod11Factor{scope,values:zero});
    }
    for f in factors {assert_eq!(f.scope,0);scale=mod11_mul(scale,f.values[0]);}
    (scale,work,width)
}
fn mod11_source()->Option<Vec<Mod11Factor>> {
    let ap=std::env::var("CIPC203_ARCHIVE_PATH");
    let sp=std::env::var("CIPC203_SOURCE_DIR");
    if ap.is_err()||sp.is_err(){
        assert_ne!(std::env::var("CIPC203_REQUIRED").as_deref(),Ok("1"),"source required");
        return None;
    }
    assert_eq!(hash_bytes(&std::fs::read(ap.unwrap()).unwrap()),ARCHIVE_SHA);
    let bytes=std::fs::read(Path::new(&sp.unwrap()).join("net_dense_w48_unseen_r2.cnf")).unwrap();
    assert_eq!(hash_bytes(&bytes),SOURCES[3].4);
    let cnf=Cnf::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
    assert_eq!((cnf.variables,cnf.clauses.len()),(3480,13543));
    let blocks=split(&cnf);
    assert_eq!(blocks.len(),572);
    let core:BTreeSet<_>=blocks.iter().flat_map(|b|b.registration[..2].iter().copied()).collect();
    let core:Vec<_>=core.into_iter().collect();
    assert_eq!(core.len(),48);
    let mut unary=[[1u8;2];48];
    let mut factors=Vec::new();
    let mut rankone=0;
    let mut stream=Vec::new();
    let unit=[[1u128,1u128];6];
    for block in &blocks {
        let row=table(&block.local,&unit);
        let first:[u8;4]=std::array::from_fn(|p|
            (0u8..64).find(|&x|valid(&block.local,&bits(p*64+usize::from(x)))).unwrap());
        for &v in &block.registration {stream.extend_from_slice(&(v as u32).to_be_bytes());}
        for &v in &row {stream.push(u8::try_from(v).unwrap());}
        stream.extend_from_slice(&first);
        let [a,b,c,d]=row.map(|x|(x%11) as u8);
        assert!([a,b,c,d].iter().all(|&x|x!=0));
        let u=core.binary_search(&block.registration[0]).unwrap();
        let v=core.binary_search(&block.registration[1]).unwrap();
        if mod11_mul(a,d)==mod11_mul(b,c){
            let inv=(1u8..11).find(|&x|mod11_mul(a,x)==1).unwrap();
            let ratio=mod11_mul(b,inv);
            assert_eq!(mod11_mul(c,ratio),d);
            unary[u][0]=mod11_mul(unary[u][0],a);
            unary[u][1]=mod11_mul(unary[u][1],c);
            unary[v][1]=mod11_mul(unary[v][1],ratio);
            rankone+=1;
        }else{
            factors.push(Mod11Factor{scope:(1u64<<u)|(1u64<<v),values:vec![a,c,b,d]});
        }
    }
    assert_eq!(hash_bytes(&stream),"b378faf32ed1018113138a05073409564a792a4c6430eac05c728f1544925cf4");
    assert_eq!((rankone,factors.len()),(147,425));
    for (v,values) in unary.into_iter().enumerate(){
        factors.push(Mod11Factor{scope:1u64<<v,values:values.to_vec()});
    }
    let plan:BTreeSet<_>=MOD11_CUT.into_iter().chain(MOD11_ORDER).collect();
    assert_eq!(plan,(0..48).collect());
    println!("CIPC207_PLAN|prime=11|core=48|rankone=147|pair_edges=425|cut=13|branches=8192|width=19|work_per_branch=2264991|source_table_sha256=b378faf32ed1018113138a05073409564a792a4c6430eac05c728f1544925cf4");
    Some(factors)
}
#[test]
fn cipc207_mod11_small_network_controls(){
    for mask in 0u8..8 {
        let mut fs=vec![Mod11Factor{scope:1,values:vec![3,7]}];
        for (i,(u,v)) in [(0,1),(0,2),(1,2)].into_iter().enumerate(){
            if mask&(1<<i)!=0 {
                fs.push(Mod11Factor{scope:(1<<u)|(1<<v),values:vec![2,5,0,9]});
            }
        }
        for branch in 0..2 {
            let mut expected=0;
            for s in 0usize..8 {
                if (s>>1)&1!=branch {continue;}
                let mut product=1;
                for f in &fs {
                    let index=mod11_projection(7,f.scope).iter().enumerate()
                        .fold(0,|a,(i,&b)|a|(((s>>i)&1)*b));
                    product=mod11_mul(product,f.values[index]);
                }
                expected=mod11_add(expected,product);
            }
            assert_eq!(mod11_contract(&fs,&[1],&[2,0],branch).0,expected);
        }
    }
}
#[test]
fn cipc207_mod11_source_contraction(){
    let Some(factors)=mod11_source() else {return;};
    if let Ok(value)=std::env::var("CIPC207_SHARD") {
        let shard:usize=value.parse().unwrap();
        assert!(shard<32);
        let mut total=0;
        for branch in (shard..8192).step_by(32) {
            let (residue,work,width)=mod11_contract(&factors,&MOD11_CUT,&MOD11_ORDER,branch);
            assert_eq!((work,width),(2264991,19));
            total=mod11_add(total,residue);
            println!("CIPC207_SLICE|id={branch}|residue={residue}|prime=11");
        }
        println!("CIPC207_SHARD|shard={shard}|branches=256|residue={total}|prime=11|status=PASS");
    } else {
        for (branch,expected) in [(0,2),(1,5),(2,3),(3,1),(8191,2)] {
            let (residue,work,width)=mod11_contract(&factors,&MOD11_CUT,&MOD11_ORDER,branch);
            assert_eq!((residue,work,width),(expected,2264991,19));
            println!("CIPC207_PILOT|id={branch}|residue={residue}|prime=11|status=PASS");
        }
    }
}


fn mod11_read_shard(input:&str,shard:usize,seen:&mut [bool])->Result<u8,String>{
    let mut total=0;
    let mut count=0;
    let mut summary=None;
    for line in input.lines(){
        if let Some(rest)=line.strip_prefix("CIPC207_SLICE|id="){
            let (id,rest)=rest.split_once("|residue=").ok_or("missing residue")?;
            let residue=rest.strip_suffix("|prime=11").ok_or("wrong prime")?;
            let id:usize=id.parse().map_err(|_|"bad id")?;
            let residue:u8=residue.parse().map_err(|_|"bad residue")?;
            if id>=seen.len()||id%32!=shard||residue>=11||seen[id]{
                return Err("invalid or duplicate slice".into());
            }
            seen[id]=true;
            count+=1;
            total=mod11_add(total,residue);
        }
        if line.starts_with("CIPC207_SHARD|") && summary.replace(line).is_some(){
            return Err("duplicate summary".into());
        }
    }
    let expected=format!("CIPC207_SHARD|shard={shard}|branches=256|residue={total}|prime=11|status=PASS");
    if count!=256||summary!=Some(expected.as_str()){
        return Err("incomplete or inconsistent shard".into());
    }
    Ok(total)
}
#[test]
fn cipc207_mod11_aggregate(){
    let Ok(root)=std::env::var("CIPC207_AGGREGATE_DIR") else{return;};
    let mut seen=vec![false;8192];
    let mut residue=0;
    for shard in 0..32{
        let path=Path::new(&root).join(format!("cipc207-mod11-shard-{shard}/CIPC207_MOD11.hbp"));
        let text=std::fs::read_to_string(path).unwrap();
        assert!(text.lines().any(|l|l=="CIPC207_PLAN|prime=11|core=48|rankone=147|pair_edges=425|cut=13|branches=8192|width=19|work_per_branch=2264991|source_table_sha256=b378faf32ed1018113138a05073409564a792a4c6430eac05c728f1544925cf4"));
        residue=mod11_add(residue,mod11_read_shard(&text,shard,&mut seen).unwrap());
    }
    assert!(seen.into_iter().all(|x|x));
    let claim=include_str!("../../docs/collective-atlas/CIPC203-W48-EXACT-COUNT.hbp");
    let count=claim.split_once("|count=").unwrap().1.split_once('|').unwrap().0;
    assert_eq!(count.len(),303);
    let expected=count.bytes().fold(0u8,|r,d|{
        assert!(d.is_ascii_digit());
        ((u16::from(r)*10+u16::from(d-b'0'))%11) as u8
    });
    assert_eq!((residue,expected),(2,2));
    println!("CIPC207_GLOBAL|prime=11|shards=32|branch_ids=8192|residue={residue}|expected={expected}|status=MATCH");
}
#[test]
fn cipc207_mod11_receipt_controls(){
    let mut text=String::new();
    use std::fmt::Write;
    for id in (0..8192).step_by(32){
        writeln!(text,"CIPC207_SLICE|id={id}|residue=1|prime=11").unwrap();
    }
    text.push_str("CIPC207_SHARD|shard=0|branches=256|residue=3|prime=11|status=PASS\n");
    assert_eq!(mod11_read_shard(&text,0,&mut vec![false;8192]),Ok(3));
    assert!(mod11_read_shard(&text.replace("id=32|","id=0|"),0,&mut vec![false;8192]).is_err());
    assert!(mod11_read_shard(&text.replace("residue=3|","residue=4|"),0,&mut vec![false;8192]).is_err());
    assert!(mod11_read_shard(&text,1,&mut vec![false;8192]).is_err());
}


// CIPC208: bounded min/max-sum elimination yields rigorous certificates
// even when a bucket is partitioned. Each group independently minimizes
// (or maximizes) over the eliminated variable, relaxing agreement.
#[derive(Clone)]
struct BoundFactor { scope:u64, values:Vec<u32> }
const BOUND_ORDER:[usize;48]=[43,13,8,42,1,0,33,34,9,23,19,2,3,4,5,6,7,10,11,12,14,15,16,17,18,20,21,22,24,25,26,27,28,29,30,31,32,35,36,37,38,39,40,41,44,45,46,47];

fn scope_ids(scope:u64)->Vec<usize>{
    (0..64).filter(|&v|scope&(1u64<<v)!=0).collect()
}
fn bounded_extremum(mut factors:Vec<BoundFactor>,order:&[usize],cap:u32,maximum:bool)->u32 {
    let mut scalar=0u32;
    for &v in order {
        let bit=1u64<<v;
        let (mut bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|f.scope&bit!=0);
        factors=rest;
        bucket.sort_by_cached_key(|f|(std::cmp::Reverse(f.scope.count_ones()),scope_ids(f.scope)));
        let mut groups:Vec<(u64,Vec<BoundFactor>)>=Vec::new();
        for f in bucket {
            assert!(f.scope.count_ones()<=cap);
            let best=groups.iter().enumerate().filter_map(|(i,(s,_))|{
                let size=(*s|f.scope).count_ones();
                (size<=cap).then_some((size,i))
            }).min();
            if let Some((_,i))=best {
                groups[i].0|=f.scope;
                groups[i].1.push(f);
            } else {
                groups.push((f.scope,vec![f]));
            }
        }
        for (union,group) in groups {
            let scope=union&!bit;
            let size=1usize<<scope.count_ones();
            let mut zero=vec![0u32;size];
            let mut one=vec![0u32;size];
            for f in group {
                let projection=mod11_projection(scope,f.scope);
                let split=projection.len().min(10);
                let lo=mod11_indices(&projection[..split]);
                let hi=mod11_indices(&projection[split..]);
                let low_mask=lo.len()-1;
                let offset=1usize<<(f.scope&(bit-1)).count_ones();
                for (i,(a,b)) in zero.iter_mut().zip(one.iter_mut()).enumerate(){
                    let index=lo[i&low_mask]|hi[i>>split];
                    *a=a.checked_add(f.values[index]).unwrap();
                    *b=b.checked_add(f.values[index|offset]).unwrap();
                }
            }
            for (a,b) in zero.iter_mut().zip(one) {
                *a=if maximum {(*a).max(b)} else {(*a).min(b)};
            }
            if scope==0 {scalar=scalar.checked_add(zero[0]).unwrap();}
            else {factors.push(BoundFactor{scope,values:zero});}
        }
    }
    for f in factors {assert_eq!(f.scope,0);scalar=scalar.checked_add(f.values[0]).unwrap();}
    scalar
}
fn valuation(mut x:u32,p:u32)->u32 {
    assert!(x>0 && p>1);
    let mut k=0;
    while x%p==0 {x/=p;k+=1;}
    k
}
fn log_upper256(x:u32)->u32 {
    assert!(x>0);
    let mut words=vec![1u32];
    for _ in 0..256 {multiply_small(&mut words,x);}
    u32::try_from(word_bits(&words)-usize::from(x.is_power_of_two())).unwrap()
}
fn bound_prime(p:u32)->bool {
    if p<2 {return false;}
    let mut d=2;
    while d<=p/d {
        if p%d==0 {return false;}
        d+=1;
    }
    true
}

#[test]
fn cipc208_bound_relaxation_controls(){
    for mask in 0u32..64 {
        let edges=[(0,1),(0,2),(0,3),(1,2),(1,3),(2,3)];
        let fs:Vec<_>=edges.into_iter().enumerate().filter_map(|(i,(a,b))|
            (mask&(1<<i)!=0).then_some(BoundFactor{
                scope:(1u64<<a)|(1u64<<b),
                values:vec![i as u32,4,1,3]
            })).collect();
        let exact:Vec<u32>=(0usize..16).map(|x|fs.iter().map(|f|{
            let ids=scope_ids(f.scope);
            f.values[((x>>ids[0])&1)|(((x>>ids[1])&1)<<1)]
        }).sum()).collect();
        let lo=*exact.iter().min().unwrap();
        let hi=*exact.iter().max().unwrap();
        assert!(bounded_extremum(fs.clone(),&[0,1,2,3],2,false)<=lo);
        assert!(bounded_extremum(fs.clone(),&[0,1,2,3],2,true)>=hi);
        assert_eq!(bounded_extremum(fs.clone(),&[0,1,2,3],4,false),lo);
        assert_eq!(bounded_extremum(fs,&[0,1,2,3],4,true),hi);
    }
    assert_eq!((1..=9).map(log_upper256).collect::<Vec<_>>(),vec![0,256,406,512,595,662,719,768,812]);
}

#[test]
fn cipc208_certified_crt_envelope(){
    let ap=std::env::var("CIPC203_ARCHIVE_PATH");
    let sp=std::env::var("CIPC203_SOURCE_DIR");
    if ap.is_err()||sp.is_err(){
        assert_ne!(std::env::var("CIPC203_REQUIRED").as_deref(),Ok("1"),"source required");
        return;
    }
    assert_eq!(hash_bytes(&std::fs::read(ap.unwrap()).unwrap()),ARCHIVE_SHA);
    let bytes=std::fs::read(Path::new(&sp.unwrap()).join("net_dense_w48_unseen_r2.cnf")).unwrap();
    assert_eq!(hash_bytes(&bytes),SOURCES[3].4);
    let cnf=Cnf::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
    assert_eq!((cnf.variables,cnf.clauses.len()),(3480,13543));
    let blocks=split(&cnf);
    assert_eq!(blocks.len(),572);
    let core:BTreeSet<_>=blocks.iter().flat_map(|b|b.registration[..2].iter().copied()).collect();
    let core:Vec<_>=core.into_iter().collect();
    assert_eq!(core.len(),48);
    assert_eq!(BOUND_ORDER.into_iter().collect::<BTreeSet<_>>(),(0..48).collect());
    let mut base=Vec::new();
    let mut stream=Vec::new();
    let unit=[[1u128,1u128];6];
    for b in blocks {
        let row=table(&b.local,&unit);
        let first:[u8;4]=std::array::from_fn(|p|
            (0u8..64).find(|&x|valid(&b.local,&bits(p*64+usize::from(x)))).unwrap());
        for &v in &b.registration {stream.extend_from_slice(&(v as u32).to_be_bytes());}
        for &v in &row {stream.push(u8::try_from(v).unwrap());}
        stream.extend_from_slice(&first);
        let [a,c,e,d]=row.map(|x|u32::try_from(x).unwrap());
        assert!([a,c,e,d].iter().all(|&x|(1..=9).contains(&x)));
        let u=core.binary_search(&b.registration[0]).unwrap();
        let v=core.binary_search(&b.registration[1]).unwrap();
        base.push(BoundFactor{scope:(1u64<<u)|(1u64<<v),values:vec![a,e,c,d]});
    }
    assert_eq!(hash_bytes(&stream),"b378faf32ed1018113138a05073409564a792a4c6430eac05c728f1544925cf4");
    let primes=[2u32,3,5,7];
    let mut exponents=Vec::new();
    let mut divisor=vec![1u32];
    for p in primes {
        let fs=base.iter().map(|f|BoundFactor{scope:f.scope,values:f.values.iter().map(|&x|valuation(x,p)).collect()}).collect();
        let k=bounded_extremum(fs,&BOUND_ORDER,20,false);
        for _ in 0..k {multiply_small(&mut divisor,p);}
        exponents.push(k);
    }
    assert_eq!(exponents,vec![196,88,21,1]);
    let logs:Vec<_>=(1..=9).map(log_upper256).collect();
    let fs=base.iter().map(|f|BoundFactor{scope:f.scope,values:f.values.iter().map(|&x|logs[x as usize-1]).collect()}).collect();
    let score=bounded_extremum(fs,&BOUND_ORDER,20,true);
    assert_eq!(score,267145);
    let exponent=48+(score+255)/256;
    assert_eq!(exponent,1092);
    let divisor_bits=word_bits(&divisor);
    assert_eq!(divisor_bits,388);
    // D >= 2^(bits(D)-1), Z <= 2^exponent, hence Z/D <= 2^quotient_exponent.
    let quotient_exponent=exponent as usize-(divisor_bits-1);
    assert_eq!(quotient_exponent,705);
    let mut product=vec![1u32];
    let mut crt_primes=Vec::new();
    let mut candidate=2_147_483_647u32;
    while crt_primes.len()<23 {
        if bound_prime(candidate){
            assert!(candidate>7);
            multiply_small(&mut product,candidate);
            crt_primes.push(candidate);
        }
        candidate-=2;
    }
    let product_bits=word_bits(&product);
    assert_eq!(product_bits,713);
    assert!(product_bits>quotient_exponent+1);
    println!("CIPC208_CRT_BOUND|width=20|v2=196|v3=88|v5=21|v7=1|divisor_bits={divisor_bits}|score={score}|count_upper_exp={exponent}|quotient_upper_exp={quotient_exponent}|crt_primes={}|modulus_bits={product_bits}|status=PASS",crt_primes.len());
    println!("CIPC208_PRIMES|{:?}",crt_primes);
}


// CIPC209: shared symbolic plan and large-prime arithmetic.
const CRT_CUT:[usize;15]=[45,25,41,5,4,32,47,7,28,44,2,17,6,30,21];
const CRT_ORDER:[usize;33]=[43,0,42,13,9,1,23,8,34,46,40,3,39,38,37,36,35,33,31,29,27,26,24,22,20,19,18,16,15,14,12,11,10];

#[derive(Clone,Copy)]
struct PrimeField { p:u32, reciprocal:u64 }
impl PrimeField {
    fn new(p:u32)->Self {
        assert!(p>2 && p<1u32<<31);
        Self{p,reciprocal:((1u128<<64)/u128::from(p)) as u64}
    }
    fn mul(self,a:u32,b:u32)->u32 {
        let x=u64::from(a)*u64::from(b);
        let q=((u128::from(x)*u128::from(self.reciprocal))>>64) as u64;
        let r=x-q*u64::from(self.p);
        (if r>=u64::from(self.p){r-u64::from(self.p)}else{r}) as u32
    }
    fn add(self,a:u32,b:u32)->u32 {
        let s=a+b;
        if s>=self.p{s-self.p}else{s}
    }
    fn pow(self,mut a:u32,mut n:u32)->u32 {
        let mut r=1;
        while n!=0 {
            if n&1!=0 {r=self.mul(r,a);}
            a=self.mul(a,a);
            n>>=1;
        }
        r
    }
}
fn crt_primes()->Vec<u32>{
    let mut result=Vec::new();
    let mut p=2_147_483_647u32;
    while result.len()<23 {
        if bound_prime(p){result.push(p);}
        p-=2;
    }
    result
}
struct PrimeInput { scope:u64, factors:Vec<BoundFactor> }
struct PrimeOp { input:usize, lo:Vec<usize>, hi:Vec<usize>, offset:usize }
struct PrimeStep { output:usize, size:usize, ops:Vec<PrimeOp> }
struct PrimePlan {
    cut:Vec<usize>, inputs:Vec<PrimeInput>, steps:Vec<PrimeStep>,
    final_slots:Vec<usize>, slots:usize, work:u64, width:u32, operand_cells:u64,
}
impl PrimePlan {
    fn compile(base:Vec<BoundFactor>,cut:&[usize],order:&[usize])->Self {
        let fixed=cut.iter().fold(0u64,|s,&v|s|(1u64<<v));
        let mut grouped=BTreeMap::<u64,Vec<BoundFactor>>::new();
        for f in base {grouped.entry(f.scope&!fixed).or_default().push(f);}
        let inputs:Vec<_>=grouped.into_iter().map(|(scope,factors)|PrimeInput{scope,factors}).collect();
        let mut active:Vec<_>=inputs.iter().enumerate().map(|(i,f)|(i,f.scope)).collect();
        let mut slots=inputs.len();
        let mut steps=Vec::new();
        let(mut work,mut width,mut operand_cells)=(0u64,0u32,0u64);
        for &v in order {
            let bit=1u64<<v;
            let (bucket,rest):(Vec<_>,Vec<_>)=active.into_iter().partition(|&(_,s)|s&bit!=0);
            active=rest;
            let scope=bucket.iter().fold(0u64,|s,&(_,t)|s|t)&!bit;
            let w=scope.count_ones();
            assert!(w<=20);
            width=width.max(w);
            let size=1usize<<w;
            work+=size as u64;
            operand_cells+=(size*bucket.len()) as u64;
            let ops=bucket.into_iter().map(|(input,s)|{
                let projection=mod11_projection(scope,s);
                let split=projection.len().min(10);
                PrimeOp{input,lo:mod11_indices(&projection[..split]),
                    hi:mod11_indices(&projection[split..]),offset:1usize<<(s&(bit-1)).count_ones()}
            }).collect();
            steps.push(PrimeStep{output:slots,size,ops});
            active.push((slots,scope));
            slots+=1;
        }
        assert!(active.iter().all(|&(_,s)|s==0));
        Self{cut:cut.to_vec(),inputs,steps,final_slots:active.into_iter().map(|(i,_)|i).collect(),slots,work,width,operand_cells}
    }
    fn play(&self,field:PrimeField,branch:usize)->u32{
        assert!(branch<1usize<<self.cut.len());
        let assignment=self.cut.iter().enumerate().fold(0u64,|m,(i,&v)|m|((((branch>>i)&1) as u64)<<v));
        let mut values:Vec<Option<Vec<u32>>>=vec![None;self.slots];
        for (i,g) in self.inputs.iter().enumerate(){
            let mut row=vec![1;1usize<<g.scope.count_ones()];
            for f in &g.factors {
                let fixed=f.scope&!g.scope&assignment;
                let ix=mod11_projection(f.scope,f.scope);
                let mut original=f.scope;
                let mut base=0;
                for bit in ix {
                    let v=1u64<<original.trailing_zeros();
                    if fixed&v!=0 {base|=bit;}
                    original&=original-1;
                }
                for (a,index) in row.iter_mut().zip(mod11_indices(&mod11_projection(g.scope,f.scope))){
                    *a=field.mul(*a,f.values[base|index]%field.p);
                }
            }
            values[i]=Some(row);
        }
        for step in &self.steps {
            let mut zero=vec![1;step.size];
            let mut one=vec![1;step.size];
            for op in &step.ops {
                let table=values[op.input].take().unwrap();
                let mask=op.lo.len()-1;
                let shift=op.lo.len().trailing_zeros();
                for (i,(a,b)) in zero.iter_mut().zip(one.iter_mut()).enumerate(){
                    let index=op.lo[i&mask]|op.hi[i>>shift];
                    *a=field.mul(*a,table[index]);
                    *b=field.mul(*b,table[index|op.offset]);
                }
            }
            for (a,b) in zero.iter_mut().zip(one){*a=field.add(*a,b);}
            values[step.output]=Some(zero);
        }
        self.final_slots.iter().fold(1,|a,&i|field.mul(a,values[i].as_ref().unwrap()[0]))
    }
}
fn crt_source()->Option<Vec<BoundFactor>>{
    let ap=std::env::var("CIPC203_ARCHIVE_PATH");
    let sp=std::env::var("CIPC203_SOURCE_DIR");
    if ap.is_err()||sp.is_err(){
        assert_ne!(std::env::var("CIPC203_REQUIRED").as_deref(),Ok("1"),"source required");
        return None;
    }
    assert_eq!(hash_bytes(&std::fs::read(ap.unwrap()).unwrap()),ARCHIVE_SHA);
    let bytes=std::fs::read(Path::new(&sp.unwrap()).join("net_dense_w48_unseen_r2.cnf")).unwrap();
    assert_eq!(hash_bytes(&bytes),SOURCES[3].4);
    let cnf=Cnf::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
    assert_eq!((cnf.variables,cnf.clauses.len()),(3480,13543));
    let blocks=split(&cnf);
    assert_eq!(blocks.len(),572);
    let core:BTreeSet<_>=blocks.iter().flat_map(|b|b.registration[..2].iter().copied()).collect();
    let core:Vec<_>=core.into_iter().collect();
    assert_eq!(core.len(),48);
    let mut base=Vec::new();
    let mut stream=Vec::new();
    let unit=[[1u128,1u128];6];
    for b in blocks {
        let row=table(&b.local,&unit);
        let first:[u8;4]=std::array::from_fn(|p|
            (0u8..64).find(|&x|valid(&b.local,&bits(p*64+usize::from(x)))).unwrap());
        for &v in &b.registration {stream.extend_from_slice(&(v as u32).to_be_bytes());}
        for &v in &row {stream.push(u8::try_from(v).unwrap());}
        stream.extend_from_slice(&first);
        let [a,c,e,d]=row.map(|x|u32::try_from(x).unwrap());
        let u=core.binary_search(&b.registration[0]).unwrap();
        let v=core.binary_search(&b.registration[1]).unwrap();
        base.push(BoundFactor{scope:(1u64<<u)|(1u64<<v),values:vec![a,e,c,d]});
    }
    assert_eq!(hash_bytes(&stream),"b378faf32ed1018113138a05073409564a792a4c6430eac05c728f1544925cf4");
    Some(base)
}
#[test]
fn cipc209_field_and_plan_controls(){
    let mut state=712369u64;
    for p in crt_primes(){
        let f=PrimeField::new(p);
        for _ in 0..4096{
            state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let a=(state%u64::from(p)) as u32;
            state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let b=(state%u64::from(p)) as u32;
            assert_eq!(f.mul(a,b),(u64::from(a)*u64::from(b)%u64::from(p)) as u32);
        }
        assert_eq!(f.mul(p-1,p-1),1);
        assert_eq!(f.mul(p-1,0),0);
        assert_eq!(f.add(p-1,p-1),p-2);
    }
    let base=vec![BoundFactor{scope:3,values:vec![1,2,3,4]},
        BoundFactor{scope:3,values:vec![2,5,3,1]},
        BoundFactor{scope:6,values:vec![3,1,0,2]}];
    let plan=PrimePlan::compile(base.clone(),&[1],&[2,0,3]);
    let f=PrimeField::new(2_147_483_647);
    for branch in 0..2{
        let expected=(0usize..16).filter(|&s|(s>>1)&1==branch).map(|s|
            base.iter().map(|b|{
                let index=mod11_projection(15,b.scope).iter().enumerate()
                    .fold(0,|a,(i,&bit)|a|(((s>>i)&1)*bit));
                b.values[index]
            }).product::<u32>()).sum::<u32>();
        assert_eq!(plan.play(f,branch),expected);
    }
}
#[test]
fn cipc209_source_large_prime_contraction(){
    let Some(base)=crt_source() else{return;};
    assert_eq!(CRT_CUT.into_iter().chain(CRT_ORDER).collect::<BTreeSet<_>>(),(0..48).collect());
    let plan=PrimePlan::compile(base,&CRT_CUT,&CRT_ORDER);
    assert_eq!((plan.inputs.len(),plan.width,plan.work,plan.operand_cells),(272,20,4389919,59335166));
    println!("CIPC209_PLAN|groups=272|width={}|branches=32768|work_per_branch={}|operand_cells={}|table_sha256=b378faf32ed1018113138a05073409564a792a4c6430eac05c728f1544925cf4",plan.width,plan.work,plan.operand_cells);
    if let Ok(value)=std::env::var("CIPC209_SHARD"){
        let shard:usize=value.parse().unwrap();
        let prime_index:usize=std::env::var("CIPC209_PRIME_INDEX").unwrap().parse().unwrap();
        assert!(shard<32 && prime_index<23);
        let p=crt_primes()[prime_index];
        let f=PrimeField::new(p);
        let mut total=0;
        for branch in (shard..32768).step_by(32){
            let residue=plan.play(f,branch);
            total=f.add(total,residue);
            println!("CIPC209_SLICE|prime={p}|id={branch}|residue={residue}");
        }
        println!("CIPC209_SHARD|prime={p}|shard={shard}|branches=1024|residue={total}|status=PASS");
    }else{
        for (p,branch,expected) in [(2147483647,0,223702298),(2147483647,1,379619235),
            (2147483647,32767,1844021260),(2147483629,0,559582628),(2147483629,32767,1186931298)]{
            assert_eq!(plan.play(PrimeField::new(p),branch),expected);
            println!("CIPC209_PILOT|prime={p}|id={branch}|residue={expected}|status=PASS");
        }
    }
}


// CRT reconstruction in base 2^32; no floating point or external bigint.
fn crt_limb_mod(x:&[u32],p:u32)->u32{
    x.iter().rev().fold(0u64,|r,&w|((r<<32)+u64::from(w))%u64::from(p)) as u32
}
fn crt_add_scaled(x:&mut Vec<u32>,m:&[u32],k:u32){
    let n=x.len().max(m.len());
    x.resize(n,0);
    let mut carry=0u64;
    for (i,w) in x.iter_mut().enumerate(){
        let v=u64::from(*w)+u64::from(m.get(i).copied().unwrap_or(0))*u64::from(k)+carry;
        *w=v as u32;
        carry=v>>32;
    }
    if carry!=0 {x.push(carry as u32);}
    while x.len()>1 && x.last()==Some(&0){x.pop();}
}
fn crt_divisor()->Vec<u32>{
    let mut d=vec![1];
    for (p,e) in [(2,196),(3,88),(5,21),(7,1)]{
        for _ in 0..e{multiply_small(&mut d,p);}
    }
    d
}
fn crt_reconstruct(residues:&[(u32,u32)])->Result<Vec<u32>,String>{
    let primes=crt_primes();
    if residues.len()!=primes.len() || residues.iter().zip(&primes).any(|(&(p,r),&q)|p!=q||r>=p){
        return Err("missing, reordered or invalid CRT residues".into());
    }
    let d=crt_divisor();
    let mut x=vec![0];
    let mut modulus=vec![1];
    for &(p,r) in residues{
        let field=PrimeField::new(p);
        let dmod=crt_limb_mod(&d,p);
        assert_ne!(dmod,0);
        let q=field.mul(r,field.pow(dmod,p-2));
        let current=crt_limb_mod(&x,p);
        let delta=if q>=current{q-current}else{p-(current-q)};
        let mm=crt_limb_mod(&modulus,p);
        assert_ne!(mm,0);
        let k=field.mul(delta,field.pow(mm,p-2));
        crt_add_scaled(&mut x,&modulus,k);
        multiply_small(&mut modulus,p);
    }
    assert_eq!(word_bits(&modulus),713);
    // Q <= 2^705. The boundary has 706 bits and a single bit set.
    let bits=word_bits(&x);
    if bits>706 || (bits==706 && x.iter().map(|w|w.count_ones()).sum::<u32>()!=1){
        return Err("CRT result outside certified quotient envelope".into());
    }
    // Restore D by repeated multiplication of its prime powers.
    if x!=[0] {
        for (p,e) in [(2,196),(3,88),(5,21),(7,1)]{
            for _ in 0..e{multiply_small(&mut x,p);}
        }
    }
    Ok(x)
}
fn crt_claim()->Vec<u32>{
    let claim=include_str!("../../docs/collective-atlas/CIPC203-W48-EXACT-COUNT.hbp");
    let count=claim.split_once("|count=").unwrap().1.split_once('|').unwrap().0;
    assert_eq!(count.len(),303);
    let mut x=vec![0];
    for d in count.bytes(){
        assert!(d.is_ascii_digit());
        multiply_small(&mut x,10);
        crt_add_scaled(&mut x,&[1],u32::from(d-b'0'));
    }
    assert_eq!(word_bits(&x),1005);
    x
}
fn crt_read_lane(input:&str,p:u32,shard:usize,seen:&mut [bool])->Result<u32,String>{
    let field=PrimeField::new(p);
    let prefix=format!("CIPC209_SLICE|prime={p}|id=");
    let mut total=0;
    let mut count=0;
    let mut summary=None;
    for line in input.lines(){
        if line.starts_with("CIPC209_SLICE|"){
            let rest=line.strip_prefix(&prefix).ok_or("wrong prime")?;
            let (id,r)=rest.split_once("|residue=").ok_or("missing residue")?;
            let id:usize=id.parse().map_err(|_|"bad id")?;
            let r:u32=r.parse().map_err(|_|"bad residue")?;
            if id>=seen.len()||id%32!=shard||r>=p||seen[id]{return Err("invalid or duplicate branch".into());}
            seen[id]=true;
            total=field.add(total,r);
            count+=1;
        }
        if line.starts_with("CIPC209_SHARD|")&&summary.replace(line).is_some(){return Err("duplicate summary".into());}
    }
    let expected=format!("CIPC209_SHARD|prime={p}|shard={shard}|branches=1024|residue={total}|status=PASS");
    if count!=1024||summary!=Some(expected.as_str()){return Err("incomplete shard".into());}
    Ok(total)
}
#[test]
fn cipc209_crt_arithmetic_controls(){
    let claim=crt_claim();
    let mut rows:Vec<_>=crt_primes().into_iter().map(|p|(p,crt_limb_mod(&claim,p))).collect();
    // Synthetic controls derived from the known count, NOT independent evidence.
    assert_eq!(crt_reconstruct(&rows),Ok(claim.clone()));
    assert!(crt_reconstruct(&rows[..22]).is_err());
    rows.swap(0,1);
    assert!(crt_reconstruct(&rows).is_err());
    rows.swap(0,1);
    rows[0].1=PrimeField::new(rows[0].0).add(rows[0].1,1);
    assert_ne!(crt_reconstruct(&rows),Ok(claim));
    let p=crt_primes()[0];
    let mut input=String::new();
    use std::fmt::Write;
    for id in (0..32768).step_by(32){writeln!(input,"CIPC209_SLICE|prime={p}|id={id}|residue=1").unwrap();}
    writeln!(input,"CIPC209_SHARD|prime={p}|shard=0|branches=1024|residue=1024|status=PASS").unwrap();
    assert_eq!(crt_read_lane(&input,p,0,&mut vec![false;32768]),Ok(1024));
    assert!(crt_read_lane(&input.replace("id=32|","id=0|"),p,0,&mut vec![false;32768]).is_err());
    assert!(crt_read_lane(&input.replace("residue=1024|","residue=1023|"),p,0,&mut vec![false;32768]).is_err());
}
#[test]
fn cipc209_aggregate_large_prime(){
    let Ok(root)=std::env::var("CIPC209_AGGREGATE_DIR") else{return;};
    let primes=crt_primes();
    let index:usize=std::env::var("CIPC209_PRIME_INDEX").unwrap().parse().unwrap();
    let p=primes[index];
    let field=PrimeField::new(p);
    let mut seen=vec![false;32768];
    let mut total=0;
    for shard in 0..32{
        let path=Path::new(&root).join(format!("cipc209-prime-{index}-shard-{shard}/CIPC209_SHARD.hbp"));
        let input=std::fs::read_to_string(path).unwrap();
        assert!(input.lines().any(|l|l=="CIPC209_PLAN|groups=272|width=20|branches=32768|work_per_branch=4389919|operand_cells=59335166|table_sha256=b378faf32ed1018113138a05073409564a792a4c6430eac05c728f1544925cf4"));
        total=field.add(total,crt_read_lane(&input,p,shard,&mut seen).unwrap());
    }
    assert!(seen.into_iter().all(|x|x));
    let expected=crt_limb_mod(&crt_claim(),p);
    assert_eq!(total,expected);
    println!("CIPC209_GLOBAL|index={index}|prime={p}|shards=32|branch_ids=32768|residue={total}|expected={expected}|status=MATCH");
}


#[test]
fn cipc209_full_crt_gate(){
    let Ok(root)=std::env::var("CIPC209_CRT_DIR") else{return;};
    let mut residues=Vec::new();
    let claim=crt_claim();
    for (index,p) in crt_primes().into_iter().enumerate(){
        let path=Path::new(&root).join(format!("prime-{index}.hbp"));
        let input=std::fs::read_to_string(path).unwrap();
        let prefix=format!("CIPC209_GLOBAL|index={index}|prime={p}|shards=32|branch_ids=32768|residue=");
        let lines:Vec<_>=input.lines().filter(|l|l.starts_with("CIPC209_GLOBAL|")).collect();
        assert_eq!(lines.len(),1);
        let (r,tail)=lines[0].strip_prefix(&prefix).unwrap().split_once("|expected=").unwrap();
        let r:u32=r.parse().unwrap();
        let expected:u32=tail.strip_suffix("|status=MATCH").unwrap().parse().unwrap();
        assert!(r<p);
        assert_eq!(expected,crt_limb_mod(&claim,p));
        assert_eq!(r,expected);
        residues.push((p,r));
    }
    assert_eq!(crt_reconstruct(&residues),Ok(claim));
    println!("CIPC209_CRT|primes=23|branch_ids_per_prime=32768|modulus_bits=713|quotient_bound_exp=705|count_bits=1005|arithmetic_equality=PASS");
}


// CIPC211: local Cauchy deformation and 2-adic crossing modes from
// OpenAI family 378, quantitative-contraction.tex. Bounded packet tests;
// no recursive contraction or asymptotic speed claim.
fn dyadic_mask(p:u32)->u64{
    assert!((1..=32).contains(&p));
    (1u64<<p)-1
}
fn dyadic_inverse(odd:u64,p:u32)->u64{
    assert_eq!(odd&1,1);
    let mut x=1u64;
    for _ in 0..5 {x=x.wrapping_mul(2u64.wrapping_sub(odd.wrapping_mul(x)));}
    x&dyadic_mask(p)
}
fn dyadic_mul(a:u64,b:u64,p:u32)->u64{a.wrapping_mul(b)&dyadic_mask(p)}
fn packet_denominator(l:i64)->i64{
    (-l..l).filter(|&q|q!=0).map(|q|-q).product()
}
fn packet_dyadic(l:i64,x:i64,y:i64,t:i64,z:i64,p:u32)->u64{
    assert!(matches!(l,2|4|8));
    assert!((0..l).contains(&x)&&(0..l).contains(&y)&&(-l..l).contains(&t));
    let alpha=2*l;
    let denominator=packet_denominator(l);
    let dv=denominator.unsigned_abs().trailing_zeros();
    let mut shift=0;
    let mut num=1u64;
    for q in -l..l{
        if q==y-x{continue;}
        let (v,f)=if q==t {(alpha.trailing_zeros(),z)}else{
            let v=(t-q).unsigned_abs().trailing_zeros();
            (v,(t-q+alpha*z)/(1i64<<v))
        };
        shift+=v;
        num=dyadic_mul(num,(f as u64)&dyadic_mask(p),p);
    }
    assert!(shift>=dv);
    let odd=(denominator/(1i64<<dv)) as u64;
    let r=dyadic_mul(num,dyadic_inverse(odd,p),p);
    if shift-dv>=p {0}else{(r<<(shift-dv))&dyadic_mask(p)}
}
fn packet_mode(l:i64,x:i64,y:i64,t:i64,z:i64,p:u32)->u64{
    assert_ne!(t,0);
    let i=t.unsigned_abs().trailing_zeros();
    assert!(i<l.trailing_zeros());
    assert_eq!((x>>i)&1,(y>>i)&1);
    let stride=1i64<<(i+1);
    let y0=y%stride;
    let j=y/stride;
    let denom=t+2*l*z-y0+x;
    assert_ne!(denom,0);
    let v=denom.unsigned_abs().trailing_zeros();
    assert!(v<=i);
    let ratio=dyadic_mul(1u64<<(i+1-v),dyadic_inverse((denom/(1i64<<v)) as u64,p),p);
    let q=dyadic_mul(ratio,j as u64,p);
    let mut term=packet_dyadic(l,x,y0,t,z,p);
    assert_eq!(term&1,0);
    let mut sum=0;
    for _ in 0..p-1 {
        sum=(sum+term)&dyadic_mask(p);
        term=dyadic_mul(term,q,p);
    }
    assert_eq!(term,0);
    sum
}
#[test]
fn cipc211_dyadic_packet_and_mode_controls(){
    let(mut entries,mut modes,mut origin,mut precision_checks)=(0usize,0usize,0usize,0usize);
    for l in [2i64,4,8]{
        let d=i128::from(packet_denominator(l));
        for x in 0..l{
            for y in 0..l{
                for t in -l..l{
                    for z in 0..8{
                        let v=i128::from(t+2*l*z);
                        // Independent uncancelled rational numerator, checked by
                        // cross multiplication modulo 2^(p+v2(denominator)).
                        let n:i128=(-l..l).filter(|&q|q!=y-x).map(|q|v-i128::from(q)).product();
                        let dv=d.unsigned_abs().trailing_zeros();
                        for p in [8u32,16,24,32]{
                            let w=packet_dyadic(l,x,y,t,z,p);
                            assert_eq!((i128::from(w)*d-n).rem_euclid(1i128<<(p+dv)),0);
                            entries+=1;
                            if t==0&&z==0{
                                assert_eq!(w,u64::from(x==y));
                                origin+=1;
                            }
                            if p>8{
                                assert_eq!(w&255,packet_dyadic(l,x,y,t,z,8));
                                precision_checks+=1;
                            }
                            if t!=0{
                                let i=t.unsigned_abs().trailing_zeros();
                                if i<l.trailing_zeros()&&((x>>i)&1)==((y>>i)&1){
                                    assert_eq!(w,packet_mode(l,x,y,t,z,p));
                                    modes+=1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(entries,37376);
    assert_eq!(origin,336);
    assert_eq!(precision_checks,28032);
    println!("CIPC211_DYADIC|packet_sizes=2,4,8|entries={entries}|crossing_modes={modes}|origin_checks={origin}|precision_checks={precision_checks}|status=PASS");
}
fn field_signed(f:PrimeField,x:i64)->u32{x.rem_euclid(i64::from(f.p)) as u32}
fn packet_field(f:PrimeField,l:i64,x:i64,y:i64,t:i64)->u32{
    let d=field_signed(f,packet_denominator(l));
    let n=(-l..l).filter(|&q|q!=y-x).fold(1,|a,q|f.mul(a,field_signed(f,t-q)));
    f.mul(n,f.pow(d,f.p-2))
}
fn field_sub(f:PrimeField,a:u32,b:u32)->u32{if a>=b{a-b}else{f.p-(b-a)}}
fn packet_table_eval(f:PrimeField,table:&[u32],z:[u32;2])->u32{
    let mut sum=0;
    for (y,&v) in table.iter().enumerate(){
        let w=z.iter().enumerate().fold(v%f.p,|a,(i,&q)|{
            f.mul(a,if (y>>i)&1==1 {q}else{field_sub(f,1,q)})
        });
        sum=f.add(sum,w);
    }
    sum
}
fn packet_table_polynomial(f:PrimeField,table:&[u32],z:[u32;2])->u32{
    let [a,b,c,d]:[u32;4]=table.try_into().unwrap();
    let cross=field_sub(f,f.add(a,d),f.add(b,c));
    f.add(f.add(a,f.mul(field_sub(f,b,a),z[0])),
        f.add(f.mul(field_sub(f,c,a),z[1]),f.mul(cross,f.mul(z[0],z[1]))))
}
#[test]
fn cipc211_source_packet_replay(){
    let Some(base)=crt_source() else{return;};
    let field=PrimeField::new(2_147_483_647);
    let weights=[7,21,35,35,21,7,1];
    let(mut recovered,mut evaluations,mut negative)=(0usize,0usize,0usize);
    for factor in &base{
        assert_eq!(factor.scope.count_ones(),2);
        assert_eq!(factor.values.len(),4);
        for assignment in 0usize..4{
            let mut samples=[0u32;7];
            for (i,sample) in samples.iter_mut().enumerate(){
                let t=(i+1) as i64;
                let z=std::array::from_fn(|x|(0..2).fold(0,|a,y|{
                    if assignment&(1usize<<y)==0{a}else{
                        field.add(a,packet_field(field,2,x as i64,y as i64,t))
                    }
                }));
                *sample=packet_table_eval(field,&factor.values,z);
                assert_eq!(*sample,packet_table_polynomial(field,&factor.values,z));
                evaluations+=1;
            }
            // The degree is at most 2*(2*2-1)=6. Lagrange at nodes 1..7
            // gives alternating binomial weights at 0, without evaluating 0.
            let restore=|rows:&[u32;7]| rows.iter().zip(weights).enumerate().fold(0,|a,(i,(&v,w))|{
                let term=field.mul(v,w);
                if i%2==0{field.add(a,term)}else{field_sub(field,a,term)}
            });
            assert_eq!(restore(&samples),factor.values[assignment]);
            samples[0]=field.add(samples[0],1);
            assert_ne!(restore(&samples),factor.values[assignment]);
            negative+=1;
            recovered+=1;
        }
    }
    assert_eq!((recovered,evaluations,negative),(2288,16016,2288));
    println!("CIPC211_SOURCE_PACKET|tables=572|restored_rows={recovered}|nonzero_evaluations={evaluations}|corruption_rejected={negative}|prime=2147483647|degree=6|status=PASS");
}


// CIPC212: bounded scalar-ring tapered Hermite recovery. The connected
// networks below have four Boolean wires, partitioned into L=2 or L=4 packets.
fn hermite_mask(p:u32)->u128{assert!((1..128).contains(&p));(1u128<<p)-1}
fn hermite_inv(x:u128,p:u32)->u128{
    assert_eq!(x&1,1);
    let mut y=1u128;
    for _ in 0..7{y=y.wrapping_mul(2u128.wrapping_sub(x.wrapping_mul(y)));}
    y&hermite_mask(p)
}
fn hermite_product(a:&[u128],b:&[u128],n:usize,mask:u128)->Vec<u128>{
    let mut out=vec![0u128;n];
    for (i,&x) in a.iter().take(n).enumerate(){
        for (j,&y) in b.iter().take(n-i).enumerate(){
            out[i+j]=out[i+j].wrapping_add(x.wrapping_mul(y))&mask;
        }
    }
    out
}
fn hermite_valuation(x:i64)->u32{assert_ne!(x,0);x.unsigned_abs().trailing_zeros()}
fn hermite_odd(x:i64)->u128{(x/(1i64<<hermite_valuation(x))) as u128}
fn hermite_packet(l:i64,x:i64,y:i64,t:i64,n:usize,p:u32)->Vec<u128>{
    let mask=hermite_mask(p);
    let alpha=2*l;
    let d=packet_denominator(l);
    let dv=hermite_valuation(d);
    let mut shift=0;
    let mut poly=vec![1];
    for q in -l..l{
        if q==y-x{continue;}
        let v=if q==t{alpha.trailing_zeros()}else{hermite_valuation(t-q)};
        shift+=v;
        let unit=1i64<<v;
        let lin=[((t-q)/unit) as u128,(alpha/unit) as u128];
        poly=hermite_product(&poly,&lin,n,mask);
    }
    assert!(shift>=dv);
    let unit=hermite_inv(hermite_odd(d),p);
    for c in &mut poly{*c=(c.wrapping_mul(unit)<<(shift-dv))&mask;}
    poly
}
struct HermiteNode{t:i64,q:usize,valuation:i32}
struct HermitePlan{l:i64,m:usize,nodes:Vec<HermiteNode>,loss:u32}
impl HermitePlan{
    fn new(l:i64,m:usize,u:u32)->Self{
        let a=l.trailing_zeros();
        assert!(matches!(l,2|4)&&u>0&&u<=a&&m>=u as usize);
        let h=(3*m).div_ceil(u as usize);
        let qs:Vec<_>=(-l..l).filter(|&t|t!=0&&hermite_valuation(t)<u)
            .map(|t|(t,h*(u-hermite_valuation(t)) as usize)).collect();
        assert!(qs.iter().map(|&(_,q)|q).sum::<usize>()>m*(2*l-1) as usize);
        let nodes:Vec<_>=qs.iter().map(|&(t,q)|{
            let valuation=qs.iter().filter(|&&(s,_)|s!=t).map(|&(s,k)|
                k as i32*(hermite_valuation(s) as i32-hermite_valuation(t-s) as i32)).sum();
            HermiteNode{t,q,valuation}
        }).collect();
        let loss=nodes.iter().map(|n|(-n.valuation+
            (n.q as i32-1)*(a+1-hermite_valuation(n.t)) as i32).max(0) as u32).max().unwrap();
        // Check the sharper, exact multiplier loss against the paper's
        // conservative per-node additional precision budget.
        for n in &nodes{
            let d=(l as usize)>>hermite_valuation(n.t);
            assert!(loss as usize<=8*h*d+8*m*(a+1) as usize);
        }
        Self{l,m,nodes,loss}
    }
    fn jets(&self,left:&[u128],right:&[u128],p:u32)->Vec<Vec<u128>>{
        let size=(self.l as usize).pow(self.m as u32);
        assert_eq!((left.len(),right.len()),(size,size));
        let mask=hermite_mask(p);
        self.nodes.iter().map(|n|{
            let packets:Vec<_>=(0..self.l).flat_map(|x|(0..self.l).map(move |y|
                hermite_packet(self.l,x,y,n.t,n.q,p))).collect();
            // Apply one polynomial-valued packet on each axis, contracting
            // through the shared wiring rather than materializing a dense matrix.
            let mut state:Vec<Vec<u128>>=right.iter().map(|&v|{
                let mut poly=vec![0;n.q];poly[0]=v&mask;poly
            }).collect();
            for axis in 0..self.m{
                let stride=(self.l as usize).pow(axis as u32);
                let mut next=vec![vec![0u128;n.q];size];
                for (index,out) in next.iter_mut().enumerate(){
                    let x=(index/stride)%self.l as usize;
                    let base=index-x*stride;
                    for y in 0..self.l as usize{
                        let w=&packets[x*self.l as usize+y];
                        let term=hermite_product(w,&state[base+y*stride],n.q,mask);
                        for (a,b) in out.iter_mut().zip(term){*a=a.wrapping_add(b)&mask;}
                    }
                }
                state=next;
            }
            let mut out=vec![0u128;n.q];
            for (&v,poly) in left.iter().zip(state){
                for (a,b) in out.iter_mut().zip(poly){*a=a.wrapping_add(v.wrapping_mul(b))&mask;}
            }
            out
        }).collect()
    }
    fn recover(&self,jets:&[Vec<u128>],p:u32)->Result<u128,String>{
        if jets.len()!=self.nodes.len(){return Err("missing node".into());}
        let precision=p+self.loss;
        let mask=hermite_mask(precision);
        let mut sum=0u128;
        for (n,jet) in self.nodes.iter().zip(jets){
            if jet.len()!=n.q||jet.iter().any(|&v|v>mask){return Err("bad jet".into());}
            let mut inv_e=vec![0;n.q];inv_e[0]=1;
            let mut e_unit=1u128;
            let mut valuation=0i32;
            for s in self.nodes.iter().filter(|s|s.t!=n.t){
                let delta=n.t-s.t;
                let dv=hermite_valuation(delta);
                let c=((2*self.l) as u128>>dv).wrapping_mul(hermite_inv(hermite_odd(delta),precision))&mask;
                let ratio=hermite_odd(-s.t).wrapping_mul(hermite_inv(hermite_odd(delta),precision))&mask;
                let mut geometric=vec![1u128;n.q];
                for j in 1..n.q{geometric[j]=geometric[j-1].wrapping_mul(0u128.wrapping_sub(c))&mask;}
                for _ in 0..s.q{
                    inv_e=hermite_product(&inv_e,&geometric,n.q,mask);
                    e_unit=e_unit.wrapping_mul(ratio)&mask;
                }
                valuation+=s.q as i32*(hermite_valuation(s.t) as i32-dv as i32);
            }
            assert_eq!(valuation,n.valuation);
            let quotient=hermite_product(jet,&inv_e,n.q,mask);
            let eval_unit=hermite_odd(-n.t);
            let eval_v=hermite_valuation(n.t) as i32-(2*self.l).trailing_zeros() as i32;
            let mut unit=e_unit;
            for (j,&v) in quotient.iter().enumerate(){
                let shift=self.loss as i32+valuation+j as i32*eval_v;
                assert!(shift>=0);
                if (shift as u32)<precision{
                    let term=(v.wrapping_mul(unit)<<(shift as u32))&mask;
                    sum=sum.wrapping_add(term)&mask;
                }
                unit=unit.wrapping_mul(eval_unit)&mask;
            }
        }
        if sum&hermite_mask(self.loss)!=0{return Err("nonintegral recovery".into());}
        Ok(sum>>self.loss)
    }
}
#[test]
fn cipc212_tapered_hermite_controls(){
    for (l,m,u,loss,degree) in [(2,4,1,34,12),(4,2,2,33,14)]{
        let plan=HermitePlan::new(l,m,u);
        assert_eq!(plan.loss,loss);
        // Independent direct jets of an ordinary polynomial with negative
        // coordinates; no packet contraction used in this control.
        for d in 0..=degree{
            let p=32;
            let mask=hermite_mask(p+loss);
            let jets:Vec<_>=plan.nodes.iter().map(|n|{
                let mut poly=vec![1];
                for _ in 0..d{
                    poly=hermite_product(&poly,&[n.t as u128,(2*l) as u128],n.q,mask);
                }
                poly.resize(n.q,0);poly
            }).collect();
            assert_eq!(plan.recover(&jets,p),Ok(u128::from(d==0)));
        }
    }
}
#[test]
fn cipc212_source_network_recovery(){
    let Some(base)=crt_source() else{return;};
    let mut restored=0;
    let mut corrupted=0;
    let mut selected_factors=0;
    let mut connected=0;
    for center in 0..48{
        let bit=1u64<<center;
        let neighbors=base.iter().filter(|f|f.scope&bit!=0).fold(0u64,|s,f|s|f.scope)&!bit;
        assert!(neighbors.count_ones()>=3);
        let scope=scope_ids(neighbors).into_iter().take(3).fold(bit,|s,v|s|(1u64<<v));
        assert_eq!(scope.count_ones(),4);
        let factors:Vec<_>=base.iter().filter(|f|f.scope&scope==f.scope).collect();
        assert!(factors.len()>=3);
        selected_factors+=factors.len();
        connected+=1;
        let mut left=[1u128;16];
        let mut right=[1u128;16];
        let mut expected=0u128;
        for assignment in 0..16{
            let mut product=1u128;
            for (i,f) in factors.iter().enumerate(){
                let index=mod11_projection(scope,f.scope).iter().enumerate()
                    .fold(0,|a,(j,&v)|a|(((assignment>>j)&1)*v));
                let x=u128::from(f.values[index]);
                product*=x;
                if i%2==0{left[assignment]*=x;}else{right[assignment]*=x;}
            }
            expected+=product;
        }
        for (l,m,u,loss) in [(2,4,1,34),(4,2,2,33)]{
            let plan=HermitePlan::new(l,m,u);
            assert_eq!(plan.loss,loss);
            for p in [8,16,32]{
                let mut jets=plan.jets(&left,&right,p+loss);
                let target=expected&hermite_mask(p);
                assert_eq!(plan.recover(&jets,p),Ok(target));
                restored+=1;
                if p==16{
                    jets[0][0]=jets[0][0].wrapping_add(1)&hermite_mask(p+loss);
                    assert_ne!(plan.recover(&jets,p),Ok(target));
                    corrupted+=1;
                }
            }
        }
    }
    assert_eq!((connected,restored,corrupted),(48,288,96));
    println!("CIPC212_HERMITE|centered_networks={connected}|factor_occurrences={selected_factors}|packet_lengths=2,4|loss_bits=34,33|precisions=8,16,32|restored={restored}|corruption_rejected={corrupted}|status=PASS");
}


// CIPC213: unramified degree-four dyadic extension with residue field
// F_16 = F_2[X]/(X^4+X+1). All operations use integer coordinates.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct JetRing([u128;4]);
impl JetRing{
    fn scalar(v:u128)->Self{Self([v,0,0,0])}
    fn lift(i:usize)->Self{assert!(i<16);Self(std::array::from_fn(|j|((i>>j)&1) as u128))}
    fn add(self,b:Self,mask:u128)->Self{Self(std::array::from_fn(|i|self.0[i].wrapping_add(b.0[i])&mask))}
    fn sub(self,b:Self,mask:u128)->Self{Self(std::array::from_fn(|i|self.0[i].wrapping_sub(b.0[i])&mask))}
    fn mul(self,b:Self,mask:u128)->Self{
        let mut c=[0u128;7];
        for (i,&x) in self.0.iter().enumerate(){
            for (j,&y) in b.0.iter().enumerate(){c[i+j]=c[i+j].wrapping_add(x.wrapping_mul(y))&mask;}
        }
        for i in (4..7).rev(){
            let v=c[i];
            c[i-4]=c[i-4].wrapping_sub(v)&mask;
            c[i-3]=c[i-3].wrapping_sub(v)&mask;
        }
        Self([c[0],c[1],c[2],c[3]])
    }
    fn inverse(self,p:u32)->Option<Self>{
        let residue=Self(self.0.map(|x|x&1));
        if residue==Self::scalar(0){return None;}
        let mut y=Self::scalar(1);
        for _ in 0..14{y=y.mul(residue,1);}
        assert_eq!(residue.mul(y,1),Self::scalar(1));
        let mask=hermite_mask(p);
        for _ in 0..7{y=y.mul(Self::scalar(2).sub(self.mul(y,mask),mask),mask);}
        assert_eq!(self.mul(y,mask),Self::scalar(1));
        Some(y)
    }
}
fn ring_evaluate(coeffs:&[JetRing],z:JetRing,mask:u128)->JetRing{
    coeffs.iter().rev().fold(JetRing::scalar(0),|a,&b|a.mul(z,mask).add(b,mask))
}
struct JetInterpolation{nodes:Vec<JetRing>,inverses:Vec<Vec<JetRing>>,mask:u128}
impl JetInterpolation{
    fn new(n:usize,p:u32)->Self{
        assert!((1..=16).contains(&n));
        let mask=hermite_mask(p);
        let nodes:Vec<_>=(0..n).map(JetRing::lift).collect();
        let inverses=(0..n).map(|i|(0..i).map(|j|nodes[i].sub(nodes[j],mask).inverse(p).unwrap()).collect()).collect();
        Self{nodes,inverses,mask}
    }
    fn interpolate(&self,values:&[JetRing])->Vec<JetRing>{
        assert_eq!(values.len(),self.nodes.len());
        let n=values.len();
        let mut dd=values.to_vec();
        for k in 1..n{
            for i in (k..n).rev(){
                dd[i]=dd[i].sub(dd[i-1],self.mask).mul(self.inverses[i][i-k],self.mask);
            }
        }
        let mut poly=vec![dd[n-1]];
        for k in (0..n-1).rev(){
            let mut next=vec![JetRing::scalar(0);poly.len()+1];
            next[0]=dd[k];
            for (i,&v) in poly.iter().enumerate(){
                next[i]=next[i].sub(v.mul(self.nodes[k],self.mask),self.mask);
                next[i+1]=next[i+1].add(v,self.mask);
            }
            poly=next;
        }
        poly
    }
}
fn ring_packet(l:i64,x:i64,y:i64,t:i64,z:JetRing,p:u32)->JetRing{
    let mask=hermite_mask(p);
    let alpha=2*l;
    let d=packet_denominator(l);
    let dv=hermite_valuation(d);
    let mut shift=0;
    let mut product=JetRing::scalar(1);
    for q in -l..l{
        if q==y-x{continue;}
        let v=if q==t{alpha.trailing_zeros()}else{hermite_valuation(t-q)};
        shift+=v;
        let unit=1i64<<v;
        let lin=JetRing::scalar(((t-q)/unit) as u128&mask)
            .add(z.mul(JetRing::scalar((alpha/unit) as u128),mask),mask);
        product=product.mul(lin,mask);
    }
    assert!(shift>=dv);
    product.mul(JetRing::scalar((hermite_inv(hermite_odd(d),p)<<(shift-dv))&mask),mask)
}
fn ring_network(plan:&HermitePlan,left:&[u128],right:&[u128],t:i64,z:JetRing,p:u32)->JetRing{
    let size=(plan.l as usize).pow(plan.m as u32);
    assert_eq!((left.len(),right.len()),(size,size));
    let mask=hermite_mask(p);
    let packets:Vec<_>=(0..plan.l).flat_map(|x|(0..plan.l).map(move |y|ring_packet(plan.l,x,y,t,z,p))).collect();
    let mut state:Vec<_>=right.iter().map(|&v|JetRing::scalar(v&mask)).collect();
    for axis in 0..plan.m{
        let stride=(plan.l as usize).pow(axis as u32);
        let mut next=vec![JetRing::scalar(0);size];
        for (i,out) in next.iter_mut().enumerate(){
            let x=(i/stride)%plan.l as usize;
            let base=i-x*stride;
            for y in 0..plan.l as usize{
                *out=out.add(packets[x*plan.l as usize+y].mul(state[base+y*stride],mask),mask);
            }
        }
        state=next;
    }
    left.iter().zip(state).fold(JetRing::scalar(0),|a,(&v,b)|a.add(JetRing::scalar(v&mask).mul(b,mask),mask))
}
#[test]
fn cipc213_extension_ring_controls(){
    let mut inverse_checks=0;
    let mut difference_checks=0;
    let mut roundtrips=0;
    for p in [8,33,66]{
        let mask=hermite_mask(p);
        assert!(JetRing::scalar(2).inverse(p).is_none());
        for i in 1..16{
            let x=JetRing::lift(i).add(JetRing([2,4,6,8]),mask);
            assert_eq!(x.mul(x.inverse(p).unwrap(),mask),JetRing::scalar(1));
            inverse_checks+=1;
        }
        for i in 0..16{
            for j in 0..i{
                let x=JetRing::lift(i).sub(JetRing::lift(j),mask);
                assert_eq!(x.mul(x.inverse(p).unwrap(),mask),JetRing::scalar(1));
                difference_checks+=1;
            }
        }
        for n in 1..=16{
            let plan=JetInterpolation::new(n,p);
            let poly:Vec<_>=(0..n).map(|i|JetRing(std::array::from_fn(|j|
                ((i+1) as u128*(j+3) as u128+7)&mask))).collect();
            let values:Vec<_>=plan.nodes.iter().map(|&z|ring_evaluate(&poly,z,mask)).collect();
            assert_eq!(plan.interpolate(&values),poly);
            roundtrips+=1;
        }
    }
    assert_eq!((inverse_checks,difference_checks,roundtrips),(45,360,48));
    println!("CIPC213_RING|degree=4|residue_field=16|inverse_checks={inverse_checks}|unit_differences={difference_checks}|polynomial_roundtrips={roundtrips}|status=PASS");
}
#[test]
fn cipc213_source_evaluation_interpolation(){
    let Some(base)=crt_source() else{return;};
    let mut evaluations=0;
    let mut coefficient_checks=0;
    let mut restores=0;
    let mut corruption=0;
    let mut selected_factors=0;
    for center in 0..48{
        let bit=1u64<<center;
        let neighbors=base.iter().filter(|f|f.scope&bit!=0).fold(0u64,|s,f|s|f.scope)&!bit;
        let scope=scope_ids(neighbors).into_iter().take(3).fold(bit,|s,v|s|(1u64<<v));
        assert_eq!(scope.count_ones(),4);
        let factors:Vec<_>=base.iter().filter(|f|f.scope&scope==f.scope).collect();
        selected_factors+=factors.len();
        let mut left=[1u128;16];
        let mut right=[1u128;16];
        let mut expected=0u128;
        for assignment in 0..16{
            let mut product=1u128;
            for (i,f) in factors.iter().enumerate(){
                let index=mod11_projection(scope,f.scope).iter().enumerate()
                    .fold(0,|a,(j,&v)|a|(((assignment>>j)&1)*v));
                let x=u128::from(f.values[index]);
                product*=x;
                if i%2==0{left[assignment]*=x;}else{right[assignment]*=x;}
            }
            expected+=product;
        }
        for (l,m,u,degree) in [(2,4,1,12),(4,2,2,14)]{
            let plan=HermitePlan::new(l,m,u);
            for p in [16,32]{
                let precision=p+plan.loss;
                let mask=hermite_mask(precision);
                let interpolation=JetInterpolation::new(degree+1,precision);
                let reference=plan.jets(&left,&right,precision);
                let mut jets=Vec::new();
                for (node,expected_jet) in plan.nodes.iter().zip(&reference){
                    let values:Vec<_>=interpolation.nodes.iter().map(|&z|
                        ring_network(&plan,&left,&right,node.t,z,precision)).collect();
                    evaluations+=values.len();
                    let poly=interpolation.interpolate(&values);
                    assert!(poly.iter().all(|v|v.0[1..]==[0,0,0]));
                    let jet:Vec<_>=(0..node.q).map(|i|poly.get(i).map_or(0,|v|v.0[0])).collect();
                    assert_eq!(&jet,expected_jet);
                    coefficient_checks+=jet.len();
                    jets.push(jet);
                    // A changed sample must alter the unique interpolant.
                    let mut altered=values;
                    altered[0]=altered[0].add(JetRing::scalar(1),mask);
                    assert_ne!(interpolation.interpolate(&altered),poly);
                    corruption+=1;
                }
                assert_eq!(plan.recover(&jets,p),Ok(expected&hermite_mask(p)));
                restores+=1;
            }
        }
    }
    assert_eq!((selected_factors,evaluations,coefficient_checks,restores,corruption),(234,11136,5184,192,768));
    println!("CIPC213_SOURCE|networks=48|factor_occurrences={selected_factors}|extension_degree=4|evaluations={evaluations}|jet_coefficients={coefficient_checks}|restores={restores}|changed_samples={corruption}|status=PASS");
}


// CIPC214: bounded L=2 collision packing and one exact child split.
// Each original pair factor is a row vertex, each shared Boolean variable
// is a column equality vertex. Each incidence is one real edge/port.
// Small networks use r=2, a=1; the asymptotic packing hypotheses are
// deliberately not asserted.
#[derive(Clone,Copy)]
struct CollisionEdge { row:usize, col:usize, axis:usize }
struct CollisionPlan {
    edges:Vec<CollisionEdge>, row_labels:Vec<u8>, col_labels:[u8;4],
    packets:Vec<[Option<usize>;2]>, locations:Vec<(usize,usize)>,
    pairs:Vec<[usize;2]>,
}
fn collision_agreement(a:usize,b:usize,labels:&[Option<u8>])->u64{
    if a==b{return 2;}
    match (labels[a],labels[b]){
        (Some(x),Some(y))=>2*u64::from(x==y),
        _=>1,
    }
}
fn collision_score(edges:&[CollisionEdge],rows:&[Option<u8>],cols:&[Option<u8>])->u64{
    edges.iter().flat_map(|a|edges.iter().map(move |b|(a,b)))
        .map(|(a,b)|collision_agreement(a.row,b.row,rows)*collision_agreement(a.col,b.col,cols)).sum()
}
fn collision_label(edges:&[CollisionEdge],n:usize)->(Vec<u8>,[u8;4]){
    let mut rows=vec![None;n];
    let mut cols=[None;4];
    let initial=collision_score(edges,&rows,&cols);
    let mut old=initial;
    for i in 0..n+4{
        let mut scores=[0u64;2];
        for (label,score) in scores.iter_mut().enumerate(){
            if i<n{rows[i]=Some(label as u8);}else{cols[i-n]=Some(label as u8);}
            *score=collision_score(edges,&rows,&cols);
        }
        assert_eq!(scores[0]+scores[1],2*old);
        let label=u8::from(scores[1]<scores[0]);
        if i<n{rows[i]=Some(label);}else{cols[i-n]=Some(label);}
        old=scores[usize::from(label)];
    }
    assert!(old<=initial);
    (rows.into_iter().map(Option::unwrap).collect(),cols.map(Option::unwrap))
}
impl CollisionPlan{
    fn compile(pairs:Vec<[usize;2]>)->Self{
        let edges:Vec<_>=pairs.iter().enumerate().flat_map(|(row,cols)|
            cols.iter().enumerate().map(move |(axis,&col)|CollisionEdge{row,col,axis})).collect();
        let (row_labels,col_labels)=collision_label(&edges,pairs.len());
        let mut buckets:[Vec<usize>;4]=std::array::from_fn(|_|Vec::new());
        for (i,e) in edges.iter().enumerate(){
            buckets[2*usize::from(row_labels[e.row])+usize::from(col_labels[e.col])].push(i);
        }
        let h=buckets.iter().map(Vec::len).max().unwrap().div_ceil(2)*2;
        let mut packets=Vec::new();
        // Equal symbol pairs use both slots as copies. Mixed pairs have
        // row/column labels (0,1) at bit 0, and (1,0) at bit 1.
        for &class in &[0,3]{
            for i in (0..h).step_by(2){
                packets.push([buckets[class].get(i).copied(),buckets[class].get(i+1).copied()]);
            }
        }
        for i in 0..h{packets.push([buckets[1].get(i).copied(),buckets[2].get(i).copied()]);}
        assert_eq!(packets.len(),2*h);
        let mut locations=vec![(usize::MAX,usize::MAX);edges.len()];
        for (k,packet) in packets.iter().enumerate(){
            let mut label_pair=None;
            for (slot,&id) in packet.iter().enumerate(){
                if let Some(id)=id{
                    assert_eq!(locations[id].0,usize::MAX);
                    locations[id]=(k,slot);
                    let e=edges[id];
                    let (a,b)=(row_labels[e.row],col_labels[e.col]);
                    let unordered=(a.min(b),a.max(b));
                    if let Some(pair)=label_pair{assert_eq!(pair,unordered);}
                    label_pair=Some(unordered);
                    if a!=b{assert_eq!((a as usize,b as usize),(slot,1-slot));}
                }
            }
        }
        assert!(locations.iter().all(|&(k,s)|k<packets.len()&&s<2));
        Self{edges,row_labels,col_labels,packets,locations,pairs}
    }
    fn row_forms(&self,assignment:usize,w:&[[u64;2];2],local:bool,mask:u64)->Vec<u64>{
        self.edges.iter().enumerate().map(|(id,e)|{
            let (packet,slot)=self.locations[id];
            self.packets[packet].iter().enumerate().filter_map(|(y,&column)|column.map(|c|(y,c)))
                .filter(|&(_,c)|!local||self.row_labels[e.row]==self.col_labels[self.edges[c].col])
                .fold(0u64,|a,(y,c)|a.wrapping_add(w[slot][y]*((assignment>>self.edges[c].col)&1) as u64)&mask)
        }).collect()
    }
    fn direct(&self,tables:&[&BoundFactor],w:&[[u64;2];2],p:u32)->u64{
        let mask=dyadic_mask(p);
        (0usize..16).fold(0u64,|sum,assignment|{
            let forms=self.row_forms(assignment,w,false,mask);
            let prod=tables.iter().enumerate().fold(1u64,|prod,(row,f)|{
                let val=(0usize..4).fold(0u64,|s,y|{
                    let mut term=u64::from(f.values[y]);
                    for axis in 0..2{
                        let x=forms[2*row+axis];
                        let a=if y&(1<<axis)!=0{x}else{1u64.wrapping_sub(x)&mask};
                        term=dyadic_mul(term,a,p);
                    }
                    s.wrapping_add(term)&mask
                });
                dyadic_mul(prod,val,p)
            });
            sum.wrapping_add(prod)&mask
        })
    }
    fn child(&self,tables:&[&BoundFactor],w:&[[u64;2];2],p:u32,
             group:u8,selected:u64)->u64{
        let mask=dyadic_mask(p);
        let cols=self.col_labels.iter().enumerate().filter(|&(_,g)|*g==group)
            .fold(0usize,|a,(i,_)|a|(1usize<<i));
        (0usize..16).filter(|&assignment|assignment&!cols==0).fold(0u64,|sum,assignment|{
            // Source-side mode L_Z(X)=X_y for L=2: every tile has j=0.
            if self.edges.iter().enumerate().any(|(i,e)|
                selected&(1u64<<i)!=0&&self.col_labels[e.col]==group&&assignment&(1<<e.col)==0){
                return sum;
            }
            let forms=self.row_forms(assignment,w,true,mask);
            let product=tables.iter().enumerate().filter(|&(row,_)|self.row_labels[row]==group)
                .fold(1u64,|prod,(row,f)|{
                    let val=(0usize..4).fold(0u64,|s,y|{
                        let mut term=u64::from(f.values[y]);
                        for axis in 0..2{
                            let id=2*row+axis;
                            assert_eq!(self.edges[id].axis,axis);
                            let value=if selected&(1u64<<id)!=0{
                                let (_,slot)=self.locations[id];
                                let a=w[slot][slot];
                                if y&(1<<axis)!=0{a}else{0u64.wrapping_sub(a)&mask}
                            }else{
                                let x=forms[id];
                                if y&(1<<axis)!=0{x}else{1u64.wrapping_sub(x)&mask}
                            };
                            term=dyadic_mul(term,value,p);
                        }
                        s.wrapping_add(term)&mask
                    });
                    dyadic_mul(prod,val,p)
                });
            sum.wrapping_add(product)&mask
        })
    }
    fn split(&self,tables:&[&BoundFactor],w:&[[u64;2];2],p:u32)->(u64,usize,usize,u64){
        let mask=dyadic_mask(p);
        let crossings:Vec<_>=self.edges.iter().enumerate().filter_map(|(i,e)|
            (self.row_labels[e.row]!=self.col_labels[e.col]).then_some(i)).collect();
        assert!(crossings.len()<usize::BITS as usize);
        for &i in &crossings{
            let (_,s)=self.locations[i];
            assert_eq!(w[s][s]&1,0);
        }
        // In L=2 and i=0 all nonconstant tile modes vanish (j=0).
        // Each remaining mode targets exactly one affine row factor, so
        // beta=0 or 1. A subset of >=p crossing modes has coefficient 0.
        let mut sum=0;
        let mut visited=0;
        let mut omitted=0;
        let mut zero_only=0;
        for bits in 0usize..1usize<<crossings.len(){
            if bits.count_ones()>=p{omitted+=1;continue;}
            let selected=crossings.iter().enumerate().fold(0u64,|a,(i,&v)|a|((((bits>>i)&1) as u64)<<v));
            let value=dyadic_mul(self.child(tables,w,p,0,selected),self.child(tables,w,p,1,selected),p);
            if bits==0{zero_only=value;}
            sum=(sum+value)&mask;
            visited+=1;
        }
        (sum,visited,omitted,zero_only)
    }
}
#[test]
fn cipc214_source_collision_child_identity(){
    let Some(base)=crt_source() else{return;};
    let(mut occurrences,mut ports,mut packets,mut evaluations,mut tuples,mut omitted,mut necessary)=(0usize,0usize,0usize,0usize,0usize,0usize,0usize);
    for center in 0..48{
        let bit=1u64<<center;
        let neighbors=base.iter().filter(|f|f.scope&bit!=0).fold(0u64,|s,f|s|f.scope)&!bit;
        let scope=scope_ids(neighbors).into_iter().take(3).fold(bit,|s,v|s|(1u64<<v));
        let vars=scope_ids(scope);
        let factors:Vec<_>=base.iter().filter(|f|f.scope&scope==f.scope).collect();
        let pairs:Vec<[usize;2]>=factors.iter().map(|f|scope_ids(f.scope).iter()
            .map(|v|vars.binary_search(v).unwrap()).collect::<Vec<_>>().try_into().unwrap()).collect();
        let plan=CollisionPlan::compile(pairs);
        assert_eq!(plan.pairs.len(),factors.len());
        occurrences+=factors.len();
        ports+=plan.edges.len();
        packets+=plan.packets.len();
        let origin=[[1,0],[0,1]];
        let expected=(0usize..16).map(|a|factors.iter().zip(&plan.pairs)
            .map(|(f,vs)|u64::from(f.values[((a>>vs[0])&1)|(((a>>vs[1])&1)<<1)])).product::<u64>()).sum::<u64>();
        assert_eq!(plan.direct(&factors,&origin,32),expected&dyadic_mask(32));
        for p in [3u32,4]{
            for t in [-1i64,1]{
                for z in [0i64,1]{
                    let w=std::array::from_fn(|x|std::array::from_fn(|y|packet_dyadic(2,x as i64,y as i64,t,z,p)));
                    if z==0{assert_eq!((w[0][0],w[1][1]),(0,0));}
                    let (actual,n,skip,zero)=plan.split(&factors,&w,p);
                    assert_eq!(actual,plan.direct(&factors,&w,p));
                    evaluations+=1;
                    tuples+=n;
                    omitted+=skip;
                    necessary+=usize::from(actual!=zero);
                }
            }
        }
    }
    assert_eq!((occurrences,ports,evaluations),(234,468,384));
    assert!(omitted>0);
    assert!(necessary>0);
    println!("CIPC214_COLLISION|networks=48|factor_occurrences={occurrences}|real_edges={ports}|packets={packets}|child_identity_checks={evaluations}|retained_mode_tuples={tuples}|omitted_mode_tuples={omitted}|nonlocal_terms_needed={necessary}|status=PASS");
}


// CIPC215: L=4 packets with a fixed equal second label coordinate.
// The first coordinate uses CIPC214's conditional-expectation labels.
// Nonconstant tile modes are evaluated over CIPC213's extension ring.
struct WideCollision {
    edges:Vec<CollisionEdge>, rows:Vec<u8>, cols:[u8;4],
    packets:Vec<[Option<usize>;4]>, locations:Vec<(usize,usize)>,
}
impl WideCollision {
    fn compile(pairs:&[[usize;2]])->Self{
        let edges:Vec<_>=pairs.iter().enumerate().flat_map(|(row,cols)|
            cols.iter().enumerate().map(move |(axis,&col)|CollisionEdge{row,col,axis})).collect();
        let (rows,cols)=collision_label(&edges,pairs.len());
        let mut buckets:[Vec<usize>;4]=std::array::from_fn(|_|Vec::new());
        for (i,e) in edges.iter().enumerate(){
            buckets[2*usize::from(rows[e.row])+usize::from(cols[e.col])].push(i);
        }
        let h=buckets.iter().map(Vec::len).max().unwrap().div_ceil(4)*4;
        let mut packets=Vec::new();
        for class in [0,3]{
            for i in (0..h).step_by(4){
                packets.push(std::array::from_fn(|j|buckets[class].get(i+j).copied()));
            }
        }
        for i in (0..h).step_by(2){
            packets.push(std::array::from_fn(|j|buckets[1+j%2].get(i+j/2).copied()));
        }
        assert_eq!(packets.len(),h);
        let mut locations=vec![(usize::MAX,usize::MAX);edges.len()];
        for (k,packet) in packets.iter().enumerate(){
            let mut pair=None;
            for (slot,&id) in packet.iter().enumerate(){
                if let Some(id)=id{
                    assert_eq!(locations[id].0,usize::MAX);
                    locations[id]=(k,slot);
                    let e=edges[id];
                    let (a,b)=(rows[e.row],cols[e.col]);
                    let v=(a.min(b),a.max(b));
                    if let Some(old)=pair{assert_eq!(old,v);}
                    pair=Some(v);
                    if a!=b{assert_eq!((usize::from(a),usize::from(b)),(slot%2,1-slot%2));}
                }
            }
        }
        assert!(locations.iter().all(|&(k,s)|k<packets.len()&&s<4));
        Self{edges,rows,cols,packets,locations}
    }
}
#[derive(Clone)]
struct WideMode{source:u8,target:u8,columns:Vec<(usize,u128)>,weight:u32,power:u32}
type ModePoly=BTreeMap<Vec<usize>,JetRing>;
fn ring_zero()->JetRing{JetRing::scalar(0)}
fn wide_acc(out:&mut ModePoly,k:Vec<usize>,v:JetRing,mask:u128){
    if v!=ring_zero(){let x=out.entry(k).or_insert(ring_zero());*x=x.add(v,mask);}
}
fn wide_mul(a:&ModePoly,b:&ModePoly,modes:&[WideMode],p:u32)->ModePoly{
    let mask=hermite_mask(p);
    let mut out=ModePoly::new();
    for (i,&x) in a{
        for (j,&y) in b{
            let mut k=i.clone();k.extend(j);k.sort_unstable();
            if k.iter().map(|&v|modes[v].weight).sum::<u32>()<p{
                wide_acc(&mut out,k,x.mul(y,mask),mask);
            }
        }
    }
    out.retain(|_,v|*v!=ring_zero());
    out
}
fn wide_linear_product(a:&ModePoly,b:&ModePoly,f:&BoundFactor,modes:&[WideMode],p:u32)->ModePoly{
    let mask=hermite_mask(p);
    let [v0,v1,v2,v3]:[u32;4]=f.values.as_slice().try_into().unwrap();
    let coeffs=[i64::from(v0),i64::from(v1)-i64::from(v0),i64::from(v2)-i64::from(v0),
        i64::from(v3)+i64::from(v0)-i64::from(v1)-i64::from(v2)];
    let mut out=ModePoly::new();
    wide_acc(&mut out,vec![],JetRing::scalar(coeffs[0] as u128&mask),mask);
    for (poly,c) in [(a.clone(),coeffs[1]),(b.clone(),coeffs[2]),(wide_mul(a,b,modes,p),coeffs[3])]{
        for (k,v) in poly{wide_acc(&mut out,k,v.mul(JetRing::scalar(c as u128&mask),mask),mask);}
    }
    out.retain(|_,v|*v!=ring_zero());
    out
}
struct WideEvaluation<'a>{
    plan:&'a WideCollision, w:[[JetRing;4];4], modes:Vec<WideMode>,
    coefficients:Vec<Vec<(usize,JetRing)>>, p:u32,
}
impl<'a> WideEvaluation<'a>{
    fn new(plan:&'a WideCollision,t:i64,z:JetRing,p:u32)->Self{
        assert!(t&1!=0);
        let mask=hermite_mask(p);
        let w=std::array::from_fn(|x|std::array::from_fn(|y|ring_packet(4,x as i64,y as i64,t,z,p)));
        let mut modes=Vec::new();
        let mut coefficients=vec![Vec::new();plan.edges.len()];
        for packet in &plan.packets{
            for y0 in 0..2{
                let columns:Vec<_>=(y0..4).step_by(2).filter_map(|y|packet[y].map(|id|(plan.edges[id].col,y/2))).collect();
                let Some(&(col,_))=columns.first() else{continue;};
                let source=plan.cols[col];
                if !columns.iter().all(|&(c,_)|plan.cols[c]==source){panic!("tile group mismatch");}
                for b in 0..p.saturating_sub(3){
                    let mut col_weights=Vec::new();
                    for &(c,j) in &columns{let v=(j as u128).pow(b);if v!=0{col_weights.push((c,v));}}
                    if col_weights.is_empty(){continue;}
                    let id=modes.len();
                    let mut used=false;
                    for (x,&edge) in packet.iter().enumerate(){
                        let Some(e)=edge else{continue;};
                        if plan.rows[plan.edges[e].row]==source{continue;}
                        assert_eq!(x%2,y0);
                        // t-y0+x is odd. The packet prefactor has v2>=3.
                        let denom=JetRing::scalar((t-y0 as i64+x as i64) as u128&mask)
                            .add(z.mul(JetRing::scalar(8),mask),mask);
                        let ratio=JetRing::scalar(2).mul(denom.inverse(p).unwrap(),mask);
                        let mut c=w[x][y0];
                        for _ in 0..b{c=c.mul(ratio,mask);}
                        assert!(c.0.iter().all(|v|v&hermite_mask(3+b)==0));
                        if c!=ring_zero(){coefficients[e].push((id,c));used=true;}
                    }
                    if used{modes.push(WideMode{source,target:1-source,columns:col_weights,weight:3+b,power:b});}
                }
            }
        }
        // Verify every crossing matrix entry from the tile expansion,
        // independently of the group contractions and coefficient extraction.
        for (e,row) in plan.edges.iter().enumerate(){
            let (k,x)=plan.locations[e];
            for (y,&col) in plan.packets[k].iter().enumerate(){
                let Some(col)=col else{continue;};
                let v=plan.edges[col].col;
                if plan.rows[row.row]==plan.cols[v]{continue;}
                let mut expected=ring_zero();
                // Per-tile coefficient depends only on slot; use j^b.
                for &(id,c) in &coefficients[e]{
                    let m=&modes[id];
                    if y%2==x%2{
                        expected=expected.add(c.mul(JetRing::scalar(((y/2) as u128).pow(m.power)),mask),mask);
                    }
                }
                assert_eq!(expected,w[x][y]);
            }
        }
        Self{plan,w,modes,coefficients,p}
    }
    fn forms(&self,assignment:usize,local:bool)->Vec<JetRing>{
        let mask=hermite_mask(self.p);
        self.plan.edges.iter().enumerate().map(|(i,e)|{
            let (k,x)=self.plan.locations[i];
            self.plan.packets[k].iter().enumerate().filter_map(|(y,&v)|v.map(|v|(y,self.plan.edges[v].col)))
                .filter(|&(_,c)|(!local||self.plan.rows[e.row]==self.plan.cols[c])&&(assignment>>c)&1==1)
                .fold(ring_zero(),|a,(y,_)|a.add(self.w[x][y],mask))
        }).collect()
    }
    fn direct(&self,tables:&[&BoundFactor])->JetRing{
        let mask=hermite_mask(self.p);
        (0..16).fold(ring_zero(),|sum,assignment|{
            let x=self.forms(assignment,false);
            let product=tables.iter().enumerate().fold(JetRing::scalar(1),|a,(row,f)|{
                let mut q=ring_zero();
                for y in 0..4{
                    let mut v=JetRing::scalar(u128::from(f.values[y]));
                    for axis in 0..2{
                        let u=x[2*row+axis];
                        v=v.mul(if y>>axis&1==1{u}else{JetRing::scalar(1).sub(u,mask)},mask);
                    }
                    q=q.add(v,mask);
                }
                a.mul(q,mask)
            });
            sum.add(product,mask)
        })
    }
    fn group_polynomials(&self,tables:&[&BoundFactor],g:u8)->Vec<(usize,ModePoly)>{
        let mask=hermite_mask(self.p);
        let columns=self.plan.cols.iter().enumerate().filter(|&(_,v)|*v==g)
            .fold(0usize,|a,(i,_)|a|(1<<i));
        (0..16).filter(|&a|a&!columns==0).map(|a|{
            let forms=self.forms(a,true);
            let linear:Vec<_>=forms.into_iter().zip(&self.coefficients).map(|(constant,coeffs)|{
                let mut p=ModePoly::new();
                wide_acc(&mut p,vec![],constant,mask);
                for &(id,v) in coeffs{wide_acc(&mut p,vec![id],v,mask);}
                p
            }).collect();
            let mut product=ModePoly::from([(vec![],JetRing::scalar(1))]);
            for (row,f) in tables.iter().enumerate().filter(|&(r,_)|self.plan.rows[r]==g){
                let p=wide_linear_product(&linear[2*row],&linear[2*row+1],f,&self.modes,self.p);
                product=wide_mul(&product,&p,&self.modes,self.p);
            }
            (a,product)
        }).collect()
    }
    fn child(&self,g:u8,polys:&[(usize,ModePoly)],incoming:&[usize],outgoing:&[usize])->JetRing{
        let mask=hermite_mask(self.p);
        assert!(incoming.iter().all(|&i|self.modes[i].target==g));
        assert!(outgoing.iter().all(|&i|self.modes[i].source==g));
        polys.iter().fold(ring_zero(),|sum,(a,poly)|{
            let Some(&v)=poly.get(incoming) else{return sum;};
            let v=outgoing.iter().fold(v,|v,&i|{
                let z=self.modes[i].columns.iter().filter(|&&(c,_)|(a>>c)&1==1)
                    .map(|&(_,w)|w).sum::<u128>();
                v.mul(JetRing::scalar(z&mask),mask)
            });
            sum.add(v,mask)
        })
    }
    fn split(&self,tables:&[&BoundFactor])->(JetRing,JetRing,usize,usize,usize){
        let mask=hermite_mask(self.p);
        let groups=[self.group_polynomials(tables,0),self.group_polynomials(tables,1)];
        let keys=groups.each_ref().map(|rows|rows.iter().flat_map(|(_,p)|p.keys().cloned()).collect::<BTreeSet<_>>());
        let mut total=ring_zero();
        let mut constant_only=ring_zero();
        let(mut kept,mut omitted,mut nonconstant)=(0,0,0);
        for a in &keys[0]{
            for b in &keys[1]{
                if a.iter().chain(b).map(|&i|self.modes[i].weight).sum::<u32>()>=self.p{
                    omitted+=1;continue;
                }
                let v=self.child(0,&groups[0],a,b).mul(self.child(1,&groups[1],b,a),mask);
                total=total.add(v,mask);
                kept+=1;
                if a.iter().chain(b).any(|&i|self.modes[i].power>0){
                    nonconstant+=usize::from(v!=ring_zero());
                }else{constant_only=constant_only.add(v,mask);}
            }
        }
        (total,constant_only,kept,omitted,nonconstant)
    }
}
#[test]
fn cipc215_wide_extension_child_identity(){
    let Some(base)=crt_source() else{return;};
    let(mut networks,mut occurrences,mut packets,mut checks,mut kept,mut omitted,mut nonconstant,mut necessary)=(0,0,0,0,0,0,0,0);
    let mut scalar_necessary=0;
    for center in 0..48{
        let bit=1u64<<center;
        let neighbors=base.iter().filter(|f|f.scope&bit!=0).fold(0u64,|s,f|s|f.scope)&!bit;
        let scope=scope_ids(neighbors).into_iter().take(3).fold(bit,|s,v|s|(1u64<<v));
        let vars=scope_ids(scope);
        let tables:Vec<_>=base.iter().filter(|f|f.scope&scope==f.scope).collect();
        let pairs:Vec<[usize;2]>=tables.iter().map(|f|scope_ids(f.scope).iter()
            .map(|v|vars.binary_search(v).unwrap()).collect::<Vec<_>>().try_into().unwrap()).collect();
        let plan=WideCollision::compile(&pairs);
        networks+=1;occurrences+=tables.len();packets+=plan.packets.len();
        for p in [5u32,7]{
            for t in [-1i64,1]{
                for z in [JetRing::lift(1),JetRing::lift(2)]{
                    let e=WideEvaluation::new(&plan,t,z,p);
                    let (v,constant,a,b,c)=e.split(&tables);
                    assert_eq!(v,e.direct(&tables));
                    kept+=a;omitted+=b;nonconstant+=c;necessary+=usize::from(v!=constant);checks+=1;
                    if z==JetRing::lift(1){scalar_necessary+=usize::from(v!=constant);}
                }
            }
        }
    }
    assert_eq!((networks,occurrences,packets,checks,scalar_necessary),(48,234,192,384,58));
    assert!(nonconstant>0);
    assert!(necessary>0);
    println!("CIPC215_WIDE|networks={networks}|factor_occurrences={occurrences}|packets={packets}|packet_length=4|extension_degree=4|checks={checks}|kept={kept}|omitted={omitted}|nonconstant_terms={nonconstant}|nonconstant_needed={necessary}|scalar_needed={scalar_necessary}|status=PASS");
}


// CIPC216: generic bounded bipartite tensors and two levels of actual
// Cauchy/Hermite recursion. Tensor entries are canonically lifted from
// their creation precision; children are new immutable tensor networks.
#[derive(Clone)]
struct RecursiveVertex{ports:Vec<usize>,entries:Vec<JetRing>}
struct RecursiveNetwork{left:Vec<RecursiveVertex>,right:Vec<RecursiveVertex>,edges:usize}
impl RecursiveNetwork{
    fn owners(vertices:&[RecursiveVertex],edges:usize)->Vec<usize>{
        let mut owner=vec![usize::MAX;edges];
        for (v,t) in vertices.iter().enumerate(){
            assert_eq!(t.entries.len(),1usize<<t.ports.len());
            for &e in &t.ports{
                assert_eq!(owner[e],usize::MAX);
                owner[e]=v;
            }
        }
        assert!(owner.iter().all(|&x|x<vertices.len()));
        owner
    }
    fn direct(&self,p:u32)->JetRing{
        let mask=hermite_mask(p);
        (0..1usize<<self.edges).fold(ring_zero(),|sum,a|{
            let product=self.left.iter().chain(&self.right).fold(JetRing::scalar(1),|v,t|{
                let row=t.ports.iter().enumerate().fold(0,|s,(i,&e)|s|(((a>>e)&1)<<i));
                v.mul(t.entries[row],mask)
            });
            sum.add(product,mask)
        })
    }
}
struct RecursivePacking{
    row:Vec<u8>,col:Vec<u8>,packets:Vec<[Option<usize>;2]>,
}
impl RecursivePacking{
    fn compile(net:&RecursiveNetwork)->Self{
        let row_owner=RecursiveNetwork::owners(&net.left,net.edges);
        let col_owner=RecursiveNetwork::owners(&net.right,net.edges);
        let n=net.left.len()+net.right.len();
        assert!(n<16&&net.edges<=4);
        // Exhaustive bounded balancing: minimize maximum child port count,
        // then squared pair-label loads. This is not the large-s packing lemma.
        let mut best=None;
        for labels in 0..1usize<<n{
            let mut load=[0usize;4];
            for (&r,&c) in row_owner.iter().zip(&col_owner){
                let a=(labels>>r)&1;
                let b=(labels>>(net.left.len()+c))&1;
                load[2*a+b]+=1;
            }
            let g0=2*load[0]+load[1]+load[2];
            let g1=2*net.edges-g0;
            let key=(g0.max(g1),load.iter().map(|v|v*v).sum::<usize>(),labels);
            if best.map_or(true,|old|key<old){best=Some(key);}
        }
        let (max_ports,_,labels)=best.unwrap();
        assert!(max_ports<=4,"bounded child port limit");
        let row:Vec<_>=row_owner.iter().map(|&i|((labels>>i)&1) as u8).collect();
        let col:Vec<_>=col_owner.iter().map(|&i|((labels>>(net.left.len()+i))&1) as u8).collect();
        let mut classes:[Vec<usize>;4]=std::array::from_fn(|_|Vec::new());
        for (i,(&a,&b)) in row.iter().zip(&col).enumerate(){classes[usize::from(2*a+b)].push(i);}
        let mut packets=Vec::new();
        for class in [0,3]{
            for q in classes[class].chunks(2){packets.push([Some(q[0]),q.get(1).copied()]);}
        }
        for i in 0..classes[1].len().max(classes[2].len()){
            packets.push([classes[1].get(i).copied(),classes[2].get(i).copied()]);
        }
        let mut seen=vec![false;net.edges];
        for packet in &packets{
            let mut pair=None;
            for (slot,&edge) in packet.iter().enumerate(){
                if let Some(e)=edge{
                    assert!(!seen[e]);seen[e]=true;
                    let (a,b)=(row[e],col[e]);
                    let unordered=(a.min(b),a.max(b));
                    if let Some(old)=pair{assert_eq!(old,unordered);}
                    pair=Some(unordered);
                    if a!=b{assert_eq!((usize::from(a),usize::from(b)),(slot,1-slot));}
                }
            }
        }
        assert!(seen.into_iter().all(|b|b));
        Self{row,col,packets}
    }
    fn direct_deformed(&self,net:&RecursiveNetwork,w:&[[JetRing;2];2],p:u32)->JetRing{
        let mask=hermite_mask(p);
        let table_product=|vertices:&[RecursiveVertex],bits:usize|{
            vertices.iter().fold(JetRing::scalar(1),|v,t|{
                let row=t.ports.iter().enumerate().fold(0,|s,(i,&e)|s|(((bits>>e)&1)<<i));
                v.mul(t.entries[row],mask)
            })
        };
        let size=1usize<<net.edges;
        let mut sum=ring_zero();
        for x in 0..size{
            let right=table_product(&net.right,x);
            let mut forms=vec![ring_zero();net.edges];
            for packet in &self.packets{
                for (i,&e) in packet.iter().enumerate(){
                    if let Some(e)=e{
                        forms[e]=packet.iter().enumerate().filter_map(|(j,&c)|c.map(|c|(j,c)))
                            .filter(|&(_,c)|(x>>c)&1==1)
                            .fold(ring_zero(),|a,(j,_)|a.add(w[i][j],mask));
                    }
                }
            }
            // Sum row tensors over their own independent local indices.
            // This is ordinary multilinear evaluation, with no mode split.
            let left=net.left.iter().fold(JetRing::scalar(1),|a,t|{
                let value=t.entries.iter().enumerate().fold(ring_zero(),|sum,(row,&v)|{
                    let term=t.ports.iter().enumerate().fold(v,|product,(i,&e)|{
                        let f=if (row>>i)&1==1{forms[e]}else{JetRing::scalar(1).sub(forms[e],mask)};
                        product.mul(f,mask)
                    });
                    sum.add(term,mask)
                });
                a.mul(value,mask)
            });
            sum=sum.add(left.mul(right,mask),mask);
        }
        sum
    }
    fn child(&self,net:&RecursiveNetwork,w:&[[JetRing;2];2],selected:usize,g:u8,p:u32)->RecursiveNetwork{
        let mask=hermite_mask(p);
        let mut left=Vec::new();
        let mut row_id=vec![None;net.edges];
        let mut col_id=vec![None;net.edges];
        let mut count=0;
        for (vertices,labels,ids) in [(&net.left,&self.row,&mut row_id),(&net.right,&self.col,&mut col_id)]{
            for v in vertices{
                // Scalar vertices must be assigned once, not duplicated.
                let group=v.ports.first().map_or(0,|&e|labels[e]);
                if group!=g{continue;}
                assert!(v.ports.iter().all(|&e|labels[e]==g));
                let ports=v.ports.iter().map(|&e|{
                    ids[e]=Some(count);count+=1;count-1
                }).collect();
                left.push(RecursiveVertex{ports,entries:v.entries.clone()});
            }
        }
        let mut right=Vec::new();
        for packet in &self.packets{
            let mut ports=Vec::new();
            let(mut yi,mut xi)=([None;2],[None;2]);
            for (s,&e) in packet.iter().enumerate(){
                if let Some(e)=e{
                    if let Some(id)=row_id[e]{yi[s]=Some(ports.len());ports.push(id);}
                    if let Some(id)=col_id[e]{xi[s]=Some(ports.len());ports.push(id);}
                }
            }
            if ports.is_empty(){continue;}
            let entries=(0..1usize<<ports.len()).map(|a|{
                let mut value=JetRing::scalar(1);
                let x=xi.map(|i|i.map_or(0,|i|(a>>i)&1));
                for (s,&e) in packet.iter().enumerate(){
                    let Some(e)=e else{continue;};
                    if selected&(1<<e)!=0&&xi[s].is_some()&&x[s]==0{return ring_zero();}
                    if let Some(j)=yi[s]{
                        let one=(a>>j)&1!=0;
                        let v=if selected&(1<<e)!=0{
                            if one{w[s][s]}else{ring_zero().sub(w[s][s],mask)}
                        }else{
                            let local=(0..2).filter(|&k|x[k]==1).fold(ring_zero(),|v,k|v.add(w[s][k],mask));
                            if one{local}else{JetRing::scalar(1).sub(local,mask)}
                        };
                        value=value.mul(v,mask);
                    }
                }
                value
            }).collect();
            right.push(RecursiveVertex{ports,entries});
        }
        assert!(count<=4);
        let child=RecursiveNetwork{left,right,edges:count};
        RecursiveNetwork::owners(&child.left,count);
        RecursiveNetwork::owners(&child.right,count);
        child
    }
}
#[derive(Default)]
struct RecursiveStats{
    splits:usize,inner_splits:usize,leaves:usize,evaluations:usize,tuples:usize,
    omitted:usize,restores:usize,nonlocal:usize,max_precision:u32,
}
fn recursive_contract(net:&RecursiveNetwork,p:u32,depth:u32,stats:&mut RecursiveStats)->JetRing{
    stats.max_precision=stats.max_precision.max(p);
    if depth==0||net.edges<=2{
        stats.leaves+=1;
        return net.direct(p);
    }
    stats.splits+=1;
    stats.inner_splits+=usize::from(depth==1);
    let packing=RecursivePacking::compile(net);
    // Each real row incidence contributes one affine selector of degree <=3.
    // A packet can contain two real rows; counting packets underestimates degree.
    let plan=HermitePlan::new(2,net.edges,1);
    let precision=p+plan.loss;
    stats.max_precision=stats.max_precision.max(precision);
    assert!(precision<128);
    let interpolation=JetInterpolation::new(3*net.edges+1,precision);
    let mask=hermite_mask(precision);
    let mut jets=Vec::new();
    for node in &plan.nodes{
        let values:Vec<_>=interpolation.nodes.iter().map(|&z|{
            stats.evaluations+=1;
            let w=std::array::from_fn(|x|std::array::from_fn(|y|ring_packet(2,x as i64,y as i64,node.t,z,precision)));
            let crossing:Vec<_>=packing.packets.iter().flat_map(|packet|
                packet.iter().enumerate().filter_map(|(s,&e)|e.map(|e|(s,e))))
                .filter(|&(s,e)|packing.row[e]!=packing.col[e]&&w[s][s]!=ring_zero())
                .map(|(s,e)|{
                    let weight=w[s][s].0.iter().map(|v|v.trailing_zeros()).min().unwrap();
                    assert!(weight>0);
                    (e,weight)
                }).collect();
            let mut sum=ring_zero();
            for bits in 0..1usize<<crossing.len(){
                let mut cost=0;
                let mut selected=0;
                for (i,&(e,w)) in crossing.iter().enumerate(){
                    if bits&(1<<i)!=0{cost+=w;selected|=1<<e;}
                }
                if cost>=precision{stats.omitted+=1;continue;}
                stats.tuples+=1;
                let a=packing.child(net,&w,selected,0,precision);
                let b=packing.child(net,&w,selected,1,precision);
                let v=recursive_contract(&a,precision,depth-1,stats)
                    .mul(recursive_contract(&b,precision,depth-1,stats),mask);
                stats.nonlocal+=usize::from(bits!=0&&v!=ring_zero());
                sum=sum.add(v,mask);
            }
            assert_eq!(sum,packing.direct_deformed(net,&w,precision),"deformed evaluation mismatch: depth={depth} edges={} node={} z={z:?}",net.edges,node.t);
            sum
        }).collect();
        let coefficients=interpolation.interpolate(&values);
        jets.push((0..node.q).map(|i|coefficients.get(i).copied().unwrap_or_else(ring_zero)).collect::<Vec<_>>());
    }
    let result=JetRing(std::array::from_fn(|c|{
        let scalar:Vec<_>=jets.iter().map(|jet|jet.iter().map(|v|v.0[c]).collect()).collect();
        plan.recover(&scalar,p).unwrap()
    }));
    // Independent direct oracle at each non-leaf contraction, not used
    // to produce any child result or interpolation sample.
    assert_eq!(result,net.direct(p));
    stats.restores+=1;
    result
}
fn recursive_pair_network(a:&BoundFactor,b:&BoundFactor)->RecursiveNetwork{
    assert_eq!((a.scope&b.scope).count_ones(),1);
    let left=vec![
        RecursiveVertex{ports:vec![0,1],entries:a.values.iter().map(|&v|JetRing::scalar(u128::from(v))).collect()},
        RecursiveVertex{ports:vec![2,3],entries:b.values.iter().map(|&v|JetRing::scalar(u128::from(v))).collect()},
    ];
    let vars:Vec<_>=scope_ids(a.scope).into_iter().chain(scope_ids(b.scope)).collect();
    let right=scope_ids(a.scope|b.scope).into_iter().map(|v|{
        let ports:Vec<_>=vars.iter().enumerate().filter_map(|(e,&u)|(u==v).then_some(e)).collect();
        let size=1usize<<ports.len();
        let entries=(0..size).map(|i|JetRing::scalar(u128::from(i==0||i==size-1))).collect();
        RecursiveVertex{ports,entries}
    }).collect();
    RecursiveNetwork{left,right,edges:4}
}
#[test]
fn cipc216_two_level_source_recursion(){
    let Some(base)=crt_source() else{return;};
    let mut stats=RecursiveStats::default();
    let mut cases=0;
    // Four frozen source-derived two-factor paths. They overlap and are
    // not independent benchmark instances; each has four real incidences.
    for center in [0usize,12,24,36]{
        let incident:Vec<_>=base.iter().filter(|f|f.scope&(1u64<<center)!=0).take(2).collect();
        assert_eq!(incident.len(),2);
        let net=recursive_pair_network(incident[0],incident[1]);
        for p in [8u32,16]{
            let result=recursive_contract(&net,p,2,&mut stats);
            let scope=incident[0].scope|incident[1].scope;
            let expected=(0..8usize).map(|assignment|incident.iter().map(|f|{
                let idx=mod11_projection(scope,f.scope).iter().enumerate()
                    .fold(0,|s,(j,&v)|s|(((assignment>>j)&1)*v));
                u128::from(f.values[idx])
            }).product::<u128>()).sum::<u128>();
            assert_eq!(result,JetRing::scalar(expected&hermite_mask(p)));
            cases+=1;
        }
    }
    assert_eq!(cases,8);
    assert!(stats.inner_splits>0&&stats.leaves>0&&stats.nonlocal>0);
    assert_eq!(stats.restores,stats.splits);
    println!("CIPC216_RECURSION|source_paths=4|root_restores={cases}|depth=2|splits={}|inner_splits={}|leaves={}|evaluations={}|mode_tuples={}|omitted={}|nonlocal={}|internal_restores={}|max_precision={}|status=PASS",
        stats.splits,stats.inner_splits,stats.leaves,stats.evaluations,stats.tuples,stats.omitted,stats.nonlocal,stats.restores,stats.max_precision);
}


// CIPC219: bypass mode enumeration using coefficientwise divisibility of
// the original row polynomials. No assumption on the evaluation coordinate z.
fn valuation_floor219(base:&[BoundFactor],packets:&[RegisteredPacket217],a:usize,t:i64)
    ->(usize,u32,BTreeMap<u32,usize>){
    let l=1usize<<a;
    let p=32u32;
    let mask=hermite_mask(p);
    let size=4*l-1;
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let mut forms=vec![BTreeMap::<usize,Vec<u128>>::new();edges.len()];
    let w:Vec<Vec<_>>=(0..l).map(|x|(0..l).map(|y|
        hermite_packet(l as i64,x as i64,y as i64,t,size,p)).collect()).collect();
    for packet in packets{
        for (x,&row) in packet.slots.iter().take(l).enumerate(){
            let Some(row)=row else{continue;};
            for (y,&col) in packet.slots.iter().take(l).enumerate(){
                let Some(col)=col else{continue;};
                let v=edges[col].1;
                let poly=forms[row].entry(v).or_insert_with(||vec![0;size]);
                for (u,&c) in poly.iter_mut().zip(&w[x][y]){*u=u.wrapping_add(c)&mask;}
            }
            forms[row].retain(|_,v|v.iter().any(|&x|x!=0));
        }
    }
    let mut cells=0;
    let mut floor=0;
    let mut hist=BTreeMap::new();
    for (row,f) in base.iter().enumerate(){
        let vars:Vec<_>=forms[2*row].keys().chain(forms[2*row+1].keys()).copied()
            .collect::<BTreeSet<_>>().into_iter().collect();
        let [a,b,c,d]:[u32;4]=f.values.as_slice().try_into().unwrap();
        let coeffs=[i128::from(a),i128::from(b)-i128::from(a),i128::from(c)-i128::from(a),
            i128::from(d)+i128::from(a)-i128::from(b)-i128::from(c)];
        let mut min=p;
        for bits in 0..1usize<<vars.len(){
            let xy:[Vec<u128>;2]=std::array::from_fn(|axis|{
                let mut out=vec![0u128;size];
                for (j,v) in vars.iter().enumerate(){
                    if bits&(1<<j)==0{continue;}
                    if let Some(poly)=forms[2*row+axis].get(v){
                        for (u,&c) in out.iter_mut().zip(poly){*u=u.wrapping_add(c)&mask;}
                    }
                }
                out
            });
            let cross=hermite_product(&xy[0],&xy[1],size,mask);
            let mut polynomial=vec![0u128;size];
            polynomial[0]=coeffs[0] as u128&mask;
            for (poly,c) in [(&xy[0],coeffs[1]),(&xy[1],coeffs[2]),(&cross,coeffs[3])]{
                for (x,&v) in polynomial.iter_mut().zip(poly){
                    *x=x.wrapping_add(v.wrapping_mul(c as u128))&mask;
                }
            }
            // Separate selector product oracle: original four truth rows,
            // no reliance on the multilinear coefficient formula above.
            let mut direct=vec![0u128;size];
            for (k,&v) in f.values.iter().enumerate(){
                let selectors:[Vec<u128>;2]=std::array::from_fn(|axis|{
                    if k&(1<<axis)!=0{return xy[axis].clone();}
                    let mut c:Vec<_>=xy[axis].iter().map(|&v|0u128.wrapping_sub(v)&mask).collect();
                    c[0]=c[0].wrapping_add(1)&mask;c
                });
                let prod=hermite_product(&selectors[0],&selectors[1],size,mask);
                for (x,q) in direct.iter_mut().zip(prod){*x=x.wrapping_add(q*u128::from(v))&mask;}
            }
            assert_eq!(polynomial,direct);
            min=min.min(polynomial.iter().map(|v|v.trailing_zeros()).min().unwrap());
            cells+=1;
        }
        assert!(min<p);
        floor+=min;
        *hist.entry(min).or_insert(0)+=1;
    }
    (cells,floor,hist)
}
#[test]
fn cipc219_full_source_deformed_valuation_floor(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    // Independent reference expanded uncancelled rational Cauchy numerators
    // before reducing coefficients. All degrees <= 2*(2L-1).
    let expected=[
        (32,1,1,4384,201,[415,113,44,0]),
        (32,2,1,2288,358,[352,104,94,22]),
        (32,2,2,2288,336,[352,104,116,0]),
        (64,1,1,3104,262,[390,102,80,0]),
        (64,2,1,2288,358,[352,104,94,22]),
        (64,2,2,2288,336,[352,104,116,0]),
    ];
    let mut total_cells=0;
    for (r,a,t,cells,floor,counts) in expected{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..a{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,a);
        assert!(verify_packets217(&edges,&rows,&cols,a,&packets));
        let (n,v,hist)=valuation_floor219(&base,&packets,a,t);
        assert_eq!((n,v),(cells,floor));
        assert_eq!(hist.values().sum::<usize>(),572);
        assert_eq!(std::array::from_fn::<_,4,_>(|i|hist.get(&(i as u32)).copied().unwrap_or(0)),counts);
        total_cells+=n;
        println!("CIPC219_FLOOR|groups={r}|coordinates={a}|node={t}|cells={n}|valuation_floor={v}|hist={counts:?}|status=PASS");
    }
    assert_eq!(total_cells,16640);
    println!("CIPC219_CENSUS|configs=6|factors_per_config=572|polynomial_cells={total_cells}|minimum_floor=201|maximum_floor=358|status=PASS");
}


// CIPC220: full-graph normalized scalar samples above coefficient floors.
// Local precision q+8 suffices because every extracted local valuation <8.
// The total shift is represented symbolically, never in a fixed-size integer.
fn normalize220(base:&[BoundFactor],packets:&[RegisteredPacket217],a:usize,t:i64)
    ->(Vec<BoundFactor>,u32,usize){
    let l=1usize<<a;
    let p=40;
    let mask=hermite_mask(p);
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let w:Vec<Vec<_>>=(0..l).map(|x|(0..l).map(|y|{
        let value=ring_packet(l as i64,x as i64,y as i64,t,JetRing::scalar(1),p);
        assert_eq!(value.0[1..],[0,0,0]);
        let d=i128::from(packet_denominator(l as i64));
        let at=i128::from(t)+2*l as i128;
        let n:i128=(-(l as i64)..l as i64).filter(|&q|q!=y as i64-x as i64)
            .map(|q|at-i128::from(q)).product();
        assert_eq!((value.0[0] as i128*d-n).rem_euclid(1i128<<(p+d.unsigned_abs().trailing_zeros())),0);
        value.0[0]
    }).collect()).collect();
    let mut forms=vec![BTreeMap::<usize,u128>::new();edges.len()];
    for packet in packets{
        for (x,&row) in packet.slots.iter().take(l).enumerate(){
            let Some(row)=row else{continue;};
            for (y,&col) in packet.slots.iter().take(l).enumerate(){
                let Some(col)=col else{continue;};
                let v=forms[row].entry(edges[col].1).or_insert(0);
                *v=v.wrapping_add(w[x][y])&mask;
            }
            forms[row].retain(|_,v|*v!=0);
        }
    }
    let mut floor=0;
    let mut cells=0;
    let factors=base.iter().enumerate().map(|(row,f)|{
        let vars:Vec<_>=forms[2*row].keys().chain(forms[2*row+1].keys()).copied()
            .collect::<BTreeSet<_>>().into_iter().collect();
        let [a,b,c,d]:[u32;4]=f.values.as_slice().try_into().unwrap();
        let coeffs=[i128::from(a),i128::from(b)-i128::from(a),i128::from(c)-i128::from(a),
            i128::from(d)+i128::from(a)-i128::from(b)-i128::from(c)];
        let table:Vec<_>=(0..1usize<<vars.len()).map(|bits|{
            let xy:[u128;2]=std::array::from_fn(|axis|{
                vars.iter().enumerate().filter(|&(i,_)|bits>>i&1==1)
                    .fold(0u128,|s,(_,v)|s.wrapping_add(*forms[2*row+axis].get(v).unwrap_or(&0)))&mask
            });
            let [x,y]=xy;
            let val=(coeffs[0] as u128).wrapping_add((coeffs[1] as u128).wrapping_mul(x))
                .wrapping_add((coeffs[2] as u128).wrapping_mul(y))
                .wrapping_add((coeffs[3] as u128).wrapping_mul(x).wrapping_mul(y))&mask;
            let direct=f.values.iter().enumerate().fold(0u128,|s,(i,&v)|{
                let term=xy.iter().enumerate().fold(u128::from(v),|product,(j,&u)|
                    product.wrapping_mul(if i>>j&1==1{u}else{1u128.wrapping_sub(u)}));
                s.wrapping_add(term)
            })&mask;
            assert_eq!(val,direct);
            val
        }).collect();
        let d=table.iter().map(|v|v.trailing_zeros()).min().unwrap();
        assert!(d<8);
        floor+=d;cells+=table.len();
        let values=table.into_iter().map(|v|{
            assert_eq!(v&((1u128<<d)-1),0);
            let q=(v>>d) as u32;
            assert_eq!((u128::from(q)<<d)&((1u128<<(32+d))-1),v&((1u128<<(32+d))-1));
            q
        }).collect();
        BoundFactor{scope:vars.iter().fold(0,|s,&v|s|(1u64<<v)),values}
    }).collect();
    (factors,floor,cells)
}
fn adjacency220(factors:&[BoundFactor])->[u64;48]{
    let mut g=[0;48];
    for f in factors{
        for v in scope_ids(f.scope){g[v]|=f.scope&!(1u64<<v);}
    }
    g
}
fn choose220(g:&[u64;48],alive:u64)->usize{
    scope_ids(alive).into_iter().min_by_key(|&v|{
        let nb=g[v]&alive;
        let missing=scope_ids(nb).iter().map(|&u|
            (nb&!g[u]&!(1u64<<u)).count_ones()).sum::<u32>()/2;
        (missing,nb.count_ones(),v)
    }).unwrap()
}
fn order220(factors:&[BoundFactor])->Vec<usize>{
    let mut g=adjacency220(factors);
    let mut alive=(1u64<<48)-1;
    let mut order=Vec::new();
    while alive!=0{
        let v=choose220(&g,alive);
        let nb=g[v]&alive;
        alive&=!(1u64<<v);
        for u in scope_ids(nb){g[u]=(g[u]|(nb&!(1u64<<u)))&alive;}
        order.push(v);
    }
    order
}
fn compress220(mut f:BoundFactor,p:u32)->BoundFactor{
    let mask=dyadic_mask(p) as u32;
    for v in &mut f.values{*v&=mask;}
    let vars=scope_ids(f.scope);
    for (i,&v) in vars.iter().enumerate().rev(){
        let bit=1usize<<i;
        if f.values.iter().enumerate().all(|(j,&x)|j&bit!=0||x==f.values[j|bit]){
            f.values=f.values.into_iter().enumerate().filter_map(|(j,x)|(j&bit==0).then_some(x)).collect();
            f.scope&=!(1u64<<v);
        }
    }
    f
}
fn separate220(factors:&[BoundFactor],p:u32)->(Vec<BoundFactor>,usize){
    let mask=dyadic_mask(p);
    let mut out=Vec::new();
    let mut n=0;
    for f in factors{
        let f=compress220(f.clone(),p);
        if f.scope.count_ones()==2{
            let v=f.values.iter().map(|&x|u64::from(x)).collect::<Vec<_>>();
            if v[0].wrapping_mul(v[3]).wrapping_sub(v[1].wrapping_mul(v[2]))&mask==0{
                if let Some(j)=v.iter().position(|&x|x&1==1){
                    let x=j&1;let y=j&2;
                    let inv=dyadic_inverse(v[j],p);
                    let a=[v[y],v[y|1]];
                    let b=[dyadic_mul(v[x],inv,p),dyadic_mul(v[x|2],inv,p)];
                    for (k,&z) in v.iter().enumerate(){assert_eq!(dyadic_mul(a[k&1],b[k>>1],p),z);}
                    let low=f.scope&f.scope.wrapping_neg();
                    out.push(compress220(BoundFactor{scope:low,values:a.map(|x|x as u32).to_vec()},p));
                    out.push(compress220(BoundFactor{scope:f.scope^low,values:b.map(|x|x as u32).to_vec()},p));
                    n+=1;continue;
                }
            }
        }
        out.push(f);
    }
    (out,n)
}
// Exact low-precision contraction. Strip newly common powers after each
// variable sum; if accumulated shift >= target precision, return exact zero.
fn eliminate220(mut factors:Vec<BoundFactor>,p:u32,mut alive:u64,cap:u32)->(Option<u32>,u32,usize){
    let mask=dyadic_mask(p);
    let mut floor=0;
    let mut width=0;
    let mut cells=0;
    let mut scalar=1u64;
    while alive!=0{
        let v=choose220(&adjacency220(&factors),alive);
        let bit=1u64<<v;
        alive&=!bit;
        let (bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|f.scope&bit!=0);
        factors=rest;
        let scope=bucket.iter().fold(0,|s,f|s|f.scope)&!bit;
        width=width.max(scope.count_ones());
        if width>cap{return (None,width,cells);}
        let n=1usize<<scope.count_ones();
        let mut zero=vec![1u64;n];
        let mut one=vec![1u64;n];
        for f in bucket{
            let projection=mod11_indices(&mod11_projection(scope,f.scope));
            let offset=1usize<<(f.scope&(bit-1)).count_ones();
            for (&j,(a,b)) in projection.iter().zip(zero.iter_mut().zip(&mut one)){
                *a=dyadic_mul(*a,u64::from(f.values[j]),p);
                *b=dyadic_mul(*b,u64::from(f.values[j|offset]),p);
            }
        }
        let mut values:Vec<_>=zero.into_iter().zip(one).map(|(x,y)|((x+y)&mask) as u32).collect();
        cells+=n;
        let d=values.iter().map(|v|v.trailing_zeros()).min().unwrap().min(p);
        floor+=d;
        if floor>=p{return (Some(0),width,cells);}
        for v in &mut values{*v>>=d;}
        let f=compress220(BoundFactor{scope,values},p);
        if f.scope==0{scalar=dyadic_mul(scalar,u64::from(f.values[0]),p);}else{factors.push(f);}
    }
    for f in factors{assert_eq!(f.scope,0);scalar=dyadic_mul(scalar,u64::from(f.values[0]),p);}
    (Some(((scalar<<floor)&mask) as u32),width,cells)
}
#[test]
fn cipc220_normalized_elimination_controls(){
    let mut cases=0;
    for seed in 0..32u32{
        let f=vec![BoundFactor{scope:3,values:(0..4).map(|i|(seed+3*i+1)%16).collect()},
            BoundFactor{scope:6,values:(0..4).map(|i|(seed*3+5*i+1)%16).collect()}];
        for p in [1,4,8]{
            let mask=dyadic_mask(p);
            let expected=(0..8usize).fold(0u64,|s,i|{
                (s+u64::from(f[0].values[i&3])*u64::from(f[1].values[i>>1]))&mask
            });
            let (factors,_)=separate220(&f,p);
            assert_eq!(eliminate220(factors,p,7,3).0,Some(expected as u32));
            cases+=1;
        }
    }
    assert_eq!(cases,96);
    println!("CIPC220_CONTROL|small_exact_comparisons={cases}|status=PASS");
}
#[test]
fn cipc220_full_source_normalized_samples(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    // Independent rational numerator and NumPy integer min-sum reference.
    let expected=[
        (32,1,1,201,205,4384,[38,46,60],None),
        (32,2,1,358,358,2288,[0,0,0],Some((86,2,12))),
        (32,2,2,336,336,2288,[10,10,16],Some((250,9,1904))),
        (64,1,1,262,262,3104,[24,45,51],None),
        (64,2,1,358,358,2288,[0,0,0],Some((87,2,12))),
        (64,2,2,336,336,2288,[10,10,16],Some((252,9,1904))),
    ];
    let(mut cells,mut bounds,mut exacts)=(0,0,0);
    for (r,a,t,poly_floor,sample_floor,n,lower,exact) in expected{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..a{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,a);
        assert!(verify_packets217(&edges,&rows,&cols,a,&packets));
        let (fs,d,c)=normalize220(&base,&packets,a,t);
        assert_eq!((d,c),(sample_floor,n));assert!(d>=poly_floor);
        cells+=c;
        let order=order220(&fs);
        let valuations:Vec<_>=fs.iter().map(|f|BoundFactor{scope:f.scope,
            values:f.values.iter().map(|v|v.trailing_zeros()).collect()}).collect();
        for (cap,&v) in [6u32,10,14].iter().zip(&lower){
            assert_eq!(bounded_extremum(valuations.clone(),&order,*cap,false),v);
            bounds+=1;
        }
        let mut zero_through=d+lower[2];
        if let Some((rank_one,width,work))=exact{
            let (factors,split)=separate220(&fs,4);
            assert_eq!(split,rank_one);
            assert_eq!(eliminate220(factors,4,(1u64<<48)-1,12),(Some(0),width,work));
            zero_through=zero_through.max(d+4);
            exacts+=1;
        }
        println!("CIPC220_SAMPLE|groups={r}|coordinates={a}|node={t}|z=1|coefficient_floor={poly_floor}|sample_floor={d}|minsum_caps=6,10,14|lower={lower:?}|zero_through={zero_through}|status=PASS");
    }
    assert_eq!((cells,bounds,exacts),(16640,18,4));
    println!("CIPC220_CENSUS|configs=6|local_cells={cells}|minsum_bounds={bounds}|full_modular_zero_contractions={exacts}|status=PASS");
}

// CIPC218: exact merging of identical tile source forms and bounded
// generating-function counts. These are upper bounds on monomial support,
// not enumerated contractions or actual nonzero coefficient counts.
fn mode_budget218(modes:&[(u32,usize)],p:u32)->u128{
    let n=p as usize;
    let mut dp=vec![0u128;n];dp[0]=1;
    for &(w,d) in modes{
        let w=w as usize;
        assert!(w>0&&w<n);
        let mut next=vec![0u128;n];
        for (k,&v) in dp.iter().enumerate(){
            for j in 0..=d.min((n-1-k)/w){
                next[k+j*w]=next[k+j*w].saturating_add(v);
            }
        }
        dp=next;
    }
    dp.into_iter().fold(0u128,u128::saturating_add)
}
struct ModeCensus218{
    tiles:usize,checks:usize,loose:Vec<(u32,usize)>,
    sharp:Vec<(u32,usize)>,merged:Vec<(u32,usize)>,
}
fn census218(packets:&[RegisteredPacket217],a:usize,t:i64,p:u32)->ModeCensus218{
    let l=1usize<<a;
    let i=t.unsigned_abs().trailing_zeros() as usize;
    assert!(i<a);
    let stride=1usize<<(i+1);
    let mask=dyadic_mask(p);
    let w:Vec<Vec<_>>=(0..l).map(|x|(0..l).map(|y|
        packet_dyadic(l as i64,x as i64,y as i64,t,1,p)).collect()).collect();
    let mut result=ModeCensus218{tiles:0,checks:0,loose:Vec::new(),sharp:Vec::new(),merged:Vec::new()};
    for packet in packets{
        if packet.key[i][0]==packet.key[i][1]{continue;}
        for y0 in 0..stride{
            let ys:Vec<_>=(y0..l).step_by(stride).filter(|&y|packet.slots[y].is_some()).collect();
            let xs:Vec<_>=(0..l).filter(|&x|packet.slots[x].is_some()&&((x>>i)&1)==((y0>>i)&1)).collect();
            if xs.is_empty()||ys.is_empty(){continue;}
            result.tiles+=1;
            // Each vector is the exact linear form on real column ports,
            // not a hash or a comparison of only its support.
            let mut grouped=BTreeMap::<Vec<u64>,Vec<u64>>::new();
            for b in 0..p-1{
                let source:Vec<_>=ys.iter().map(|&y|((y/stride) as u64).pow(b)).collect();
                if source.iter().all(|&v|v==0){continue;}
                let target:Vec<_>=xs.iter().map(|&x|{
                    let denom=t+2*l as i64-y0 as i64+x as i64;
                    let v=denom.unsigned_abs().trailing_zeros();
                    assert!(v<=i as u32);
                    let ratio=dyadic_mul(1u64<<(i+1-v as usize),dyadic_inverse((denom/(1i64<<v)) as u64,p),p);
                    let mut c=w[x][y0];
                    for _ in 0..b{c=dyadic_mul(c,ratio,p);}
                    assert_eq!(c&((1u64<<(b+1))-1),0);
                    c
                }).collect();
                if target.iter().all(|&v|v==0){continue;}
                let weight=target.iter().map(|v|v.trailing_zeros()).min().unwrap();
                assert!(weight>b&&weight<p);
                result.loose.push((b+1,xs.len()));
                result.sharp.push((weight,xs.len()));
                let sum=grouped.entry(source).or_insert_with(||vec![0;xs.len()]);
                for (v,c) in sum.iter_mut().zip(target){*v=v.wrapping_add(c)&mask;}
            }
            for target in grouped.values(){
                if target.iter().any(|&v|v!=0){
                    let weight=target.iter().map(|v|v.trailing_zeros()).min().unwrap();
                    result.merged.push((weight,xs.len()));
                }
            }
            for (xi,&x) in xs.iter().enumerate(){
                for (yi,&y) in ys.iter().enumerate(){
                    let reconstructed=grouped.iter().fold(0u64,|sum,(s,c)|
                        sum.wrapping_add(dyadic_mul(s[yi],c[xi],p))&mask);
                    assert_eq!(reconstructed,w[x][y]);
                    result.checks+=1;
                }
            }
        }
    }
    result
}
#[test]
fn cipc218_full_source_mode_budget(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    // Source reference uses uncancelled rational packet numerators and
    // arbitrary-size integer generating-function coefficients.
    let expected=[
        (32,1,1,8,1104,1104,1104,1104,391607235007030861,224263065,224263065),
        (32,1,1,16,1104,1104,1104,1104,3108576881987600714203281452491191,391607235007030861,391607235007030861),
        (32,1,1,32,1104,1104,1104,1104,u128::MAX,3108576881987600714203281452491191,3108576881987600714203281452491191),
        (32,2,1,8,1101,1110,3025,1104,390756672887883090,1138160,609961),
        (32,2,1,16,1101,1110,6873,1104,3250962428739198917235904040791515,13976198987742,13422420131184),
        (32,2,1,32,1101,1110,14569,1104,u128::MAX,4346172556381159007393281,718055008789787989860477),
        (32,2,2,8,1106,1108,1106,1106,396636751550076873,225486304,225486304),
        (32,2,2,16,1106,1108,1106,1106,3195710441532185549927950952208739,396636751550076873,396636751550076873),
        (32,2,2,32,1106,1108,1106,1106,u128::MAX,3195710441532185549927950952208739,3195710441532185549927950952208739),
        (64,1,1,8,1123,1123,1123,1123,441385938477914696,236042248,236042248),
        (64,1,1,16,1123,1123,1123,1123,4020899439229161969830937702849192,441385938477914696,441385938477914696),
        (64,1,1,32,1123,1123,1123,1123,u128::MAX,4020899439229161969830937702849192,4020899439229161969830937702849192),
        (64,2,1,8,1121,1127,4033,1123,446734764367156220,1447884,631128),
        (64,2,1,16,1121,1127,9857,1123,4431784039295623639815841249536320,15777340536820,14687296710492),
        (64,2,1,32,1121,1127,21505,1123,u128::MAX,8087922795431565079540876,852171763067826649926159),
        (64,2,2,8,1128,1128,1128,1128,455352633124732583,239209133,239209133),
        (64,2,2,16,1128,1128,1128,1128,4299502844744977176361545130095108,455352633124732583,455352633124732583),
        (64,2,2,32,1128,1128,1128,1128,u128::MAX,4299502844744977176361545130095108,4299502844744977176361545130095108),
    ];
    let(mut cases,mut checks,mut reduced)=(0usize,0usize,0usize);
    for (r,a,t,p,tiles,comparisons,original,merged,loose,sharp,compact) in expected{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..a{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,a);
        assert!(verify_packets217(&edges,&rows,&cols,a,&packets));
        let c=census218(&packets,a,t,p);
        assert_eq!((c.tiles,c.checks,c.loose.len(),c.sharp.len(),c.merged.len()),(tiles,comparisons,original,original,merged));
        let (l,s,m)=(mode_budget218(&c.loose,p),mode_budget218(&c.sharp,p),mode_budget218(&c.merged,p));
        assert_eq!((l,s,m),(loose,sharp,compact));
        assert!(m<=s&&s<=l);
        cases+=1;checks+=comparisons;reduced+=usize::from(m<s);
        println!("CIPC218_MODE|groups={r}|coordinates={a}|t={t}|precision={p}|tiles={tiles}|crossing_entries={comparisons}|original_modes={original}|merged_modes={merged}|loose_bound={l}|sharp_bound={s}|merged_bound={m}|loose_saturated={}|status=PASS",usize::from(l==u128::MAX));
    }
    assert_eq!((cases,checks,reduced),(18,20100,6));
    println!("CIPC218_CENSUS|cases={cases}|crossing_entries={checks}|strict_merge_reductions={reduced}|status=PASS");
}


// CIPC221: bounded exact normalized contractions at all sixteen distinct
// residue lifts in the degree-four dyadic ring. Refusals are not zero results.
#[derive(Clone)]
struct RingFactor221{scope:u64,values:Vec<JetRing>}
fn ring_valuation221(v:JetRing,p:u32)->u32{
    v.0.iter().map(|x|x.trailing_zeros()).min().unwrap().min(p)
}
fn ring_mask221(v:JetRing,p:u32)->JetRing{JetRing(v.0.map(|x|x&hermite_mask(p)))}
fn ring_shift221(v:JetRing,d:u32)->JetRing{JetRing(v.0.map(|x|x>>d))}
fn normalize221(base:&[BoundFactor],packets:&[RegisteredPacket217],t:i64,z:JetRing)
    ->(Vec<RingFactor221>,u32,usize){
    const P:u32=24;
    let mask=hermite_mask(P);
    let d=packet_denominator(4);
    let dv=hermite_valuation(d);
    let wide=hermite_mask(P+dv);
    let w:[[JetRing;4];4]=std::array::from_fn(|x|std::array::from_fn(|y|{
        let v=ring_packet(4,x as i64,y as i64,t,z,P);
        // Uncancelled numerator oracle at higher precision, independent of
        // the valuation-stripped packet multiplication.
        let mut n=JetRing::scalar(1);
        for k in -4..4{
            if k==y as i64-x as i64{continue;}
            let f=JetRing::scalar((t-k) as u128&wide).add(z.mul(JetRing::scalar(8),wide),wide);
            n=n.mul(f,wide);
        }
        assert_eq!(v.mul(JetRing::scalar(d as u128&wide),wide),n);
        v
    }));
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let mut forms=vec![BTreeMap::<usize,JetRing>::new();edges.len()];
    for packet in packets{
        for (x,&row) in packet.slots.iter().enumerate(){
            let Some(row)=row else{continue;};
            for (y,&col) in packet.slots.iter().enumerate(){
                let Some(col)=col else{continue;};
                let v=forms[row].entry(edges[col].1).or_insert(ring_zero());
                *v=v.add(w[x][y],mask);
            }
            forms[row].retain(|_,v|*v!=ring_zero());
        }
    }
    let(mut floor,mut cells)=(0,0);
    let factors=base.iter().enumerate().map(|(row,f)|{
        let vars:Vec<_>=forms[2*row].keys().chain(forms[2*row+1].keys()).copied()
            .collect::<BTreeSet<_>>().into_iter().collect();
        let [a,b,c,d]:[u32;4]=f.values.as_slice().try_into().unwrap();
        let co=[i128::from(a),i128::from(b)-i128::from(a),i128::from(c)-i128::from(a),
            i128::from(d)+i128::from(a)-i128::from(b)-i128::from(c)]
            .map(|x|JetRing::scalar(x as u128&mask));
        let table:Vec<_>=(0..1usize<<vars.len()).map(|bits|{
            let xy:[JetRing;2]=std::array::from_fn(|axis|{
                vars.iter().enumerate().filter(|&(i,_)|(bits>>i)&1==1)
                    .fold(ring_zero(),|s,(_,v)|s.add(*forms[2*row+axis].get(v).unwrap_or(&ring_zero()),mask))
            });
            let [x,y]=xy;
            let value=co[0].add(co[1].mul(x,mask),mask).add(co[2].mul(y,mask),mask)
                .add(co[3].mul(x,mask).mul(y,mask),mask);
            let oracle=f.values.iter().enumerate().fold(ring_zero(),|s,(i,&v)|{
                let product=xy.iter().enumerate().fold(JetRing::scalar(u128::from(v)),|a,(j,&u)|
                    a.mul(if (i>>j)&1==1{u}else{JetRing::scalar(1).sub(u,mask)},mask));
                s.add(product,mask)
            });
            assert_eq!(value,oracle);
            value
        }).collect();
        let d=table.iter().map(|&v|ring_valuation221(v,P)).min().unwrap();
        assert!(d<8);
        floor+=d;cells+=table.len();
        let values=table.into_iter().map(|v|{
            assert!(v.0.iter().all(|&x|x&((1u128<<d)-1)==0));
            let q=ring_mask221(ring_shift221(v,d),16);
            let m=hermite_mask(16+d);
            assert_eq!(q.0.map(|x|(x<<d)&m),v.0.map(|x|x&m));
            q
        }).collect();
        RingFactor221{scope:vars.iter().fold(0,|s,&v|s|(1u64<<v)),values}
    }).collect();
    (factors,floor,cells)
}
fn compress221(mut f:RingFactor221,p:u32)->RingFactor221{
    for v in &mut f.values{*v=ring_mask221(*v,p);}
    let vars=scope_ids(f.scope);
    for (i,&v) in vars.iter().enumerate().rev(){
        let bit=1usize<<i;
        if f.values.iter().enumerate().all(|(j,&x)|j&bit!=0||x==f.values[j|bit]){
            f.values=f.values.into_iter().enumerate().filter_map(|(j,x)|(j&bit==0).then_some(x)).collect();
            f.scope&=!(1u64<<v);
        }
    }
    f
}
fn separate221(factors:&[RingFactor221],p:u32)->(Vec<RingFactor221>,usize){
    let mask=hermite_mask(p);
    let mut out=Vec::new();
    let mut n=0;
    for f in factors{
        let f=compress221(f.clone(),p);
        if f.scope.count_ones()==2{
            let v=&f.values;
            if v[0].mul(v[3],mask)==v[1].mul(v[2],mask){
                if let Some(j)=v.iter().position(|&x|ring_valuation221(x,p)==0){
                    let(x,y)=(j&1,j&2);
                    let inv=v[j].inverse(p).unwrap();
                    let a=[v[y],v[y|1]];
                    let b=[v[x].mul(inv,mask),v[x|2].mul(inv,mask)];
                    for (k,&x) in v.iter().enumerate(){assert_eq!(a[k&1].mul(b[k>>1],mask),x);}
                    let low=f.scope&f.scope.wrapping_neg();
                    out.push(compress221(RingFactor221{scope:low,values:a.to_vec()},p));
                    out.push(compress221(RingFactor221{scope:f.scope^low,values:b.to_vec()},p));
                    n+=1;continue;
                }
            }
        }
        out.push(f);
    }
    (out,n)
}
fn adjacency221(factors:&[RingFactor221])->[u64;48]{
    let mut g=[0;48];
    for f in factors{
        for v in scope_ids(f.scope){g[v]|=f.scope&!(1u64<<v);}
    }
    g
}
fn eliminate221(mut factors:Vec<RingFactor221>,p:u32,mut alive:u64,cap:u32,budget:usize)
    ->(Option<JetRing>,u32,usize,u32){
    let mask=hermite_mask(p);
    let(mut floor,mut width,mut cells)=(0,0,0);
    let mut scalar=JetRing::scalar(1);
    while alive!=0{
        let v=choose220(&adjacency221(&factors),alive);
        let bit=1u64<<v;
        alive&=!bit;
        let (bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|f.scope&bit!=0);
        factors=rest;
        let scope=bucket.iter().fold(0,|s,f|s|f.scope)&!bit;
        width=width.max(scope.count_ones());
        if width>cap{return (None,width,cells,floor);}
        let n=1usize<<scope.count_ones();
        if cells+n>budget{return (None,width,cells,floor);}
        let mut zero=vec![JetRing::scalar(1);n];
        let mut one=zero.clone();
        for f in bucket{
            let projection=mod11_indices(&mod11_projection(scope,f.scope));
            let offset=1usize<<(f.scope&(bit-1)).count_ones();
            for (&j,(a,b)) in projection.iter().zip(zero.iter_mut().zip(&mut one)){
                *a=a.mul(f.values[j],mask);
                *b=b.mul(f.values[j|offset],mask);
            }
        }
        let mut values:Vec<_>=zero.into_iter().zip(one).map(|(x,y)|x.add(y,mask)).collect();
        cells+=n;
        let d=values.iter().map(|&v|ring_valuation221(v,p)).min().unwrap();
        floor+=d;
        if floor>=p{return (Some(ring_zero()),width,cells,floor);}
        for v in &mut values{*v=ring_shift221(*v,d);}
        let f=compress221(RingFactor221{scope,values},p);
        if f.scope==0{scalar=scalar.mul(f.values[0],mask);}else{factors.push(f);}
    }
    for f in factors{assert_eq!(f.scope,0);scalar=scalar.mul(f.values[0],mask);}
    (Some(JetRing(scalar.0.map(|x|(x<<floor)&mask))),width,cells,floor)
}
#[test]
fn cipc221_extension_elimination_controls(){
    let(mut checks,mut nonzero)=(0,0);
    for seed in 0..32usize{
        let f=vec![RingFactor221{scope:3,values:(0..4).map(|i|JetRing::lift((seed+3*i+1)%16)).collect()},
            RingFactor221{scope:6,values:(0..4).map(|i|JetRing::lift((seed*3+5*i+1)%16)).collect()}];
        for p in [4,8,16]{
            let mask=hermite_mask(p);
            let expected=(0..8usize).fold(ring_zero(),|s,i|
                s.add(f[0].values[i&3].mul(f[1].values[i>>1],mask),mask));
            let (g,_)=separate221(&f,p);
            assert_eq!(eliminate221(g,p,7,3,128).0,Some(expected));
            checks+=1;
            nonzero+=usize::from(expected!=ring_zero());
        }
    }
    let f=vec![RingFactor221{scope:7,values:vec![JetRing::scalar(1);8]}];
    assert!(eliminate221(f.clone(),4,7,0,128).0.is_none());
    assert!(eliminate221(f,4,7,3,3).0.is_none());
    assert_eq!(checks,96);assert!(nonzero>0);
    println!("CIPC221_CONTROL|exact={checks}|nonzero={nonzero}|resource_refusals=2|status=PASS");
}
#[test]
fn cipc221_full_source_extension_coverage(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let mut receipts=String::new();
    let(mut local_cells,mut output_cells,mut rank_one,mut exact,mut proved,mut unresolved)=(0,0,0,0,0,0);
    let mut coverage=[[0usize;3];3];
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for t in [1,2]{
            for z in 0..16{
                let (fs,d,c)=normalize221(&base,&packets,t,JetRing::lift(z));
                local_cells+=c;
                let vf:Vec<_>=fs.iter().map(|f|BoundFactor{scope:f.scope,
                    values:f.values.iter().map(|&v|ring_valuation221(v,16)).collect()}).collect();
                let order=order220(&vf);
                let [b6,b10,b14]=[6,10,14].map(|cap|bounded_extremum(vf.clone(),&order,cap,false));
                for (i,p) in [4u32,8,16].into_iter().enumerate(){
                    let (reduced,n)=separate221(&fs,p);
                    let (value,w,work,shift)=eliminate221(reduced,p,(1u64<<48)-1,12,32768);
                    let elimination=if let Some(v)=value{assert_eq!(v,ring_zero());"ZERO"}else{"REFUSED"};
                    let proof=if value.is_some(){exact+=1;coverage[i][0]+=1;"ELIM"}
                        else if b14>=p{proved+=1;coverage[i][1]+=1;"BOUND"}
                        else{unresolved+=1;coverage[i][2]+=1;"UNRESOLVED"};
                    output_cells+=work;rank_one+=n;
                    let line=format!("CIPC221_CASE|groups={r}|node={t}|lift={z}|precision={p}|floor={d}|local_cells={c}|rank_one={n}|width={w}|output_cells={work}|shift={shift}|bounds={b6},{b10},{b14}|elimination={elimination}|proof={proof}\n");
                    print!("{line}");receipts.push_str(&line);
                }
            }
        }
    }
    assert_eq!(coverage,[[36,0,28],[4,2,58],[4,2,58]]);
    assert_eq!((local_cells,output_cells,rank_one,exact,proved,unresolved),(139574,357223,11820,44,4,144));
    // Independent reference pins the exact ordered case receipts, including
    // width, cell count, extracted powers and all refusal outcomes.
    assert_eq!(hash_bytes(receipts.as_bytes()),"f2ead761d4dbf0c30c6fdf2bc0a884ea115dc093f88750f917f9384f67b705b0");
    println!("CIPC221_CENSUS|samples=64|cases=192|local_cells={local_cells}|output_cells={output_cells}|rank_one={rank_one}|exact_zero={exact}|bound_zero={proved}|unresolved={unresolved}|reference_sha256=f2ead761d4dbf0c30c6fdf2bc0a884ea115dc093f88750f917f9384f67b705b0|status=PASS");
}


// CIPC222: precision-adaptive contraction. All reductions are identities in
// the dyadic extension ring; no division by a nonunit is used.
#[derive(Default)]
struct Adaptive222 {
    cells: usize,
    scans: usize,
    splits: usize,
    width: u32,
    shift: u32,
}
fn split222(f: &RingFactor221, p: u32, stats: &mut Adaptive222) -> Option<(RingFactor221,RingFactor221)> {
    if f.scope.count_ones()<2 { return None; }
    let mask=hermite_mask(p);
    let pivot=f.values.iter().position(|&x|ring_valuation221(x,p)==0)?;
    let inv=f.values[pivot].inverse(p).unwrap();
    for (i,v) in scope_ids(f.scope).into_iter().enumerate() {
        let bit=1usize<<i;
        let a=[f.values[pivot&!bit],f.values[pivot|bit]];
        let b:Vec<_>=f.values.iter().enumerate().filter(|(j,_)|j&bit==0)
            .map(|(j,_)|f.values[j|(pivot&bit)].mul(inv,mask)).collect();
        stats.scans+=f.values.len();
        if f.values.iter().enumerate().all(|(j,&x)|{
            let k=(j&(bit-1))|((j>>(i+1))<<i);
            a[usize::from(j&bit!=0)].mul(b[k],mask)==x
        }) {
            stats.splits+=1;
            return Some((RingFactor221{scope:1u64<<v,values:a.to_vec()},
                RingFactor221{scope:f.scope^(1u64<<v),values:b}));
        }
    }
    None
}
fn reduce222(mut factors: Vec<RingFactor221>, p: &mut u32, stats: &mut Adaptive222) -> Option<Vec<RingFactor221>> {
    loop {
        let mut dsum=0;
        for f in &mut factors {
            stats.scans+=f.values.len();
            let d=f.values.iter().map(|&x|ring_valuation221(x,*p)).min().unwrap();
            dsum+=d;
            if dsum>=*p { stats.shift+=*p; return None; }
            for x in &mut f.values { *x=ring_shift221(ring_mask221(*x,*p),d); }
        }
        *p-=dsum;
        stats.shift+=dsum;
        let mut pending=factors;
        let mut out=Vec::new();
        let before=stats.splits;
        while let Some(f)=pending.pop() {
            let f=compress221(f,*p);
            if let Some((a,b))=split222(&f,*p,stats) {
                pending.push(a);pending.push(b);
            } else { out.push(f); }
        }
        // Split factors can contain new common valuations.
        if stats.splits==before { return Some(out); }
        factors=out;
    }
}
fn eliminate222(mut factors: Vec<RingFactor221>, precision: u32, mut alive: u64, cap: u32, budget: usize)
    -> (Option<JetRing>,Adaptive222) {
    let mut p=precision;
    let mut stats=Adaptive222::default();
    loop {
        let Some(reduced)=reduce222(factors,&mut p,&mut stats) else {
            return (Some(ring_zero()),stats);
        };
        factors=reduced;
        let mask=hermite_mask(p);
        if alive==0 {
            let value=factors.iter().fold(JetRing::scalar(1),|s,f|{
                assert_eq!(f.scope,0);s.mul(f.values[0],mask)
            });
            let value=JetRing(value.0.map(|x|(x<<stats.shift)&hermite_mask(precision)));
            return (Some(value),stats);
        }
        let v=choose220(&adjacency221(&factors),alive);
        let bit=1u64<<v;
        alive&=!bit;
        let (bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|f.scope&bit!=0);
        factors=rest;
        let scope=bucket.iter().fold(0,|s,f|s|f.scope)&!bit;
        stats.width=stats.width.max(scope.count_ones());
        if stats.width>cap { return (None,stats); }
        let n=1usize<<scope.count_ones();
        if stats.cells+n>budget { return (None,stats); }
        stats.cells+=n;
        let mut zero=vec![JetRing::scalar(1);n];
        let mut one=zero.clone();
        for f in bucket {
            let projection=mod11_indices(&mod11_projection(scope,f.scope));
            let offset=1usize<<(f.scope&(bit-1)).count_ones();
            for (&j,(a,b)) in projection.iter().zip(zero.iter_mut().zip(&mut one)) {
                *a=a.mul(f.values[j],mask);
                *b=b.mul(f.values[j|offset],mask);
            }
        }
        let values=zero.into_iter().zip(one).map(|(x,y)|x.add(y,mask)).collect();
        factors.push(RingFactor221{scope,values});
    }
}
#[test]
fn cipc222_adaptive_controls() {
    let mut checks=0;
    for seed in 0..32usize {
        for p in [4,8,16] {
            let mask=hermite_mask(p);
            let f=vec![
                RingFactor221{scope:7,values:(0..8).map(|i|
                    JetRing::lift((seed+i*3)%16).mul(JetRing::scalar(1u128<<(seed%4)),mask)).collect()},
                RingFactor221{scope:6,values:(0..4).map(|i|JetRing::lift((seed*3+i*5+1)%16)).collect()}
            ];
            let expected=(0..16usize).fold(ring_zero(),|s,i|
                s.add(f[0].values[i&7].mul(f[1].values[(i>>1)&3],mask),mask));
            assert_eq!(eliminate222(f,p,15,3,128).0,Some(expected));
            checks+=1;
        }
    }
    // Three-variable split, including a nonconstant extension-ring value.
    let mask=hermite_mask(8);
    let f=RingFactor221{scope:7,values:(0..8).map(|i|
        JetRing::scalar(1+(i&1) as u128).mul(JetRing::lift((i>>1)+1),mask)).collect()};
    let mut stats=Adaptive222::default();
    assert!(split222(&f,8,&mut stats).is_some());
    let mut bad=f.clone();bad.values[0]=bad.values[0].add(JetRing::scalar(1),mask);
    assert!(split222(&bad,8,&mut stats).is_none());
    let f=vec![RingFactor221{scope:7,values:(0..8).map(|i|JetRing::scalar(u128::from(i==7)+1)).collect()}];
    assert!(eliminate222(f.clone(),8,7,0,128).0.is_none());
    assert!(eliminate222(f,8,7,3,3).0.is_none());
    assert_eq!(checks,96);
    println!("CIPC222_CONTROL|exact={checks}|split_controls=2|refusals=2|status=PASS");
}
#[test]
fn cipc222_full_source_adaptive() {
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges {cd[v]+=1;}
    let mut cases=0;
    let mut coverage=[[0usize;4];3];
    let mut receipts=String::new();
    for r in [32,64] {
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2 {
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for t in [1,2] {
            for z in 0..16 {
                let (fs,d,_)=normalize221(&base,&packets,t,JetRing::lift(z));
                let vf:Vec<_>=fs.iter().map(|f|BoundFactor{scope:f.scope,
                    values:f.values.iter().map(|&v|ring_valuation221(v,16)).collect()}).collect();
                let bound=bounded_extremum(vf.clone(),&order220(&vf),14,false);
                for (i,p) in [4u32,8,16].into_iter().enumerate() {
                    let (old,_)=separate221(&fs,p);
                    let previous=eliminate221(old,p,(1u64<<48)-1,12,32768).0;
                    let (value,s)=eliminate222(fs.clone(),p,(1u64<<48)-1,12,32768);
                    if let (Some(a),Some(b))=(previous,value){assert_eq!(a,b);}
                    if bound>=p {if let Some(v)=value{assert_eq!(v,ring_zero());}}
                    let inherited=previous.is_some()||bound>=p;
                    let status=if inherited {0} else if value==Some(ring_zero()) {1}
                        else if value.is_some(){2}else{3};
                    coverage[i][status]+=1;
                    cases+=1;
                    let line=format!("CIPC222_CASE|groups={r}|node={t}|lift={z}|precision={p}|initial_floor={d}|inherited={inherited}|status={status}|width={}|cells={}|scans={}|splits={}|shift={}|value={:?}\n",
                        s.width,s.cells,s.scans,s.splits,s.shift,value.map(|v|v.0));
                    print!("{line}");receipts.push_str(&line);
                }
            }
        }
    }
    assert_eq!(cases,192);
    assert_eq!(coverage.iter().map(|c|c[0]).sum::<usize>(),48);
    println!("CIPC222_CENSUS|cases={cases}|coverage={coverage:?}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}

// CIPC223: multiply equal-scope factors before constructing the elimination
// graph. Pointwise products can expose cancellations invisible in the
// individual tables. Fusion does not introduce any new scope.
fn fuse223(factors:Vec<RingFactor221>,p:u32,cells:&mut usize,merges:&mut usize)
    ->Vec<RingFactor221>{
    let mask=hermite_mask(p);
    let mut by_scope=BTreeMap::<u64,RingFactor221>::new();
    for f in factors {
        let f=compress221(f,p);
        if let Some(g)=by_scope.get_mut(&f.scope){
            assert_eq!(g.values.len(),f.values.len());
            *cells+=f.values.len();
            *merges+=1;
            for (x,y) in g.values.iter_mut().zip(f.values){*x=x.mul(y,mask);}
        }else{by_scope.insert(f.scope,f);}
    }
    by_scope.into_values().collect()
}
fn eliminate223(mut factors: Vec<RingFactor221>, precision: u32, mut alive: u64, cap: u32, budget: usize)
    -> (Option<JetRing>,Adaptive222,usize,usize) {
    let mut p=precision;
    let mut stats=Adaptive222::default();
    let(mut fusion_cells,mut merges)=(0,0);
    loop {
        factors=fuse223(factors,p,&mut fusion_cells,&mut merges);
        let Some(reduced)=reduce222(factors,&mut p,&mut stats) else {
            return (Some(ring_zero()),stats,fusion_cells,merges);
        };
        factors=reduced;
        let mask=hermite_mask(p);
        if alive==0 {
            let value=factors.iter().fold(JetRing::scalar(1),|s,f|{
                assert_eq!(f.scope,0);s.mul(f.values[0],mask)
            });
            let value=JetRing(value.0.map(|x|(x<<stats.shift)&hermite_mask(precision)));
            return (Some(value),stats,fusion_cells,merges);
        }
        let v=choose220(&adjacency221(&factors),alive);
        let bit=1u64<<v;
        alive&=!bit;
        let (bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|f.scope&bit!=0);
        factors=rest;
        let scope=bucket.iter().fold(0,|s,f|s|f.scope)&!bit;
        stats.width=stats.width.max(scope.count_ones());
        if stats.width>cap { return (None,stats,fusion_cells,merges); }
        let n=1usize<<scope.count_ones();
        if stats.cells+n>budget { return (None,stats,fusion_cells,merges); }
        stats.cells+=n;
        let mut zero=vec![JetRing::scalar(1);n];
        let mut one=zero.clone();
        for f in bucket {
            let projection=mod11_indices(&mod11_projection(scope,f.scope));
            let offset=1usize<<(f.scope&(bit-1)).count_ones();
            for (&j,(a,b)) in projection.iter().zip(zero.iter_mut().zip(&mut one)) {
                *a=a.mul(f.values[j],mask);
                *b=b.mul(f.values[j|offset],mask);
            }
        }
        let values=zero.into_iter().zip(one).map(|(x,y)|x.add(y,mask)).collect();
        factors.push(RingFactor221{scope,values});
    }
}

#[test]
fn cipc223_scope_fusion_controls(){
    let mut checks=0;
    for seed in 0..32usize{
        for p in [4,8,16]{
            let mask=hermite_mask(p);
            let f=vec![
                RingFactor221{scope:3,values:(0..4).map(|i|JetRing::lift((seed+3*i)%16)).collect()},
                RingFactor221{scope:3,values:(0..4).map(|i|JetRing::lift((seed*3+5*i+1)%16)).collect()},
                RingFactor221{scope:6,values:(0..4).map(|i|JetRing::lift((seed*7+2*i+1)%16)).collect()}
            ];
            let expected=(0..16usize).fold(ring_zero(),|sum,i|{
                let v=f[0].values[i&3].mul(f[1].values[i&3],mask)
                    .mul(f[2].values[(i>>1)&3],mask);
                sum.add(v,mask)
            });
            assert_eq!(eliminate223(f,p,15,3,128).0,Some(expected));
            checks+=1;
        }
    }
    // Individually nonconstant unit-valued factors with a constant product.
    let p=8;
    let a=RingFactor221{scope:3,values:[1,3,5,7].map(JetRing::scalar).to_vec()};
    let b=RingFactor221{scope:3,values:a.values.iter().map(|v|v.inverse(p).unwrap()).collect()};
    let (mut cells,mut merges)=(0,0);
    let f=fuse223(vec![a.clone(),b.clone()],p,&mut cells,&mut merges);
    assert_eq!((cells,merges,f.len()),(4,1,1));
    assert_eq!(compress221(f[0].clone(),p).scope,0);
    let mut changed=b;changed.values[3]=JetRing::scalar(1);
    let f=fuse223(vec![a,changed],p,&mut cells,&mut merges);
    assert_ne!(compress221(f[0].clone(),p).scope,0);
    let f=vec![RingFactor221{scope:7,values:(0..8).map(|i|JetRing::scalar(u128::from(i==7)+1)).collect()}];
    assert!(eliminate223(f.clone(),8,7,0,128).0.is_none());
    assert!(eliminate223(f,8,7,3,3).0.is_none());
    assert_eq!(checks,96);
    println!("CIPC223_CONTROL|exact={checks}|cancellation_controls=2|refusals=2|status=PASS");
}
#[test]
fn cipc223_full_source_scope_fusion(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges {cd[v]+=1;}
    let mut cases=0;
    let mut coverage=[[0usize;4];3];
    let mut receipts=String::new();
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for t in [1,2]{
            for z in 0..16{
                let (fs,d,_)=normalize221(&base,&packets,t,JetRing::lift(z));
                let vf:Vec<_>=fs.iter().map(|f|BoundFactor{scope:f.scope,
                    values:f.values.iter().map(|&v|ring_valuation221(v,16)).collect()}).collect();
                let bound=bounded_extremum(vf.clone(),&order220(&vf),14,false);
                for (i,p) in [4u32,8,16].into_iter().enumerate(){
                    let (old,_)=separate221(&fs,p);
                    let v221=eliminate221(old,p,(1u64<<48)-1,12,32768).0;
                    let v222=eliminate222(fs.clone(),p,(1u64<<48)-1,12,32768).0;
                    let (value,s,fusion_cells,merges)=eliminate223(fs.clone(),p,(1u64<<48)-1,12,32768);
                    for v in [v221,v222].into_iter().flatten(){
                        if let Some(w)=value{assert_eq!(v,w);}
                    }
                    if bound>=p{if let Some(w)=value{assert_eq!(w,ring_zero());}}
                    let inherited=v221.is_some()||v222.is_some()||bound>=p;
                    let status=if inherited{0}else if value==Some(ring_zero()){1}
                        else if value.is_some(){2}else{3};
                    coverage[i][status]+=1;
                    cases+=1;
                    let line=format!("CIPC223_CASE|groups={r}|node={t}|lift={z}|precision={p}|floor={d}|status={status}|width={}|cells={}|scans={}|splits={}|shift={}|fusion_cells={fusion_cells}|merges={merges}|value={:?}\n",
                        s.width,s.cells,s.scans,s.splits,s.shift,value.map(|v|v.0));
                    print!("{line}");receipts.push_str(&line);
                }
            }
        }
    }
    assert_eq!(cases,192);
    assert_eq!(coverage.map(|c|c[0]),[40,21,6]);
    println!("CIPC223_CENSUS|cases={cases}|coverage={coverage:?}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC224: exact Boolean quotient-ring messages, x_i^2=x_i.
// A term is keyed by its variable-support bitmask, not a dense truth cell.
type Poly224=BTreeMap<u64,JetRing>;
#[derive(Default)]
struct Sparse224{
    pairs:usize,
    entries:usize,
    peak:usize,
    width:u32,
    shift:u32,
}
fn scope224(f:&Poly224)->u64{f.keys().fold(0,|a,&b|a|b)}
fn add224(f:&mut Poly224,s:u64,v:JetRing,mask:u128){
    let w=f.get(&s).copied().unwrap_or_else(ring_zero).add(v,mask);
    if w==ring_zero(){f.remove(&s);}else{f.insert(s,w);}
}
fn polynomial224(f:&RingFactor221,p:u32)->Poly224{
    let mask=hermite_mask(p);
    let vars=scope_ids(f.scope);
    let mut c:Vec<_>=f.values.iter().map(|&v|ring_mask221(v,p)).collect();
    for i in 0..vars.len(){
        for j in 0..c.len(){
            if j&(1<<i)!=0{c[j]=c[j].sub(c[j^(1<<i)],mask);}
        }
    }
    c.into_iter().enumerate().filter(|(_,v)|*v!=ring_zero()).map(|(j,v)|{
        let s=vars.iter().enumerate().filter(|&(i,_)|j&(1<<i)!=0)
            .fold(0,|s,(_,&v)|s|(1u64<<v));
        (s,v)
    }).collect()
}
fn product224(a:&Poly224,b:&Poly224,p:u32,stats:&mut Sparse224,cap:usize,pair_cap:usize)->Option<Poly224>{
    let mask=hermite_mask(p);
    let pairs=a.len().checked_mul(b.len())?;
    if pairs>pair_cap.saturating_sub(stats.pairs){return None;}
    stats.pairs+=pairs;
    let mut c=Poly224::new();
    for (&s,&x) in a{
        for (&t,&y) in b{
            add224(&mut c,s|t,x.mul(y,mask),mask);
            stats.peak=stats.peak.max(c.len());
            if c.len()>cap{return None;}
        }
    }
    if c.len()>cap.saturating_sub(stats.entries){return None;}
    stats.entries+=c.len();
    Some(c)
}
// For every chosen monomial, summing over a bit absent from its support
// contributes an exact factor of two. Thus any selected subset S gives
// v_2(total) >= |S| + sum_f min_m(v_2(c_f,m)-|m intersect S|).
fn bound224(factors:&[Poly224],selected:u64,p:u32)->u32{
    let mut bound=i64::from(selected.count_ones());
    for f in factors{
        let Some(d)=f.iter().map(|(&s,&v)|i64::from(ring_valuation221(v,p))
            -i64::from((s&selected).count_ones())).min() else{return p;};
        bound+=d;
    }
    bound.clamp(0,i64::from(p)) as u32
}
fn select_bound224(factors:&[Poly224],alive:u64,p:u32)->u32{
    // Monomials with unit coefficients pay no valuation to cover variables.
    // Start with variables absent from every unit support, then greedily
    // retain a variable only when the exact lower bound increases.
    let unit=factors.iter().flat_map(|f|f.iter()).filter(|(_,v)|ring_valuation221(**v,p)==0)
        .fold(0,|s,(&m,_)|s|m);
    let mut selected=alive&!unit;
    let mut best=bound224(factors,selected,p).max(bound224(factors,alive,p));
    for v in scope_ids(selected){
        let next=selected&!(1u64<<v);
        if bound224(factors,next,p)>=bound224(factors,selected,p){selected=next;}
    }
    best=best.max(bound224(factors,selected,p));
    best.max(bound224(factors,0,p))
}
fn sparse224(mut factors:Vec<Poly224>,precision:u32,mut alive:u64,cap:usize,pair_cap:usize)
    ->(Option<JetRing>,Sparse224){
    let mut stats=Sparse224::default();
    let mut p=precision;
    loop{
        if factors.iter().any(BTreeMap::is_empty){return (Some(ring_zero()),stats);}
        let mut dsum=0;
        for f in &mut factors{
            let d=f.values().map(|&v|ring_valuation221(v,p)).min().unwrap();
            dsum+=d;
            if dsum>=p{stats.shift+=p;return (Some(ring_zero()),stats);}
            for v in f.values_mut(){*v=ring_shift221(*v,d);}
        }
        p-=dsum;stats.shift+=dsum;
        for f in &mut factors{
            f.retain(|_,v|{*v=ring_mask221(*v,p);*v!=ring_zero()});
        }
        if factors.iter().any(BTreeMap::is_empty){return (Some(ring_zero()),stats);}
        let mask=hermite_mask(p);
        if alive==0{
            let value=factors.iter().fold(JetRing::scalar(1),|a,f|{
                assert_eq!(scope224(f),0);
                a.mul(f[&0],mask)
            });
            return (Some(JetRing(value.0.map(|v|(v<<stats.shift)&hermite_mask(precision)))),stats);
        }
        let mut graph=[0u64;48];
        for f in &factors{
            let s=scope224(f);
            for v in scope_ids(s){graph[v]|=s&!(1u64<<v);}
        }
        let v=choose220(&graph,alive);
        let bit=1u64<<v;
        alive&=!bit;
        let (mut bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|scope224(f)&bit!=0);
        factors=rest;
        stats.width=stats.width.max(bucket.iter().fold(0,|s,f|s|scope224(f)).count_ones().saturating_sub(1));
        bucket.sort_by_key(BTreeMap::len);
        let mut q=Poly224::from([(0,JetRing::scalar(1))]);
        for f in bucket{
            let Some(next)=product224(&q,&f,p,&mut stats,cap,pair_cap) else{return (None,stats);};
            q=next;
            if q.is_empty(){return (Some(ring_zero()),stats);}
        }
        let mut message=Poly224::new();
        for (s,c) in q{
            let d=if s&bit==0{c.add(c,mask)}else{c};
            add224(&mut message,s&!bit,d,mask);
        }
        stats.peak=stats.peak.max(message.len());
        if message.len()>cap.saturating_sub(stats.entries){return (None,stats);}
        stats.entries+=message.len();
        factors.push(message);
    }
}
#[test]
fn cipc224_sparse_controls(){
    let mut checks=0;
    for seed in 0..32usize{
        for p in [4,8,16]{
            let mask=hermite_mask(p);
            let f=[
                RingFactor221{scope:5,values:(0..4).map(|i|JetRing::lift((seed+3*i)%16)).collect()},
                RingFactor221{scope:6,values:(0..4).map(|i|JetRing::lift((seed*3+5*i+1)%16)).collect()},
                RingFactor221{scope:5,values:(0..4).map(|i|JetRing::scalar((2*i+seed) as u128)).collect()}
            ];
            let expected=(0..16usize).fold(ring_zero(),|sum,i|{
                let j=(i&1)|((i>>1)&2);
                sum.add(f[0].values[j].mul(f[1].values[(i>>1)&3],mask).mul(f[2].values[j],mask),mask)
            });
            let g:Vec<_>=f.iter().map(|f|polynomial224(f,p)).collect();
            for (a,b) in f.iter().zip(&g){
                let vars=scope_ids(a.scope);
                for (j,&v) in a.values.iter().enumerate(){
                    let s=vars.iter().enumerate().filter(|&(i,_)|j&(1<<i)!=0)
                        .fold(0,|s,(_,&v)|s|(1u64<<v));
                    let value=b.iter().filter(|(&m,_)|m&!s==0).fold(ring_zero(),|x,(_,&y)|x.add(y,mask));
                    assert_eq!(value,ring_mask221(v,p));
                }
            }
            assert!(ring_valuation221(expected,p)>=select_bound224(&g,15,p));
            assert_eq!(sparse224(g,p,15,32768,262144).0,Some(expected));
            checks+=1;
        }
    }
    let g=vec![Poly224::from([(1,JetRing::scalar(1)),(2,JetRing::scalar(2))])];
    assert!(sparse224(g.clone(),8,3,0,262144).0.is_none());
    assert!(sparse224(g,8,3,32768,0).0.is_none());
    assert_eq!(checks,96);
    println!("CIPC224_CONTROL|exact={checks}|refusals=2|status=PASS");
}
#[test]
fn cipc224_full_source_sparse(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let mut coverage=[[0usize;5];3];
    let mut cases=0;
    let mut receipts=String::new();
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for t in [1,2]{
            for z in 0..16{
                let (fs,d,_)=normalize221(&base,&packets,t,JetRing::lift(z));
                let vf:Vec<_>=fs.iter().map(|f|BoundFactor{scope:f.scope,
                    values:f.values.iter().map(|&v|ring_valuation221(v,16)).collect()}).collect();
                let bound=bounded_extremum(vf.clone(),&order220(&vf),14,false);
                for (i,p) in [4u32,8,16].into_iter().enumerate(){
                    let (old,_)=separate221(&fs,p);
                    let v221=eliminate221(old,p,(1u64<<48)-1,12,32768).0;
                    let v222=eliminate222(fs.clone(),p,(1u64<<48)-1,12,32768).0;
                    let inherited=v221.is_some()||v222.is_some()||bound>=p;
                    let g:Vec<_>=fs.iter().map(|f|polynomial224(f,p)).collect();
                    let terms:usize=g.iter().map(BTreeMap::len).sum();
                    let lower=select_bound224(&g,(1u64<<48)-1,p);
                    let (value,s)=sparse224(g,p,(1u64<<48)-1,32768,262144);
                    for v in [v221,v222].into_iter().flatten(){
                        assert!(ring_valuation221(v,p)>=lower);
                        if let Some(w)=value{assert_eq!(v,w);}
                    }
                    if let Some(w)=value{assert!(ring_valuation221(w,p)>=lower);if bound>=p{assert_eq!(w,ring_zero());}}
                    let status=if inherited{0}else if value==Some(ring_zero()){1}
                        else if lower>=p{2}else if value.is_some(){3}else{4};
                    coverage[i][status]+=1;cases+=1;
                    let line=format!("CIPC224_CASE|groups={r}|node={t}|lift={z}|precision={p}|floor={d}|status={status}|terms={terms}|degree_bound={lower}|width={}|pairs={}|entries={}|peak={}|shift={}|value={:?}\n",
                        s.width,s.pairs,s.entries,s.peak,s.shift,value.map(|v|v.0));
                    print!("{line}");receipts.push_str(&line);
                }
            }
        }
    }
    assert_eq!(cases,192);
    assert_eq!(coverage.map(|c|c[0]),[40,21,6]);
    println!("CIPC224_CENSUS|cases={cases}|coverage={coverage:?}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC225: certified lower bounds from the union of chosen coefficient
// supports. A projected union only weakens the lower bound. The DP never
// assumes that terms with the same union cancel.
#[derive(Default)]
struct Union225 {
    transitions: usize,
    peak: usize,
}
fn choices225(f:&Poly224,selected:u64,p:u32)->Vec<(u64,u32)> {
    let mut choices=BTreeMap::<u64,u32>::new();
    for (&s,&v) in f {
        let d=ring_valuation221(v,p);
        if d<p {
            choices.entry(s&selected).and_modify(|x|*x=(*x).min(d)).or_insert(d);
        }
    }
    let a:Vec<_>=choices.into_iter().collect();
    a.iter().copied().filter(|&(s,d)|!a.iter().any(|&(t,e)|s!=t&&s&!t==0&&e<=d)).collect()
}
fn union_bound225(factors:&[Poly224],selected:u64,p:u32,cap:usize,budget:usize,stats:&mut Union225)
    ->Option<u32>{
    let mut choices:Vec<_>=factors.iter().map(|f|choices225(f,selected,p)).collect();
    if choices.iter().any(Vec::is_empty){return Some(p);}
    // Absorb forced or dominant choices before the DP. Once covered,
    // a bit can never contribute another missing-variable penalty.
    let mut fixed=0u64;
    let mut floor=0u32;
    loop {
        let before=choices.len();
        choices.retain(|a|{
            if a.len()==1 {
                fixed|=a[0].0;
                floor=floor.saturating_add(a[0].1);
                false
            }else{true}
        });
        if floor>=p{return Some(p);}
        if choices.len()==before{break;}
        for a in &mut choices {
            let mut reduced=BTreeMap::<u64,u32>::new();
            for &(s,d) in a.iter(){
                reduced.entry(s&!fixed).and_modify(|x|*x=(*x).min(d)).or_insert(d);
            }
            let b:Vec<_>=reduced.into_iter().collect();
            *a=b.iter().copied().filter(|&(s,d)|!b.iter().any(|&(t,e)|s!=t&&s&!t==0&&e<=d)).collect();
        }
    }
    let remaining=selected&!fixed;
    choices.sort_by_key(Vec::len);
    let mut dp=BTreeMap::from([(0u64,floor)]);
    stats.peak=stats.peak.max(dp.len());
    for a in choices {
        let work=dp.len().checked_mul(a.len())?;
        if work>budget.saturating_sub(stats.transitions){return None;}
        stats.transitions+=work;
        let mut next=BTreeMap::<u64,u32>::new();
        for (&s,&d) in &dp {
            for &(t,e) in &a {
                let v=d.saturating_add(e);
                if v<p {
                    next.entry(s|t).and_modify(|x|*x=(*x).min(v)).or_insert(v);
                    stats.peak=stats.peak.max(next.len());
                    if next.len()>cap{return None;}
                }
            }
        }
        if next.is_empty(){return Some(p);}
        dp=next;
    }
    Some(dp.into_iter().map(|(s,d)|d.saturating_add((remaining&!s).count_ones())).min().unwrap_or(p).min(p))
}
fn projected225(factors:&[Poly224],alive:u64,p:u32)->u64{
    let mut scored:Vec<_>=scope_ids(alive).into_iter().map(|v|{
        let bit=1u64<<v;
        let count=factors.iter().filter(|f|f.iter().any(|(&s,&x)|s&bit!=0&&ring_valuation221(x,p)==0)).count();
        (count,v)
    }).collect();
    scored.sort_unstable();
    scored.into_iter().take(12).fold(0,|s,(_,v)|s|(1u64<<v))
}
#[test]
fn cipc225_union_controls(){
    let mut checks=0;
    for seed in 0..32usize{
        for p in [4,8,16]{
            let mask=hermite_mask(p);
            let factors=[
                RingFactor221{scope:3,values:(0..4).map(|i|JetRing::lift((seed+3*i)%16)).collect()},
                RingFactor221{scope:6,values:(0..4).map(|i|JetRing::lift((seed*3+5*i+1)%16)).collect()},
                RingFactor221{scope:5,values:(0..4).map(|i|JetRing::scalar((2*i+seed) as u128)).collect()}
            ];
            let g:Vec<_>=factors.iter().map(|f|polynomial224(f,p)).collect();
            let sum=(0..8usize).fold(ring_zero(),|acc,i|{
                let j=(i&1)|((i>>1)&2);
                acc.add(factors[0].values[i&3].mul(factors[1].values[i>>1],mask).mul(factors[2].values[j],mask),mask)
            });
            for selected in [3u64,7] {
                let mut oracle=p;
                for (&a,&x) in &g[0]{
                    for (&b,&y) in &g[1]{
                        for (&c,&z) in &g[2]{
                            let d=ring_valuation221(x,p)+ring_valuation221(y,p)+ring_valuation221(z,p);
                            oracle=oracle.min(d+(selected&!(a|b|c)).count_ones());
                        }
                    }
                }
                let result=union_bound225(&g,selected,p,32768,262144,&mut Union225::default());
                assert_eq!(result,Some(oracle));
                assert!(ring_valuation221(sum,p)>=oracle);
                checks+=1;
            }
        }
    }
    let g=[Poly224::from([(1,JetRing::scalar(1)),(2,JetRing::scalar(1))])];
    assert_eq!(union_bound225(&g,3,8,32768,262144,&mut Union225::default()),Some(1));
    assert!(union_bound225(&g,3,8,32768,0,&mut Union225::default()).is_none());
    assert!(union_bound225(&g,3,8,1,262144,&mut Union225::default()).is_none());
    assert_eq!(checks,192);
    println!("CIPC225_CONTROL|exact={checks}|overlap=1|refusals=2|status=PASS");
}
#[test]
fn cipc225_full_source_union(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let mut coverage=[[0usize;4];3];
    let mut cases=0;
    let mut receipts=String::new();
    let alive=(1u64<<48)-1;
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for t in [1,2]{
            for z in 0..16{
                let (fs,d,_)=normalize221(&base,&packets,t,JetRing::lift(z));
                let vf:Vec<_>=fs.iter().map(|f|BoundFactor{scope:f.scope,
                    values:f.values.iter().map(|&v|ring_valuation221(v,16)).collect()}).collect();
                let bound=bounded_extremum(vf.clone(),&order220(&vf),14,false);
                for (i,p) in [4u32,8,16].into_iter().enumerate(){
                    let (old,_)=separate221(&fs,p);
                    let v221=eliminate221(old,p,alive,12,32768).0;
                    let v222=eliminate222(fs.clone(),p,alive,12,32768).0;
                    let inherited=v221.is_some()||v222.is_some()||bound>=p;
                    let g:Vec<_>=fs.iter().map(|f|polynomial224(f,p)).collect();
                    let degree=select_bound224(&g,alive,p);
                    let selected=projected225(&g,alive,p);
                    let mut stats=Union225::default();
                    let projected=union_bound225(&g,selected,p,32768,131072,&mut stats);
                    let full=union_bound225(&g,alive,p,32768,262144,&mut stats);
                    let lower=degree.max(projected.unwrap_or(0)).max(full.unwrap_or(0));
                    for v in [v221,v222].into_iter().flatten(){assert!(ring_valuation221(v,p)>=lower);}
                    let status=if inherited{0}else if degree>=p{1}else if lower>=p{2}else{3};
                    coverage[i][status]+=1;cases+=1;
                    let line=format!("CIPC225_CASE|groups={r}|node={t}|lift={z}|precision={p}|floor={d}|status={status}|degree={degree}|selected={selected:012x}|projected={projected:?}|full={full:?}|lower={lower}|transitions={}|peak={}|\n",stats.transitions,stats.peak);
                    print!("{line}");receipts.push_str(&line);
                }
            }
        }
    }
    assert_eq!(cases,192);
    assert_eq!(coverage.map(|c|c[0]),[40,21,6]);
    println!("CIPC225_CENSUS|cases={cases}|coverage={coverage:?}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC226: exact component decomposition and collision-free structural
// codebook for the weighted support-union bound, not for ring residues.
type Choice226=Vec<(u64,u32)>;
type Key226=(u32,u32,Vec<Choice226>);
type Book226=BTreeMap<Key226,u32>;
#[derive(Default)]
struct Census226{
    hits:usize,
    misses:usize,
    components:usize,
    transitions:usize,
    peak:usize,
}
fn relabel226(s:u64,vars:&[usize])->u64{
    vars.iter().enumerate().filter(|(_,v)|s&(1u64<<**v)!=0)
        .fold(0,|a,(i,_)|a|(1u64<<i))
}
fn component_bound226(factors:&[Poly224],selected:u64,p:u32,book:&mut Book226,stats:&mut Census226)
    ->Option<u32>{
    let mut groups:Vec<(u64,Vec<Choice226>)>=Vec::new();
    let mut floor=0u32;
    let mut covered=0u64;
    for f in factors{
        let a=choices225(f,selected,p);
        if a.is_empty(){return Some(p);}
        let mut scope=a.iter().fold(0,|s,&(t,_)|s|t);
        if scope==0{
            floor=floor.saturating_add(a.iter().map(|&(_,d)|d).min().unwrap());
            continue;
        }
        covered|=scope;
        let mut family=vec![a];
        for i in (0..groups.len()).rev(){
            if groups[i].0&scope!=0{
                let (s,mut members)=groups.swap_remove(i);
                scope|=s;
                family.append(&mut members);
            }
        }
        groups.push((scope,family));
    }
    floor=floor.saturating_add((selected&!covered).count_ones());
    if floor>=p{return Some(p);}
    groups.sort_by_key(|(s,_)|*s);
    stats.components+=groups.len();
    for (scope,family) in groups{
        let vars=scope_ids(scope);
        let mut canonical:Vec<Choice226>=family.into_iter().map(|a|{
            let mut q:Choice226=a.into_iter().map(|(s,d)|(relabel226(s,&vars),d)).collect();
            q.sort_unstable();q
        }).collect();
        canonical.sort_unstable();
        let width=scope.count_ones();
        let key=(p,width,canonical);
        let value=if let Some(&d)=book.get(&key){
            stats.hits+=1;d
        }else{
            stats.misses+=1;
            let g:Vec<Poly224>=key.2.iter().map(|a|a.iter().map(|&(s,d)|
                (s,JetRing::scalar(1u128<<d))).collect()).collect();
            let mut work=Union225::default();
            let result=union_bound225(&g,(1u64<<width)-1,p,32768,
                262144usize.saturating_sub(stats.transitions),&mut work);
            stats.transitions+=work.transitions;
            stats.peak=stats.peak.max(work.peak);
            let d=result?;
            book.insert(key,d);
            d
        };
        floor=floor.saturating_add(value);
        if floor>=p{return Some(p);}
    }
    Some(floor)
}
#[test]
fn cipc226_component_codebook_controls(){
    let mut checks=0;
    let mut book=Book226::new();
    for seed in 0..32usize{
        for p in [4,8,16]{
            let fs=[
                RingFactor221{scope:3,values:(0..4).map(|i|JetRing::lift((seed+3*i)%16)).collect()},
                RingFactor221{scope:12,values:(0..4).map(|i|JetRing::lift((seed*3+5*i+1)%16)).collect()},
                RingFactor221{scope:3,values:(0..4).map(|i|JetRing::scalar((2*i+seed) as u128)).collect()}
            ];
            let g:Vec<_>=fs.iter().map(|f|polynomial224(f,p)).collect();
            for selected in [7u64,31]{
                let direct=union_bound225(&g,selected,p,32768,262144,&mut Union225::default());
                assert_eq!(component_bound226(&g,selected,p,&mut book,&mut Census226::default()),direct);
                let shifted:Vec<Poly224>=g.iter().map(|f|f.iter().map(|(&s,&v)|(s<<7,v)).collect()).collect();
                assert_eq!(component_bound226(&shifted,selected<<7,p,&mut book,&mut Census226::default()),direct);
                checks+=2;
            }
        }
    }
    let g=[Poly224::from([(1,JetRing::scalar(1)),(2,JetRing::scalar(1))]),
        Poly224::from([(4,JetRing::scalar(1)),(8,JetRing::scalar(1))])];
    let mut book=Book226::new();
    let mut cold=Census226::default();
    assert_eq!(component_bound226(&g,15,8,&mut book,&mut cold),Some(2));
    assert_eq!((cold.hits,cold.misses),(1,1));
    let mut warm=Census226::default();
    assert_eq!(component_bound226(&g,15,8,&mut book,&mut warm),Some(2));
    assert_eq!((warm.hits,warm.misses,warm.transitions),(2,0,0));
    let mut changed=g;
    changed[1].insert(8,JetRing::scalar(2));
    assert_eq!(component_bound226(&changed,15,8,&mut book,&mut Census226::default()),
        union_bound225(&changed,15,8,32768,262144,&mut Union225::default()));
    assert_eq!(checks,384);
    println!("CIPC226_CONTROL|exact={checks}|reuse=2|mutation=1|status=PASS");
}
#[test]
fn cipc226_full_source_codebook(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let mut book=Book226::new();
    let mut coverage=[[0usize;5];3];
    let(mut cases,mut hits,mut misses,mut transitions,mut cold_transitions,mut direct_transitions)=(0,0,0,0,0,0);
    let mut receipts=String::new();
    let alive=(1u64<<48)-1;
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for t in [1,2]{
            for z in 0..16{
                let (fs,d,_)=normalize221(&base,&packets,t,JetRing::lift(z));
                let vf:Vec<_>=fs.iter().map(|f|BoundFactor{scope:f.scope,
                    values:f.values.iter().map(|&v|ring_valuation221(v,16)).collect()}).collect();
                let bound=bounded_extremum(vf.clone(),&order220(&vf),14,false);
                for (i,p) in [4u32,8,16].into_iter().enumerate(){
                    let (old,_)=separate221(&fs,p);
                    let v221=eliminate221(old,p,alive,12,32768).0;
                    let v222=eliminate222(fs.clone(),p,alive,12,32768).0;
                    let inherited=v221.is_some()||v222.is_some()||bound>=p;
                    let g:Vec<_>=fs.iter().map(|f|polynomial224(f,p)).collect();
                    let degree=select_bound224(&g,alive,p);
                    let sparse=sparse224(g.clone(),p,alive,32768,262144).0;
                    let selected=projected225(&g,alive,p);
                    let mut direct=Union225::default();
                    let proj=union_bound225(&g,selected,p,32768,131072,&mut direct);
                    let full=union_bound225(&g,alive,p,32768,262144,&mut direct);
                    let mut shared=Census226::default();
                    let mut cold=Census226::default();
                    let mut local=Book226::new();
                    let mut lower=degree.max(proj.unwrap_or(0)).max(full.unwrap_or(0));
                    for (s,reference) in [(selected,proj),(alive,full)]{
                        let warm=component_bound226(&g,s,p,&mut book,&mut shared);
                        let plain=component_bound226(&g,s,p,&mut local,&mut cold);
                        if let (Some(a),Some(b))=(warm,plain){assert_eq!(a,b);}
                        if let (Some(a),Some(b))=(warm,reference){assert_eq!(a,b);}
                        if let (Some(a),Some(b))=(plain,reference){assert_eq!(a,b);}
                        lower=lower.max(warm.unwrap_or(0)).max(plain.unwrap_or(0));
                    }
                    for v in [v221,v222,sparse].into_iter().flatten(){assert!(ring_valuation221(v,p)>=lower);}
                    let status=if inherited{0}
                        else if sparse.is_some(){1}
                        else if degree>=p||proj==Some(p)||full==Some(p){2}
                        else if lower>=p{3}else{4};
                    coverage[i][status]+=1;cases+=1;
                    hits+=shared.hits;misses+=shared.misses;transitions+=shared.transitions;
                    cold_transitions+=cold.transitions;direct_transitions+=direct.transitions;
                    let line=format!("CIPC226_CASE|groups={r}|node={t}|lift={z}|precision={p}|floor={d}|status={status}|lower={lower}|hits={}|misses={}|components={}|transitions={}|cold_transitions={}|direct_transitions={}|sparse={:?}\n",
                        shared.hits,shared.misses,shared.components,shared.transitions,cold.transitions,direct.transitions,sparse.map(|v|v.0));
                    print!("{line}");receipts.push_str(&line);
                }
            }
        }
    }
    assert_eq!(cases,192);
    assert_eq!(coverage.map(|c|c[0]),[40,21,6]);
    println!("CIPC226_CENSUS|cases={cases}|coverage={coverage:?}|book={}|hits={hits}|misses={misses}|transitions={transitions}|cold_transitions={cold_transitions}|direct_transitions={direct_transitions}|sha256={}|status=PASS",
        book.len(),hash_bytes(receipts.as_bytes()));
}


// CIPC227: reconstruct at wider precision from the authenticated source;
// never extend a residue by treating its missing high bits as zero.
fn normalize227(base:&[BoundFactor],packets:&[RegisteredPacket217],t:i64,z:JetRing,p:u32)
    ->(Vec<RingFactor221>,u32,usize){
    assert!((16..=64).contains(&p));
    let source_p=p+8;
    let mask=hermite_mask(source_p);
    let d=packet_denominator(4);
    let dv=hermite_valuation(d);
    let wide=hermite_mask(source_p+dv);
    let w:[[JetRing;4];4]=std::array::from_fn(|x|std::array::from_fn(|y|{
        let v=ring_packet(4,x as i64,y as i64,t,z,source_p);
        // Uncancelled numerator oracle at higher precision, independent of
        // the valuation-stripped packet multiplication.
        let mut n=JetRing::scalar(1);
        for k in -4..4{
            if k==y as i64-x as i64{continue;}
            let f=JetRing::scalar((t-k) as u128&wide).add(z.mul(JetRing::scalar(8),wide),wide);
            n=n.mul(f,wide);
        }
        assert_eq!(v.mul(JetRing::scalar(d as u128&wide),wide),n);
        v
    }));
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let mut forms=vec![BTreeMap::<usize,JetRing>::new();edges.len()];
    for packet in packets{
        for (x,&row) in packet.slots.iter().enumerate(){
            let Some(row)=row else{continue;};
            for (y,&col) in packet.slots.iter().enumerate(){
                let Some(col)=col else{continue;};
                let v=forms[row].entry(edges[col].1).or_insert(ring_zero());
                *v=v.add(w[x][y],mask);
            }
            forms[row].retain(|_,v|*v!=ring_zero());
        }
    }
    let(mut floor,mut cells)=(0,0);
    let factors=base.iter().enumerate().map(|(row,f)|{
        let vars:Vec<_>=forms[2*row].keys().chain(forms[2*row+1].keys()).copied()
            .collect::<BTreeSet<_>>().into_iter().collect();
        let [a,b,c,d]:[u32;4]=f.values.as_slice().try_into().unwrap();
        let co=[i128::from(a),i128::from(b)-i128::from(a),i128::from(c)-i128::from(a),
            i128::from(d)+i128::from(a)-i128::from(b)-i128::from(c)]
            .map(|x|JetRing::scalar(x as u128&mask));
        let table:Vec<_>=(0..1usize<<vars.len()).map(|bits|{
            let xy:[JetRing;2]=std::array::from_fn(|axis|{
                vars.iter().enumerate().filter(|&(i,_)|(bits>>i)&1==1)
                    .fold(ring_zero(),|s,(_,v)|s.add(*forms[2*row+axis].get(v).unwrap_or(&ring_zero()),mask))
            });
            let [x,y]=xy;
            let value=co[0].add(co[1].mul(x,mask),mask).add(co[2].mul(y,mask),mask)
                .add(co[3].mul(x,mask).mul(y,mask),mask);
            let oracle=f.values.iter().enumerate().fold(ring_zero(),|s,(i,&v)|{
                let product=xy.iter().enumerate().fold(JetRing::scalar(u128::from(v)),|a,(j,&u)|
                    a.mul(if (i>>j)&1==1{u}else{JetRing::scalar(1).sub(u,mask)},mask));
                s.add(product,mask)
            });
            assert_eq!(value,oracle);
            value
        }).collect();
        let d=table.iter().map(|&v|ring_valuation221(v,source_p)).min().unwrap();
        assert!(d<8);
        floor+=d;cells+=table.len();
        let values=table.into_iter().map(|v|{
            assert!(v.0.iter().all(|&x|x&((1u128<<d)-1)==0));
            let q=ring_mask221(ring_shift221(v,d),p);
            let m=hermite_mask(p+d);
            assert_eq!(q.0.map(|x|(x<<d)&m),v.0.map(|x|x&m));
            q
        }).collect();
        RingFactor221{scope:vars.iter().fold(0,|s,&v|s|(1u64<<v)),values}
    }).collect();
    (factors,floor,cells)
}

#[test]
fn cipc227_precision_controls(){
    let mut checks=0;
    for p in [24,32,48,64]{
        let mask=hermite_mask(p);
        for i in 0..16usize{
            let z=JetRing::lift(i);
            for t in [1,2]{
                for x in 0..4{
                    for y in 0..4{
                        let v=ring_packet(4,x,y,t,z,p);
                        assert_eq!(ring_mask221(v,16),ring_packet(4,x,y,t,z,16));
                        if ring_valuation221(v,p)==0{
                            assert_eq!(v.mul(v.inverse(p).unwrap(),mask),JetRing::scalar(1));
                        }
                        checks+=1;
                    }
                }
            }
        }
    }
    assert_eq!(checks,2048);
    println!("CIPC227_CONTROL|packet_reductions={checks}|status=PASS");
}
#[test]
fn cipc227_full_source_precision(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let alive=(1u64<<48)-1;
    let mut receipts=String::new();
    let mut coverage=[[0usize;4];4];
    let(mut cases,mut table_checks,mut cells,mut monotone_checks)=(0,0,0,0);
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for t in [1,2]{
            for z in 0..16{
                let (reference,floor,_)=normalize221(&base,&packets,t,JetRing::lift(z));
                let old:Vec<_>=reference.into_iter().map(|f|compress221(f,16)).collect();
                let g16:Vec<_>=old.iter().map(|f|polynomial224(f,16)).collect();
                let low_bound=select_bound224(&g16,alive,16);
                let (wide,d,c)=normalize227(&base,&packets,t,JetRing::lift(z),64);
                assert_eq!(d,floor);
                assert_eq!(wide.len(),old.len());
                cells+=c;
                for (a,b) in wide.iter().zip(&old){
                    let a=compress221(a.clone(),16);
                    assert_eq!(a.scope,b.scope);assert_eq!(a.values,b.values);
                    table_checks+=1;
                }
                let(mut previous,mut previous_p)=(None,16);
                for (i,p) in [24u32,32,48,64].into_iter().enumerate(){
                    let fs:Vec<_>=wide.iter().cloned().map(|f|compress221(f,p)).collect();
                    let g:Vec<_>=fs.iter().map(|f|polynomial224(f,p)).collect();
                    let lower=select_bound224(&g,alive,p);
                    let (value,stats)=if lower>=p{(Some(ring_zero()),Sparse224::default())}
                        else{sparse224(g,p,alive,32768,262144)};
                    let status=if lower>=p{0}else if value==Some(ring_zero()){1}
                        else if value.is_some(){2}else{3};
                    if let Some(v)=value{
                        if low_bound==16{assert_eq!(ring_mask221(v,16),ring_zero());}
                        if let Some(w)=previous{
                            assert_eq!(ring_mask221(v,previous_p),w);
                            monotone_checks+=1;
                        }
                        previous=Some(v);previous_p=p;
                    }
                    coverage[i][status]+=1;cases+=1;
                    let line=format!("CIPC227_CASE|groups={r}|node={t}|lift={z}|precision={p}|floor={floor}|lower={lower}|status={status}|pairs={}|entries={}|peak={}|width={}|value={:?}\n",stats.pairs,stats.entries,stats.peak,stats.width,value.map(|v|v.0));
                    print!("{line}");receipts.push_str(&line);
                }
            }
        }
    }
    assert_eq!(cases,256);
    assert_eq!(table_checks,64*572);
    println!("CIPC227_CENSUS|cases={cases}|table_checks={table_checks}|local_cells={cells}|monotone_checks={monotone_checks}|coverage={coverage:?}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC228: GF(2) translation invariance of each factor modulo 2^k.
// Intersect the local stabilizer subspaces and use a basis of their
// common nullspace as columns of a reversible Boolean coordinate map.
fn insert228(rows:&mut [u64;48],mut v:u64){
    while v!=0{
        let i=v.trailing_zeros() as usize;
        if rows[i]==0{rows[i]=v;return;}
        v^=rows[i];
    }
}
fn parity228(v:u64)->bool{v.count_ones()&1!=0}
fn basis228(factors:&[RingFactor221],n:usize,k:u32)->([u64;48],usize){
    let mut constraints=[0u64;48];
    for f in factors{
        let vars=scope_ids(f.scope);
        let values:Vec<_>=f.values.iter().map(|&v|ring_mask221(v,k)).collect();
        let sym:Vec<_>=(0..values.len()).filter(|&d|
            values.iter().enumerate().all(|(x,v)|*v==values[x^d])).collect();
        for a in 1..values.len(){
            if sym.iter().all(|&d|(a&d).count_ones()&1==0){
                let row=vars.iter().enumerate().filter(|&(i,_)|a&(1<<i)!=0)
                    .fold(0,|s,(_,&v)|s|(1u64<<v));
                insert228(&mut constraints,row);
            }
        }
    }
    let mut cols=[0u64;48];
    let mut nullity=0;
    for i in 0..n{
        let mut col=1u64<<i;
        if constraints[i]==0{
            nullity+=1;
            for j in (0..n).rev(){
                if constraints[j]!=0&&parity228(constraints[j]&col){col^=1u64<<j;}
            }
            assert!(constraints.iter().all(|&r|!parity228(r&col)));
        }
        cols[i]=col;
    }
    let mut rank=[0u64;48];
    for &c in cols.iter().take(n){insert228(&mut rank,c);}
    assert_eq!(rank.iter().filter(|&&x|x!=0).count(),n);
    (cols,nullity)
}
fn transform228(factors:&[RingFactor221],cols:&[u64;48],p:u32,cap:u32,budget:usize)
    ->(Option<Vec<RingFactor221>>,usize,u32){
    let(mut cells,mut width)=(0usize,0u32);
    let mut out=Vec::new();
    for f in factors{
        let vars=scope_ids(f.scope);
        let scope=cols.iter().enumerate().filter(|(_,c)|**c&f.scope!=0)
            .fold(0,|s,(i,_)|s|(1u64<<i));
        width=width.max(scope.count_ones());
        if width>cap{return (None,cells,width);}
        let n=1usize<<scope.count_ones();
        if n>budget.saturating_sub(cells){return (None,cells,width);}
        cells+=n;
        let axes=scope_ids(scope);
        let values=(0..n).map(|x|{
            let old=axes.iter().enumerate().filter(|&(i,_)|x&(1<<i)!=0)
                .fold(0,|s,(_,&i)|s^cols[i]);
            let local=vars.iter().enumerate().filter(|(_,v)|old&(1u64<<**v)!=0)
                .fold(0,|s,(i,_)|s|(1usize<<i));
            ring_mask221(f.values[local],p)
        }).collect();
        out.push(compress221(RingFactor221{scope,values},p));
    }
    (Some(out),cells,width)
}
#[test]
fn cipc228_translation_controls(){
    let mut checks=0;
    for seed in 0..32usize{
        for p in [4,8,16]{
            let mask=hermite_mask(p);
            let f=[
                RingFactor221{scope:3,values:(0..4).map(|i|
                    JetRing::lift((seed+3*((i as u32).count_ones() as usize&1))%16)).collect()},
                RingFactor221{scope:12,values:(0..4).map(|i|
                    JetRing::lift((seed*3+5*((i as u32).count_ones() as usize&1)+1)%16)).collect()}
            ];
            let expected=(0..16usize).fold(ring_zero(),|sum,i|
                sum.add(f[0].values[i&3].mul(f[1].values[i>>2],mask),mask));
            let (cols,nullity)=basis228(&f,4,1);
            assert!(nullity>=2);
            let g=transform228(&f,&cols,p,4,128).0.unwrap();
            let h:Vec<_>=g.iter().map(|f|polynomial224(f,p)).collect();
            assert!(ring_valuation221(expected,p)>=select_bound224(&h,15,p));
            assert_eq!(sparse224(h,p,15,32768,262144).0,Some(expected));
            checks+=1;
        }
    }
    let f=[RingFactor221{scope:3,values:[1,2,2,1].map(JetRing::scalar).to_vec()}];
    let (cols,nullity)=basis228(&f,2,1);
    assert_eq!(nullity,1);
    let g=transform228(&f,&cols,8,2,4).0.unwrap();
    assert_eq!(g[0].scope.count_ones(),1);
    assert!(transform228(&f,&cols,8,0,4).0.is_none());
    assert!(transform228(&f,&cols,8,2,0).0.is_none());
    let mut changed=f;changed[0].values[3]=JetRing::scalar(2);
    assert_eq!(basis228(&changed,2,1).1,0);
    assert_eq!(checks,96);
    println!("CIPC228_CONTROL|exact={checks}|symmetry_mutation=1|refusals=2|status=PASS");
}
#[test]
fn cipc228_full_source_translation(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let alive=(1u64<<48)-1;
    let mut receipts=String::new();
    let mut coverage=[[0usize;4];3];
    let mut cases=0;
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for z in 0..16{
            let (fs,d,_)=normalize221(&base,&packets,2,JetRing::lift(z));
            let vf:Vec<_>=fs.iter().map(|f|BoundFactor{scope:f.scope,
                values:f.values.iter().map(|&v|ring_valuation221(v,16)).collect()}).collect();
            let bound=bounded_extremum(vf.clone(),&order220(&vf),14,false);
            let (basis,nullity)=basis228(&fs,48,1);
            for (i,p) in [4u32,8,16].into_iter().enumerate(){
                let (old,_)=separate221(&fs,p);
                let v221=eliminate221(old,p,alive,12,32768).0;
                let v222=eliminate222(fs.clone(),p,alive,12,32768).0;
                let g:Vec<_>=fs.iter().map(|f|polynomial224(f,p)).collect();
                let lower=select_bound224(&g,alive,p);
                let sparse=sparse224(g,p,alive,32768,262144).0;
                let inherited=v221.is_some()||v222.is_some()||sparse.is_some()||bound>=p||lower>=p;
                let (transformed,cells,width)=transform228(&fs,&basis,p,12,131072);
                let(mut new_lower,mut value,mut work)=(0,None,Sparse224::default());
                if let Some(transformed)=transformed{
                    let h:Vec<_>=transformed.iter().map(|f|polynomial224(f,p)).collect();
                    new_lower=select_bound224(&h,alive,p);
                    if new_lower>=p{value=Some(ring_zero());}
                    else{(value,work)=sparse224(h,p,alive,32768,262144);}
                    for v in [v221,v222,sparse].into_iter().flatten(){
                        assert!(ring_valuation221(v,p)>=new_lower);
                        if let Some(w)=value{assert_eq!(v,w);}
                    }
                    if bound>=p||lower>=p{if let Some(w)=value{assert_eq!(w,ring_zero());}}
                }
                let status=if inherited{0}else if value==Some(ring_zero()){1}
                    else if value.is_some(){2}else{3};
                coverage[i][status]+=1;cases+=1;
                let line=format!("CIPC228_CASE|groups={r}|node=2|lift={z}|precision={p}|floor={d}|nullity={nullity}|lower={lower}|new_lower={new_lower}|status={status}|transform_cells={cells}|transform_width={width}|pairs={}|entries={}|value={:?}\n",work.pairs,work.entries,value.map(|v|v.0));
                print!("{line}");receipts.push_str(&line);
            }
        }
    }
    assert_eq!(cases,96);
    assert_eq!(coverage.map(|c|c[0]),[8,4,4]);
    println!("CIPC228_CENSUS|cases={cases}|coverage={coverage:?}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC229/230: coefficient-level source reconstruction and a certified
// degree ceiling for the normalized full contraction modulo 2^p.
struct JetTable229{scope:u64,coefficients:Vec<Vec<u128>>}
fn tables229(base:&[BoundFactor],packets:&[RegisteredPacket217],t:i64)
    ->(Vec<JetTable229>,u32,usize){
    let l=4usize;
    let p=80u32;
    let mask=hermite_mask(p);
    let size=4*l-1;
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let mut forms=vec![BTreeMap::<usize,Vec<u128>>::new();edges.len()];
    let w:Vec<Vec<_>>=(0..l).map(|x|(0..l).map(|y|
        hermite_packet(l as i64,x as i64,y as i64,t,size,p)).collect()).collect();
    for packet in packets{
        for (x,&row) in packet.slots.iter().take(l).enumerate(){
            let Some(row)=row else{continue;};
            for (y,&col) in packet.slots.iter().take(l).enumerate(){
                let Some(col)=col else{continue;};
                let v=edges[col].1;
                let poly=forms[row].entry(v).or_insert_with(||vec![0;size]);
                for (u,&c) in poly.iter_mut().zip(&w[x][y]){*u=u.wrapping_add(c)&mask;}
            }
            forms[row].retain(|_,v|v.iter().any(|&x|x!=0));
        }
    }
    let mut cells=0;
    let mut floor=0;
    let mut tables=Vec::new();
    for (row,f) in base.iter().enumerate(){
        let vars:Vec<_>=forms[2*row].keys().chain(forms[2*row+1].keys()).copied()
            .collect::<BTreeSet<_>>().into_iter().collect();
        let [a,b,c,d]:[u32;4]=f.values.as_slice().try_into().unwrap();
        let coeffs=[i128::from(a),i128::from(b)-i128::from(a),i128::from(c)-i128::from(a),
            i128::from(d)+i128::from(a)-i128::from(b)-i128::from(c)];
        let mut min=p;
        let mut coefficients=Vec::new();
        for bits in 0..1usize<<vars.len(){
            let xy:[Vec<u128>;2]=std::array::from_fn(|axis|{
                let mut out=vec![0u128;size];
                for (j,v) in vars.iter().enumerate(){
                    if bits&(1<<j)==0{continue;}
                    if let Some(poly)=forms[2*row+axis].get(v){
                        for (u,&c) in out.iter_mut().zip(poly){*u=u.wrapping_add(c)&mask;}
                    }
                }
                out
            });
            let cross=hermite_product(&xy[0],&xy[1],size,mask);
            let mut polynomial=vec![0u128;size];
            polynomial[0]=coeffs[0] as u128&mask;
            for (poly,c) in [(&xy[0],coeffs[1]),(&xy[1],coeffs[2]),(&cross,coeffs[3])]{
                for (x,&v) in polynomial.iter_mut().zip(poly){
                    *x=x.wrapping_add(v.wrapping_mul(c as u128))&mask;
                }
            }
            // Separate selector product oracle: original four truth rows,
            // no reliance on the multilinear coefficient formula above.
            let mut direct=vec![0u128;size];
            for (k,&v) in f.values.iter().enumerate(){
                let selectors:[Vec<u128>;2]=std::array::from_fn(|axis|{
                    if k&(1<<axis)!=0{return xy[axis].clone();}
                    let mut c:Vec<_>=xy[axis].iter().map(|&v|0u128.wrapping_sub(v)&mask).collect();
                    c[0]=c[0].wrapping_add(1)&mask;c
                });
                let prod=hermite_product(&selectors[0],&selectors[1],size,mask);
                for (x,q) in direct.iter_mut().zip(prod){*x=x.wrapping_add(q.wrapping_mul(u128::from(v)))&mask;}
            }
            assert_eq!(polynomial,direct);
            min=min.min(polynomial.iter().map(|v|v.trailing_zeros()).min().unwrap());
            coefficients.push(polynomial);
            cells+=1;
        }
        assert!(min<8);
        floor+=min;
        for poly in &mut coefficients{for c in poly{*c=(*c>>min)&hermite_mask(72);}}
        let scope=vars.iter().fold(0,|a,&v|a|(1u64<<v));
        tables.push(JetTable229{scope,coefficients});
    }
    (tables,floor,cells)
}

type Terms229=Vec<(u64,usize,u32)>;
fn terms229(f:&JetTable229,p:u32)->Terms229{
    let vars=scope_ids(f.scope);
    let mask=hermite_mask(p);
    let mut c=f.coefficients.clone();
    for poly in &mut c{for x in poly{*x&=mask;}}
    for i in 0..vars.len(){
        for j in 0..c.len(){
            if j&(1<<i)!=0{
                let prev=c[j^(1<<i)].clone();
                for (a,b) in c[j].iter_mut().zip(prev){*a=a.wrapping_sub(b)&mask;}
            }
        }
    }
    let mut terms=Vec::new();
    for (j,poly) in c.into_iter().enumerate(){
        let support=vars.iter().enumerate().filter(|&(i,_)|j&(1<<i)!=0)
            .fold(0,|s,(_,&v)|s|(1u64<<v));
        for (degree,x) in poly.into_iter().enumerate(){
            if x!=0{terms.push((support,degree,x.trailing_zeros()));}
        }
    }
    terms
}
// For a chosen support subset S, a term of the full Boolean sum has
// valuation >= |S|+sum_f(v_2(c_f)-|support_f intersect S|).
// Minima give a common floor; a max-degree knapsack gives a safe
// ceiling for terms whose lower bound is less than p.
fn degree229(terms:&[Terms229],selected:u64,p:u32)->(u32,Option<i32>,usize){
    let mut offset=i32::try_from(selected.count_ones()).unwrap();
    let mut choices=Vec::new();
    for f in terms{
        let a:Vec<_>=f.iter().filter(|&&(_,_,v)|v<p)
            .map(|&(s,d,v)|(v as i32-(s&selected).count_ones() as i32,d as i32)).collect();
        let Some(m)=a.iter().map(|&(c,_)|c).min()else{return (p,Some(-1),0);};
        offset+=m;
        choices.push(a.into_iter().map(|(c,d)|((c-m) as usize,d)).collect::<Vec<_>>());
    }
    let lower=offset.max(0).min(p as i32) as u32;
    if offset>=p as i32{return (p,Some(-1),0);}
    let limit=(p as i32-offset) as usize;
    if limit>2048{return (lower,None,0);}
    let mut dp=vec![-1i32;limit];
    dp[0]=0;
    let mut work=0usize;
    for f in choices{
        let mut best=BTreeMap::<usize,i32>::new();
        for (c,d) in f{if c<limit{best.entry(c).and_modify(|x|*x=(*x).max(d)).or_insert(d);}}
        let mut next=vec![-1i32;limit];
        for (i,&v) in dp.iter().enumerate(){
            if v<0{continue;}
            for (&c,&d) in &best{
                if i+c>=limit{continue;}
                work+=1;
                if work>2_000_000{return (lower,None,work);}
                next[i+c]=next[i+c].max(v+d);
            }
        }
        dp=next;
    }
    (lower,dp.into_iter().max(),work)
}
fn evaluated229(f:&JetTable229,z:JetRing,p:u32)->RingFactor221{
    let mask=hermite_mask(p);
    let values=f.coefficients.iter().map(|poly|poly.iter().rev().fold(ring_zero(),|a,&b|
        a.mul(z,mask).add(JetRing::scalar(b&mask),mask))).collect();
    RingFactor221{scope:f.scope,values}
}
#[test]
fn cipc229_degree_controls(){
    let mut checks=0;
    for seed in 0..32u128{
        for p in [4,8,16]{
            let mask=hermite_mask(p);
            let a=JetTable229{scope:1,coefficients:vec![vec![seed+1,2,4],vec![seed+3,4,8]]};
            let b=JetTable229{scope:1,coefficients:vec![vec![2,seed+1,8],vec![3,seed+2,16]]};
            let mut exact=[0u128;5];
            for (x,y) in a.coefficients.iter().zip(&b.coefficients){
                for (v,w) in exact.iter_mut().zip(hermite_product(x,y,5,mask)){*v=v.wrapping_add(w)&mask;}
            }
            let terms=[terms229(&a,p),terms229(&b,p)];
            let actual=exact.iter().rposition(|&v|v!=0).map_or(-1,|i|i as i32);
            let valuation=exact.iter().map(|v|v.trailing_zeros()).min().unwrap().min(p);
            for selected in [0,1]{
                let (lower,upper,_)=degree229(&terms,selected,p);
                assert!(lower<=valuation);
                assert!(upper.unwrap()>=actual);
                checks+=1;
            }
            let interpolation=JetInterpolation::new(5,p);
            let values:Vec<_>=interpolation.nodes.iter().map(|&z|{
                let x=evaluated229(&a,z,p);let y=evaluated229(&b,z,p);
                x.values.into_iter().zip(y.values).fold(ring_zero(),|v,(x,y)|v.add(x.mul(y,mask),mask))
            }).collect();
            assert_eq!(interpolation.interpolate(&values),exact.map(JetRing::scalar));
        }
    }
    assert_eq!(checks,192);
    println!("CIPC229_CONTROL|degree_checks={checks}|interpolation=96|status=PASS");
}
#[test]
fn cipc230_full_source_uniform_jets(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let alive=(1u64<<48)-1;
    let(mut cases,mut local_checks,mut jet_zero,mut jet_nonzero,mut unresolved)=(0,0,0,0,0);
    let mut receipts=String::new();
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for t in [1,2]{
            let (tables,floor,cells)=tables229(&base,&packets,t);
            assert_eq!(floor,if t==1{358}else{336});
            let mut samples=Vec::new();
            for z in 0..16{
                let z=JetRing::lift(z);
                let (wide,d,_)=normalize227(&base,&packets,t,z,64);
                let mut extra=0;
                let mut fs=Vec::new();
                for (table,reference) in tables.iter().zip(wide){
                    let mut f=evaluated229(table,z,72);
                    let local=f.values.iter().map(|&v|ring_valuation221(v,72)).min().unwrap();
                    assert!(local<8);
                    extra+=local;
                    for v in &mut f.values{*v=ring_mask221(ring_shift221(*v,local),64);}
                    let a=compress221(f,64);
                    let b=compress221(reference,64);
                    assert_eq!(a.scope,b.scope);assert_eq!(a.values,b.values);
                    fs.push(a);local_checks+=1;
                }
                assert_eq!(floor+extra,d);
                samples.push((fs,extra));
            }
            for p in [4u32,8,16,24,30,32,48,64]{
                let terms:Vec<_>=tables.iter().map(|f|terms229(f,p)).collect();
                let unit=terms.iter().flatten().filter(|&&(_,_,v)|v==0)
                    .fold(0,|a,&(s,_,_)|a|s);
                let mut lower=0;
                let mut upper=8008i32;
                let mut work=0;
                for selected in [0,alive,alive&!unit]{
                    let (a,b,c)=degree229(&terms,selected,p);
                    lower=lower.max(a);
                    if let Some(d)=b{upper=upper.min(d);}
                    work+=c;
                }
                let mut values=Vec::new();
                if (0..16).contains(&upper){
                    for (fs,extra) in &samples{
                        let v=if *extra>=p{Some(ring_zero())}else{
                            let q=p-*extra;
                            let g:Vec<_>=fs.iter().map(|f|polynomial224(f,q)).collect();
                            if select_bound224(&g,alive,q)>=q{Some(ring_zero())}
                            else{sparse224(g,q,alive,32768,262144).0}
                        };
                        if let Some(v)=v{
                            values.push(if *extra>=p{v}else{JetRing(v.0.map(|x|(x<<extra)&hermite_mask(p)))});
                        }else{break;}
                    }
                }
                let status=if upper<0{jet_zero+=1;0}
                    else if values.len()==16{
                        let interpolation=JetInterpolation::new(16,p);
                        let poly=interpolation.interpolate(&values);
                        assert!(poly.iter().all(|v|v.0[1..]==[0,0,0]));
                        assert!(poly.iter().skip(upper as usize+1).all(|&v|v==ring_zero()));
                        for (&z,&v) in interpolation.nodes.iter().zip(&values){
                            assert_eq!(ring_evaluate(&poly,z,hermite_mask(p)),v);
                        }
                        if poly.iter().all(|&v|v==ring_zero()){jet_zero+=1;0}
                        else{jet_nonzero+=1;1}
                    }else{unresolved+=1;2};
                cases+=1;
                let line=format!("CIPC230_CASE|groups={r}|node={t}|precision={p}|floor={floor}|cells={cells}|uniform_lower={lower}|degree_upper={upper}|samples={}|work={work}|status={status}\n",values.len());
                print!("{line}");receipts.push_str(&line);
            }
        }
    }
    assert_eq!(cases,32);assert_eq!(local_checks,36608);
    println!("CIPC230_CENSUS|cases={cases}|local_checks={local_checks}|zero_jets={jet_zero}|nonzero_jets={jet_nonzero}|unresolved={unresolved}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC231: component-local exact sparse residue cache. Unlike CIPC226's
// valuation-only keys, the key contains all four ring coefficients.
type ExactKey231=(u32,u32,Vec<Vec<(u64,[u128;4])>>);
type ExactBook231=BTreeMap<ExactKey231,JetRing>;
#[derive(Default)]
struct Work231{hits:usize,misses:usize,pairs:usize,entries:usize}
fn component231(factors:Vec<Poly224>,alive:u64,p:u32,book:&mut ExactBook231,work:&mut Work231)->Option<JetRing>{
    let mask=hermite_mask(p);
    let mut groups:Vec<(u64,Vec<Poly224>)>=Vec::new();
    let mut scalar=JetRing::scalar(1);
    let mut used=0u64;
    for f in factors{
        if f.is_empty(){return Some(ring_zero());}
        let mut s=scope224(&f);
        assert_eq!(s&!alive,0);
        if s==0{scalar=scalar.mul(f[&0],mask);continue;}
        used|=s;
        let mut members=vec![f];
        for i in (0..groups.len()).rev(){
            if groups[i].0&s!=0{
                let (t,mut g)=groups.swap_remove(i);
                s|=t;members.append(&mut g);
            }
        }
        groups.push((s,members));
    }
    let free=(alive&!used).count_ones();
    if free>=p{return Some(ring_zero());}
    scalar=scalar.mul(JetRing::scalar(1u128<<free),mask);
    groups.sort_by_key(|(s,_)|*s);
    let mut refused=false;
    for (s,g) in groups{
        if scalar==ring_zero(){return Some(scalar);}
        let vars=scope_ids(s);
        let mut keys:Vec<Vec<(u64,[u128;4])>>=g.into_iter().map(|f|{
            let mut v:Vec<_>=f.into_iter().map(|(m,c)|(relabel226(m,&vars),c.0)).collect();
            v.sort_unstable();v
        }).collect();
        keys.sort_unstable();
        let width=s.count_ones();
        let key=(p,width,keys);
        let value=if let Some(&v)=book.get(&key){work.hits+=1;Some(v)}else{
            work.misses+=1;
            let f=key.2.iter().map(|g|g.iter().map(|&(m,c)|(m,JetRing(c))).collect()).collect();
            let (v,w)=sparse224(f,p,(1u64<<width)-1,
                32768usize.saturating_sub(work.entries),262144usize.saturating_sub(work.pairs));
            work.entries+=w.entries;work.pairs+=w.pairs;
            if let Some(v)=v{if book.len()<4096{book.insert(key,v);}}
            v
        };
        if let Some(v)=value{scalar=scalar.mul(v,mask);}else{refused=true;}
    }
    if scalar==ring_zero()||!refused{Some(scalar)}else{None}
}
#[test]
fn cipc231_exact_message_controls(){
    let mut book=ExactBook231::new();
    let mut checks=0;
    for seed in 0..32usize{
        for p in [4,8,16]{
            let mask=hermite_mask(p);
            let f=[
                RingFactor221{scope:3,values:(0..4).map(|i|JetRing::lift((seed+3*i)%16)).collect()},
                RingFactor221{scope:12,values:(0..4).map(|i|JetRing::lift((seed*3+5*i+1)%16)).collect()}
            ];
            let expected=(0..32usize).fold(ring_zero(),|a,i|a.add(f[0].values[i&3].mul(f[1].values[(i>>2)&3],mask),mask));
            let g:Vec<_>=f.iter().map(|f|polynomial224(f,p)).collect();
            assert_eq!(component231(g.clone(),31,p,&mut book,&mut Work231::default()),Some(expected));
            let shifted=g.into_iter().map(|f|f.into_iter().map(|(m,c)|(m<<8,c)).collect()).collect();
            assert_eq!(component231(shifted,31<<8,p,&mut book,&mut Work231::default()),Some(expected));
            checks+=2;
        }
    }
    let f=Poly224::from([(0,JetRing::scalar(1)),(1,JetRing::scalar(1))]);
    let mut b=ExactBook231::new();
    assert_eq!(component231(vec![f.clone()],1,8,&mut b,&mut Work231::default()),Some(JetRing::scalar(3)));
    let mut warm=Work231::default();
    assert_eq!(component231(vec![f.clone()],1,8,&mut b,&mut warm),Some(JetRing::scalar(3)));
    assert_eq!((warm.hits,warm.misses,warm.pairs),(1,0,0));
    let mut changed=f;changed.insert(1,JetRing::scalar(2));
    assert_eq!(component231(vec![changed],1,8,&mut b,&mut Work231::default()),Some(JetRing::scalar(4)));
    assert_eq!(checks,192);
    println!("CIPC231_CONTROL|exact={checks}|reuse=1|mutation=1|status=PASS");
}
#[test]
fn cipc231_source_exact_messages(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let alive=(1u64<<48)-1;
    let mut book=ExactBook231::new();
    let mut receipts=String::new();
    let mut coverage=[[0usize;4];3];
    let(mut cases,mut hits,mut misses,mut pairs,mut baseline_pairs)=(0,0,0,0,0);
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for t in [1,2]{
            for z in 0..16{
                let (fs,d,_)=normalize221(&base,&packets,t,JetRing::lift(z));
                let vf:Vec<_>=fs.iter().map(|f|BoundFactor{scope:f.scope,
                    values:f.values.iter().map(|&v|ring_valuation221(v,16)).collect()}).collect();
                let bound=bounded_extremum(vf.clone(),&order220(&vf),14,false);
                for (i,p) in [4u32,8,16].into_iter().enumerate(){
                    let g:Vec<_>=fs.iter().map(|f|polynomial224(f,p)).collect();
                    let lower=select_bound224(&g,alive,p);
                    let (direct,old_work)=sparse224(g.clone(),p,alive,32768,262144);
                    let (old,_)=separate221(&fs,p);
                    let v221=eliminate221(old,p,alive,12,32768).0;
                    let v222=eliminate222(fs.clone(),p,alive,12,32768).0;
                    let inherited=direct.is_some()||v221.is_some()||v222.is_some()||bound>=p||lower>=p;
                    let mut work=Work231::default();
                    let value=component231(g,alive,p,&mut book,&mut work);
                    if let Some(v)=value{
                        for x in [direct,v221,v222].into_iter().flatten(){assert_eq!(v,x);}
                        if bound>=p||lower>=p{assert_eq!(v,ring_zero());}
                    }
                    let status=if inherited{0}else if value==Some(ring_zero()){1}else if value.is_some(){2}else{3};
                    coverage[i][status]+=1;cases+=1;
                    hits+=work.hits;misses+=work.misses;pairs+=work.pairs;baseline_pairs+=old_work.pairs;
                    let line=format!("CIPC231_CASE|groups={r}|node={t}|lift={z}|precision={p}|floor={d}|status={status}|hits={}|misses={}|pairs={}|direct_pairs={}|entries={}|value={:?}\n",
                        work.hits,work.misses,work.pairs,old_work.pairs,work.entries,value.map(|v|v.0));
                    print!("{line}");receipts.push_str(&line);
                }
            }
        }
    }
    assert_eq!(cases,192);assert_eq!(coverage.map(|c|c[0]),[40,36,36]);
    println!("CIPC231_CENSUS|cases={cases}|coverage={coverage:?}|book={}|hits={hits}|misses={misses}|pairs={pairs}|direct_pairs={baseline_pairs}|sha256={}|status=PASS",book.len(),hash_bytes(receipts.as_bytes()));
}

// CIPC232: explicitly budget the *full* degree envelope. The current
// u128 arithmetic cannot execute the general full Hermite restoration.
#[test]
fn cipc232_full_hermite_envelope_and_archived_crt(){
    let degree=572usize*14;
    let h=(degree+1).div_ceil(10);
    let nodes=[-3i64,-2,-1,1,2,3];
    let qs=nodes.map(|t|h*(2-hermite_valuation(t)) as usize);
    assert_eq!(degree,8008);assert_eq!(h,801);
    assert_eq!(qs.iter().sum::<usize>(),8010);
    let losses:Vec<_>=nodes.iter().zip(qs).map(|(&t,q)|{
        let valuation:i32=nodes.iter().zip(qs).filter(|(s,_)|**s!=t)
            .map(|(&s,k)|k as i32*(hermite_valuation(s) as i32-hermite_valuation(t-s) as i32)).sum();
        (-valuation+(q as i32-1)*(3-hermite_valuation(t) as i32)).max(0) as u32
    }).collect();
    assert_eq!(losses,[9609,2401,9609,9609,2401,9609]);
    assert_eq!(*losses.iter().max().unwrap(),9609);
    // Existing ordinary count is already independently reconstructed.
    // Recheck the permanent archived residues, not synthetic claim-derived ones.
    let receipt=include_str!("../../docs/collective-atlas/CIPC209-FULL-CRT.hbp");
    let lines:Vec<_>=receipt.lines().filter(|l|l.starts_with("CIPC209_GLOBAL|")).collect();
    let primes=crt_primes();
    assert_eq!(lines.len(),primes.len());
    let mut residues=Vec::new();
    for (i,(&p,line)) in primes.iter().zip(lines).enumerate(){
        let prefix=format!("CIPC209_GLOBAL|index={i}|prime={p}|shards=32|branch_ids=32768|residue=");
        let (r,tail)=line.strip_prefix(&prefix).unwrap().split_once("|expected=").unwrap();
        let r:u32=r.parse().unwrap();
        let expected:u32=tail.strip_suffix("|status=MATCH").unwrap().parse().unwrap();
        assert_eq!(r,expected);assert!(r<p);
        residues.push((p,r));
    }
    let x=crt_reconstruct(&residues).unwrap();
    assert_eq!(x,crt_claim());assert_eq!(word_bits(&x),1005);
    println!("CIPC232_ENVELOPE|degree={degree}|nodes=6|jet_coefficients=8010|max_loss=9609|ordinary_crt_primes=23|ordinary_count_bits=1005|full_hermite=HOLD|weighted_production=OPEN|status=PASS");
}


// CIPC233: a valuation-graded exact coefficient contraction. The grade
// is the nonnegative excess above a local support-adjusted minimum.
// Discarded grades provably vanish after summing all Boolean assignments.
fn coefficients233(f:&JetTable229,p:u32)->Vec<(u64,usize,u128)>{
    let vars=scope_ids(f.scope);
    let mask=hermite_mask(p);
    let mut c=f.coefficients.clone();
    for poly in &mut c{for x in poly{*x&=mask;}}
    for i in 0..vars.len(){
        for j in 0..c.len(){
            if j&(1<<i)!=0{
                let prev=c[j^(1<<i)].clone();
                for (a,b) in c[j].iter_mut().zip(prev){*a=a.wrapping_sub(b)&mask;}
            }
        }
    }
    let mut terms=Vec::new();
    for (j,poly) in c.into_iter().enumerate(){
        let support=vars.iter().enumerate().filter(|&(i,_)|j&(1<<i)!=0)
            .fold(0,|s,(_,&v)|s|(1u64<<v));
        for (degree,x) in poly.into_iter().enumerate(){
            if x!=0{terms.push((support,degree,x));}
        }
    }
    terms
}

type Graded233=BTreeMap<(u64,usize,u32),u128>;
#[derive(Default)]
struct Work233{
    input:usize,
    retained:usize,
    pairs:usize,
    entries:usize,
    peak:usize,
    width:u32,
    offset:i32,
    slack:u32,
}
fn offset233(terms:&[Vec<(u64,usize,u128)>],selected:u64,p:u32)->Option<(i32,Vec<i32>)>{
    let mut sum=selected.count_ones() as i32;
    let mut minima=Vec::new();
    for f in terms{
        let m=f.iter().filter(|&&(_,_,c)|c&hermite_mask(p)!=0)
            .map(|&(s,_,c)|c.trailing_zeros() as i32-(s&selected).count_ones() as i32).min()?;
        sum+=m;minima.push(m);
    }
    Some((sum,minima))
}
fn add233(g:&mut Graded233,key:(u64,usize,u32),c:u128,mask:u128){
    let v=g.get(&key).copied().unwrap_or(0).wrapping_add(c)&mask;
    if v==0{g.remove(&key);}else{g.insert(key,v);}
}
fn scope233(g:&Graded233)->u64{g.keys().fold(0,|s,&(m,_,_)|s|m)}
fn multiply233(a:&Graded233,b:&Graded233,p:u32,slack:u32,work:&mut Work233,cap:usize,budget:usize)
    ->Option<Graded233>{
    let mask=hermite_mask(p);
    let n=a.len().checked_mul(b.len())?;
    if n>budget.saturating_sub(work.pairs){return None;}
    work.pairs+=n;
    let mut out=Graded233::new();
    for (&(s,d,g),&x) in a{
        for (&(t,e,h),&y) in b{
            if g+h>=slack{continue;}
            add233(&mut out,(s|t,d+e,g+h),x.wrapping_mul(y),mask);
            work.peak=work.peak.max(out.len());
            if out.len()>cap{return None;}
        }
    }
    if out.len()>cap.saturating_sub(work.entries){return None;}
    work.entries+=out.len();
    Some(out)
}
fn recover233(tables:&[JetTable229],alive:u64,p:u32,cap:usize,budget:usize)
    ->(Option<Vec<u128>>,Work233){
    let mut work=Work233::default();
    let mask=hermite_mask(p);
    let terms:Vec<_>=tables.iter().map(|f|coefficients233(f,p)).collect();
    work.input=terms.iter().map(Vec::len).sum();
    if terms.iter().any(Vec::is_empty){return (Some(vec![0]),work);}
    let unit=terms.iter().flatten().filter(|&&(_,_,c)|c&1==1).fold(0,|s,&(m,_,_)|s|m);
    let (mut selected,(mut offset,mut minima))=[0,alive,alive&!unit].into_iter()
        .map(|s|(s,offset233(&terms,s,p).unwrap())).max_by_key(|(_,v)|v.0).unwrap();
    // Improve the certificate by deterministic coordinate toggles.
    for v in scope_ids(alive){
        let s=selected^(1u64<<v);
        let (a,b)=offset233(&terms,s,p).unwrap();
        if a>offset{selected=s;offset=a;minima=b;}
    }
    work.offset=offset;
    if offset>=p as i32{return (Some(vec![0]),work);}
    let slack=(p as i32-offset) as u32;
    work.slack=slack;
    let mut factors:Vec<Graded233>=terms.into_iter().zip(minima).map(|(f,m)|{
        f.into_iter().filter_map(|(s,d,c)|{
            let grade=(c.trailing_zeros() as i32-(s&selected).count_ones() as i32-m) as u32;
            (grade<slack).then_some(((s,d,grade),c))
        }).collect()
    }).collect();
    work.retained=factors.iter().map(BTreeMap::len).sum();
    let mut remaining=alive;
    let mut free=0u32;
    while remaining!=0{
        if factors.iter().any(BTreeMap::is_empty){return (Some(vec![0]),work);}
        let mut graph=[0u64;48];
        for f in &factors{
            let s=scope233(f);
            for v in scope_ids(s){graph[v]|=s&!(1u64<<v);}
        }
        let v=choose220(&graph,remaining);
        let bit=1u64<<v;
        remaining&=!bit;
        let (mut bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|scope233(f)&bit!=0);
        factors=rest;
        if bucket.is_empty(){free+=1;if free>=p{return (Some(vec![0]),work);}continue;}
        work.width=work.width.max(bucket.iter().fold(0,|s,f|s|scope233(f)).count_ones().saturating_sub(1));
        bucket.sort_by_key(BTreeMap::len);
        let mut product=bucket.remove(0);
        for f in bucket{
            let Some(g)=multiply233(&product,&f,p,slack,&mut work,cap,budget)else{return (None,work);};
            product=g;
            if product.is_empty(){return (Some(vec![0]),work);}
        }
        let mut message=Graded233::new();
        for ((s,d,g),c) in product{
            let c=if s&bit==0{c.wrapping_mul(2)}else{c};
            add233(&mut message,(s&!bit,d,g),c,mask);
        }
        work.peak=work.peak.max(message.len());
        if message.len()>cap.saturating_sub(work.entries){return (None,work);}
        work.entries+=message.len();
        factors.push(message);
    }
    factors.sort_by_key(BTreeMap::len);
    let mut product=Graded233::from([((0,0,0),1)]);
    for f in factors{
        let Some(g)=multiply233(&product,&f,p,slack,&mut work,cap,budget)else{return (None,work);};
        product=g;
        if product.is_empty(){return (Some(vec![0]),work);}
    }
    let n=product.keys().map(|&(_,d,_)|d).max().unwrap_or(0)+1;
    let mut coefficients=vec![0u128;n];
    for ((s,d,_),c) in product{
        assert_eq!(s,0);
        coefficients[d]=coefficients[d].wrapping_add(c<<free)&mask;
    }
    while coefficients.len()>1&&coefficients.last()==Some(&0){coefficients.pop();}
    (Some(coefficients),work)
}
#[test]
fn cipc233_graded_controls(){
    let mut checks=0;
    for seed in 0..32u128{
        for p in [4,8,16]{
            let mask=hermite_mask(p);
            let a=JetTable229{scope:1,coefficients:vec![vec![seed+1,2,4],vec![seed+3,4,8]]};
            let b=JetTable229{scope:3,coefficients:(0..4u128).map(|i|vec![i+seed+2,2*i+1,8]).collect()};
            let mut expected=vec![0u128;5];
            for i in 0..8usize{
                let poly=hermite_product(&a.coefficients[i&1],&b.coefficients[i&3],5,mask);
                for (x,y) in expected.iter_mut().zip(poly){*x=x.wrapping_add(y)&mask;}
            }
            while expected.len()>1&&expected.last()==Some(&0){expected.pop();}
            let tables=[a,b];
            let (value,_)=recover233(&tables,7,p,32768,262144);
            assert_eq!(value,Some(expected));
            checks+=1;
        }
    }
    let t=[JetTable229{scope:1,coefficients:vec![vec![1,1],vec![2,1]]},
        JetTable229{scope:1,coefficients:vec![vec![1,1],vec![3,1]]}];
    assert!(recover233(&t,1,8,32768,0).0.is_none());
    assert!(recover233(&t,1,8,0,262144).0.is_none());
    assert_eq!(checks,96);
    println!("CIPC233_CONTROL|exact={checks}|refusals=2|status=PASS");
}
#[test]
fn cipc233_full_source_graded(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let alive=(1u64<<48)-1;
    let mut receipts=String::new();
    let(mut cases,mut zeros,mut nonzeros,mut unresolved,mut checks)=(0,0,0,0,0);
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for t in [1,2]{
            let (tables,floor,_)=tables229(&base,&packets,t);
            let precisions: &[u32]=if t==1{&[30,31,32,36,48]}else{&[4,8,16]};
            for &p in precisions{
                let (value,work)=recover233(&tables,alive,p,32768,262144);
                let mut degree=-1i32;
                let mut digest=String::from("NONE");
                let mut coefficient_record=String::from("NONE");
                let status=if let Some(poly)=value{
                    degree=poly.iter().rposition(|&c|c!=0).map_or(-1,|i|i as i32);
                    if t==1{
                        assert!(poly.iter().all(|c|c&hermite_mask(p.min(30))==0));
                        if p>=32{assert!(degree<=p as i32+21);}
                    }
                    let mask=hermite_mask(p);
                    let coeff:Vec<_>=poly.iter().copied().map(JetRing::scalar).collect();
                    for z in 0..16{
                        let z=JetRing::lift(z);
                        let g:Vec<_>=tables.iter().map(|f|polynomial224(&evaluated229(f,z,p),p)).collect();
                        let bound=select_bound224(&g,alive,p);
                        let v=ring_evaluate(&coeff,z,mask);
                        assert!(ring_valuation221(v,p)>=bound);
                        if let Some(w)=sparse224(g,p,alive,32768,262144).0{assert_eq!(v,w);checks+=1;}
                    }
                    let bytes:Vec<_>=poly.iter().flat_map(|c|c.to_le_bytes()).collect();
                    digest=hash_bytes(&bytes);
                    coefficient_record=poly.iter().map(|c|format!("{c:x}")).collect::<Vec<_>>().join(",");
                    if degree<0{zeros+=1;0}else{nonzeros+=1;1}
                }else{unresolved+=1;2};
                cases+=1;
                let line=format!("CIPC233_CASE|groups={r}|node={t}|precision={p}|floor={floor}|offset={}|slack={}|input={}|retained={}|width={}|pairs={}|entries={}|peak={}|degree={degree}|coefficient_sha256={digest}|coefficients={coefficient_record}|status={status}\n",work.offset,work.slack,work.input,work.retained,work.width,work.pairs,work.entries,work.peak);
                print!("{line}");receipts.push_str(&line);
            }
        }
    }
    assert_eq!(cases,16);
    println!("CIPC233_CENSUS|cases={cases}|zero_jets={zeros}|nonzero_jets={nonzeros}|unresolved={unresolved}|sample_checks={checks}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC234: absorb the support-adjusted valuation into a weighted
// Boolean quotient algebra. Selected axes satisfy y_i^2=2*y_i;
// their summation functional maps both 1 and y_i to 1.
// The outer factor 2^offset restores the original Boolean sum.
type Weighted234=BTreeMap<(u64,usize),u128>;
#[derive(Default)]
struct Work234{
    input:usize,
    retained:usize,
    pairs:usize,
    entries:usize,
    peak:usize,
    width:u32,
    offset:u32,
    precision:u32,
}
fn add234(f:&mut Weighted234,k:(u64,usize),c:u128,mask:u128){
    let v=f.get(&k).copied().unwrap_or(0).wrapping_add(c)&mask;
    if v==0{f.remove(&k);}else{f.insert(k,v);}
}
fn scope234(f:&Weighted234)->u64{f.keys().fold(0,|s,&(m,_)|s|m)}
fn multiply234(a:&Weighted234,b:&Weighted234,selected:u64,work:&mut Work234,cap:usize,budget:usize)
    ->Option<Weighted234>{
    let p=work.precision;
    let mask=hermite_mask(p);
    let n=a.len().checked_mul(b.len())?;
    if n>budget.saturating_sub(work.pairs){return None;}
    work.pairs+=n;
    let mut out=Weighted234::new();
    for (&(s,d),&x) in a{
        for (&(t,e),&y) in b{
            let shift=(s&t&selected).count_ones();
            if shift>=p{continue;}
            add234(&mut out,(s|t,d+e),x.wrapping_mul(y)<<shift,mask);
            work.peak=work.peak.max(out.len());
            if out.len()>cap{return None;}
        }
    }
    if out.len()>cap.saturating_sub(work.entries){return None;}
    work.entries+=out.len();
    Some(out)
}
fn scaled234(c:u128,exponent:i32,p:u32)->u128{
    let mask=hermite_mask(p);
    if exponent>=0{
        let shift=exponent as u32;
        assert!(shift<128);
        if shift!=0{assert_eq!(c&hermite_mask(shift),0);}
        (c>>shift)&mask
    }else{
        let shift=exponent.unsigned_abs();
        if shift>=p{0}else{(c<<shift)&mask}
    }
}
fn recover234(tables:&[JetTable229],alive:u64,p:u32,cap:usize,budget:usize)
    ->(Option<Vec<u128>>,Work234){
    let mut work=Work234::default();
    let terms:Vec<_>=tables.iter().map(|f|coefficients233(f,p)).collect();
    work.input=terms.iter().map(Vec::len).sum();
    if terms.iter().any(Vec::is_empty){return (Some(vec![0]),work);}
    let unit=terms.iter().flatten().filter(|&&(_,_,c)|c&1==1).fold(0,|s,&(m,_,_)|s|m);
    let (mut selected,(mut offset,mut minima))=[0,alive,alive&!unit].into_iter()
        .map(|s|(s,offset233(&terms,s,p).unwrap())).max_by_key(|(_,v)|v.0).unwrap();
    for v in scope_ids(alive){
        let s=selected^(1u64<<v);
        let (a,b)=offset233(&terms,s,p).unwrap();
        if a>offset{selected=s;offset=a;minima=b;}
    }
    assert!(offset>=0);
    work.offset=offset as u32;
    if work.offset>=p{return (Some(vec![0]),work);}
    let q=p-work.offset;
    work.precision=q;
    let mask=hermite_mask(q);
    let mut factors:Vec<Weighted234>=terms.into_iter().zip(minima).map(|(f,m)|{
        f.into_iter().filter_map(|(s,d,c)|{
            let v=scaled234(c,m+(s&selected).count_ones() as i32,q);
            (v!=0).then_some(((s,d),v))
        }).collect()
    }).collect();
    work.retained=factors.iter().map(BTreeMap::len).sum();
    let mut remaining=alive;
    let mut free=0;
    while remaining!=0{
        if factors.iter().any(BTreeMap::is_empty){return (Some(vec![0]),work);}
        let mut graph=[0u64;48];
        for f in &factors{
            let s=scope234(f);
            for v in scope_ids(s){graph[v]|=s&!(1u64<<v);}
        }
        let v=choose220(&graph,remaining);
        let bit=1u64<<v;
        remaining&=!bit;
        let (mut bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|scope234(f)&bit!=0);
        factors=rest;
        if bucket.is_empty(){
            if selected&bit==0{free+=1;if free>=q{return (Some(vec![0]),work);}}
            continue;
        }
        work.width=work.width.max(bucket.iter().fold(0,|s,f|s|scope234(f)).count_ones().saturating_sub(1));
        bucket.sort_by_key(BTreeMap::len);
        let mut product=bucket.remove(0);
        for f in bucket{
            let Some(g)=multiply234(&product,&f,selected,&mut work,cap,budget)else{return (None,work);};
            product=g;
            if product.is_empty(){return (Some(vec![0]),work);}
        }
        let mut message=Weighted234::new();
        for ((s,d),c) in product{
            let v=if selected&bit==0&&s&bit==0{c.wrapping_mul(2)}else{c};
            add234(&mut message,(s&!bit,d),v,mask);
        }
        work.peak=work.peak.max(message.len());
        if message.len()>cap.saturating_sub(work.entries){return (None,work);}
        work.entries+=message.len();
        factors.push(message);
    }
    factors.sort_by_key(BTreeMap::len);
    let mut product=Weighted234::from([((0,0),1)]);
    for f in factors{
        let Some(g)=multiply234(&product,&f,selected,&mut work,cap,budget)else{return (None,work);};
        product=g;
        if product.is_empty(){return (Some(vec![0]),work);}
    }
    let n=product.keys().map(|&(_,d)|d).max().unwrap_or(0)+1;
    let mut coefficients=vec![0u128;n];
    for ((s,d),c) in product{
        assert_eq!(s,0);
        coefficients[d]=((c<<free)&mask)<<work.offset;
    }
    while coefficients.len()>1&&coefficients.last()==Some(&0){coefficients.pop();}
    (Some(coefficients),work)
}
#[test]
fn cipc234_weighted_controls(){
    let mut checks=0;
    for seed in 0..32u128{
        for p in [4,8,16]{
            let mask=hermite_mask(p);
            let a=JetTable229{scope:1,coefficients:vec![vec![seed+1,2,4],vec![seed+3,4,8]]};
            let b=JetTable229{scope:3,coefficients:(0..4u128).map(|i|vec![i+seed+2,2*i+1,8]).collect()};
            let mut expected=vec![0u128;5];
            for i in 0..8usize{
                for (x,y) in expected.iter_mut().zip(hermite_product(&a.coefficients[i&1],&b.coefficients[i&3],5,mask)){
                    *x=x.wrapping_add(y)&mask;
                }
            }
            while expected.len()>1&&expected.last()==Some(&0){expected.pop();}
            let tables=[a,b];
            assert_eq!(recover234(&tables,7,p,32768,262144).0,Some(expected));
            checks+=1;
        }
    }
    let a=Weighted234::from([((1,0),1)]);
    let mut work=Work234{precision:4,..Work234::default()};
    assert_eq!(multiply234(&a,&a,1,&mut work,100,100),Some(Weighted234::from([((1,0),2)])));
    assert_eq!(multiply234(&a,&a,0,&mut work,100,100),Some(a));
    assert_eq!(scaled234(3,-2,8),12);
    assert_eq!(scaled234(12,2,8),3);
    let t=[JetTable229{scope:1,coefficients:vec![vec![1,1],vec![2,1]]},
        JetTable229{scope:1,coefficients:vec![vec![1,1],vec![3,1]]}];
    assert!(recover234(&t,1,8,32768,0).0.is_none());
    assert!(recover234(&t,1,8,0,262144).0.is_none());
    assert_eq!(checks,96);
    println!("CIPC234_CONTROL|exact={checks}|overlap=2|scaling=2|refusals=2|status=PASS");
}
#[test]
fn cipc234_full_source_weighted(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let alive=(1u64<<48)-1;
    let mut receipts=String::new();
    let(mut cases,mut zero,mut nonzero,mut unresolved,mut cross_checks,mut sample_checks)=(0,0,0,0,0,0);
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        for t in [1,2]{
            let (tables,floor,_)=tables229(&base,&packets,t);
            let precisions:&[u32]=if t==1{&[30,31,32,36,48,64]}else{&[4,8,16,24]};
            let mut previous:Option<(u32,Vec<u128>)>=None;
            for &p in precisions{
                let (old,old_work)=recover233(&tables,alive,p,32768,262144);
                let (value,work)=recover234(&tables,alive,p,32768,262144);
                let(mut degree,mut digest,mut record)=(-1i32,String::from("NONE"),String::from("NONE"));
                let status=if let Some(poly)=value{
                    if let Some(v)=old{assert_eq!(v,poly);cross_checks+=1;}
                    if let Some((low,old))=&previous{
                        let mask=hermite_mask(*low);
                        let mut reduced:Vec<_>=poly.iter().map(|v|v&mask).collect();
                        while reduced.len()>1&&reduced.last()==Some(&0){reduced.pop();}
                        assert_eq!(&reduced,old);
                    }
                    degree=poly.iter().rposition(|&c|c!=0).map_or(-1,|i|i as i32);
                    if t==1{
                        assert!(poly.iter().all(|c|c&hermite_mask(p.min(30))==0));
                        if p>=32{assert!(degree<=p as i32+21);}
                    }
                    let mask=hermite_mask(p);
                    let coeff:Vec<_>=poly.iter().copied().map(JetRing::scalar).collect();
                    for z in 0..16{
                        let z=JetRing::lift(z);
                        let g:Vec<_>=tables.iter().map(|f|polynomial224(&evaluated229(f,z,p),p)).collect();
                        let v=ring_evaluate(&coeff,z,mask);
                        assert!(ring_valuation221(v,p)>=select_bound224(&g,alive,p));
                        if let Some(w)=sparse224(g,p,alive,32768,262144).0{assert_eq!(v,w);sample_checks+=1;}
                    }
                    digest=hash_bytes(&poly.iter().flat_map(|c|c.to_le_bytes()).collect::<Vec<_>>());
                    record=poly.iter().map(|c|format!("{c:x}")).collect::<Vec<_>>().join(",");
                    previous=Some((p,poly));
                    if degree<0{zero+=1;0}else{nonzero+=1;1}
                }else{unresolved+=1;2};
                cases+=1;
                let line=format!("CIPC234_CASE|groups={r}|node={t}|precision={p}|floor={floor}|offset={}|quotient_precision={}|input={}|retained={}|pairs={}|graded_pairs={}|entries={}|peak={}|width={}|degree={degree}|coefficient_sha256={digest}|coefficients={record}|status={status}\n",work.offset,work.precision,work.input,work.retained,work.pairs,old_work.pairs,work.entries,work.peak,work.width);
                print!("{line}");receipts.push_str(&line);
            }
        }
    }
    assert_eq!(cases,20);
    println!("CIPC234_CENSUS|cases={cases}|zero_jets={zero}|nonzero_jets={nonzero}|unresolved={unresolved}|graded_checks={cross_checks}|sample_checks={sample_checks}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC235: independently evaluate the first normalized coefficient layer
// in GF(256) using X^8+X^4+X^3+X+1, not the degree-four JetRing.
fn gf235(mut a:u8,mut b:u8)->u8{
    let mut c=0u8;
    for _ in 0..8{
        if b&1!=0{c^=a;}
        a=(a<<1)^if a&128!=0{0x1b}else{0};
        b>>=1;
    }
    c
}
fn inv235(a:u8)->u8{
    assert_ne!(a,0);
    let(mut out,mut x,mut n)=(1,a,254u8);
    while n!=0{
        if n&1!=0{out=gf235(out,x);}
        x=gf235(x,x);n>>=1;
    }
    out
}
fn eval235(coeff:&[u8],z:u8)->u8{
    coeff.iter().rev().fold(0,|a,&c|gf235(a,z)^c)
}
fn interpolate235(values:&[u8])->Vec<u8>{
    assert!(!values.is_empty()&&values.len()<=256);
    let n=values.len();
    let mut dd=values.to_vec();
    for k in 1..n{
        for i in (k..n).rev(){
            dd[i]=gf235(dd[i]^dd[i-1],inv235(i as u8^(i-k) as u8));
        }
    }
    let mut out=vec![dd[n-1]];
    for k in (0..n-1).rev(){
        let mut next=vec![0u8;out.len()+1];next[0]=dd[k];
        for (j,&c) in out.iter().enumerate(){next[j]^=gf235(c,k as u8);next[j+1]^=c;}
        out=next;
    }
    while out.len()>1&&out.last()==Some(&0){out.pop();}
    out
}
type Field235=BTreeMap<u64,u8>;
fn add235(f:&mut Field235,s:u64,c:u8){
    let v=f.get(&s).copied().unwrap_or(0)^c;
    if v==0{f.remove(&s);}else{f.insert(s,v);}
}
fn scope235(f:&Field235)->u64{f.keys().fold(0,|a,&b|a|b)}
fn product235(a:&Field235,b:&Field235,selected:u64,pairs:&mut usize)->Option<Field235>{
    let work=a.len().checked_mul(b.len())?;
    if work>262144usize.saturating_sub(*pairs){return None;}
    *pairs+=work;
    let mut c=Field235::new();
    for (&s,&x) in a{
        for (&t,&y) in b{
            if s&t&selected==0{add235(&mut c,s|t,gf235(x,y));}
            if c.len()>32768{return None;}
        }
    }
    Some(c)
}
fn contract235(mut factors:Vec<Field235>,mut alive:u64,selected:u64)->(Option<u8>,usize){
    let(mut pairs,mut entries)=(0,0);
    while alive!=0{
        if factors.iter().any(BTreeMap::is_empty){return (Some(0),pairs);}
        let mut graph=[0u64;48];
        for f in &factors{
            let s=scope235(f);
            for v in scope_ids(s){graph[v]|=s&!(1u64<<v);}
        }
        let v=choose220(&graph,alive);
        let bit=1u64<<v;alive&=!bit;
        let(mut bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|scope235(f)&bit!=0);
        factors=rest;
        if bucket.is_empty(){
            if selected&bit==0{return (Some(0),pairs);}
            continue;
        }
        bucket.sort_by_key(BTreeMap::len);
        let mut q=bucket.remove(0);
        for f in bucket{
            let Some(g)=product235(&q,&f,selected,&mut pairs)else{return (None,pairs);};
            entries+=g.len();
            if entries>32768{return (None,pairs);}
            q=g;
        }
        let mut msg=Field235::new();
        for (s,c) in q{
            if selected&bit!=0||s&bit!=0{add235(&mut msg,s&!bit,c);}
        }
        entries+=msg.len();
        if entries>32768{return (None,pairs);}
        factors.push(msg);
    }
    let mut value=1;
    for f in factors{
        if f.is_empty(){return (Some(0),pairs);}
        assert_eq!(scope235(&f),0);
        value=gf235(value,f[&0]);
    }
    (Some(value),pairs)
}
#[test]
fn cipc235_field_controls(){
    for a in 1..=255u8{assert_eq!(gf235(a,inv235(a)),1);}
    let mut checks=0;
    for seed in 0..32usize{
        for n in [16,40,64]{
            let coeff:Vec<_>=(0..n).map(|i|(seed*17+i*13+1) as u8).collect();
            let values:Vec<_>=(0..n).map(|i|eval235(&coeff,i as u8)).collect();
            let mut expected=coeff;
            while expected.len()>1&&expected.last()==Some(&0){expected.pop();}
            assert_eq!(interpolate235(&values),expected);
            checks+=1;
        }
    }
    let f=Field235::from([(0,7),(1,3)]);
    let g=Field235::from([(0,5),(1,9)]);
    // selected: y^2=0, functional(1)=functional(y)=1
    assert_eq!(contract235(vec![f.clone(),g.clone()],1,1).0,
        Some(gf235(7,5)^gf235(7,9)^gf235(3,5)));
    // ordinary Boolean sum: functional(1)=0, functional(x)=1
    assert_eq!(contract235(vec![f,g],1,0).0,Some(gf235(7,9)^gf235(3,5)^gf235(3,9)));
    assert_eq!(checks,96);
    println!("CIPC235_CONTROL|inverses=255|interpolation={checks}|functional=2|status=PASS");
}
#[test]
fn cipc235_source_first_layer(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let alive=(1u64<<48)-1;
    let p=31u32;
    let(mut cases,mut recovered,mut points)=(0,0,0);
    let mut receipts=String::new();
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        let (tables,floor,_)=tables229(&base,&packets,1);
        assert_eq!(floor,358);
        let terms:Vec<_>=tables.iter().map(|f|coefficients233(f,p)).collect();
        let unit=terms.iter().flatten().filter(|&&(_,_,c)|c&1==1).fold(0,|s,&(m,_,_)|s|m);
        let selected=alive&!unit;
        let (offset,minima)=offset233(&terms,selected,p).unwrap();
        assert_eq!(offset,30);
        let weighted:Vec<Vec<(u64,usize)>>=terms.into_iter().zip(minima).map(|(f,m)|{
            f.into_iter().filter_map(|(s,d,c)|{
                let exponent=m+(s&selected).count_ones() as i32;
                (c.trailing_zeros() as i32==exponent).then_some((s,d))
            }).collect()
        }).collect();
        let degree=weighted.iter().map(|f|f.iter().map(|&(_,d)|d).max().unwrap_or(0)).sum::<usize>();
        let mut values=Vec::new();
        let mut total_pairs=0usize;
        let mut refusal=0;
        if degree<256{
            for z in 0..=255u8{
                let mut powers=vec![1;degree+1];
                for i in 1..powers.len(){powers[i]=gf235(powers[i-1],z);}
                let f:Vec<_>=weighted.iter().map(|t|{
                    let mut g=Field235::new();
                    for &(s,d) in t{add235(&mut g,s,powers[d]);}
                    g
                }).collect();
                let (v,pairs)=contract235(f,alive,selected);
                total_pairs+=pairs;
                if let Some(v)=v{values.push(v);points+=1;}else{refusal+=1;break;}
            }
        }
        let mut actual=-1i32;
        let mut record=String::from("NONE");
        let mut digest=String::from("NONE");
        let mut status=2;
        if values.len()==256{
            let coeff=interpolate235(&values[..degree+1]);
            assert!(coeff.iter().all(|&v|v<=1));
            for (i,&v) in values.iter().enumerate(){assert_eq!(eval235(&coeff,i as u8),v);}
            let (reference,_)=recover233(&tables,alive,p,32768,262144);
            let restored:Vec<_>=coeff.iter().map(|&c|u128::from(c)<<30).collect();
            assert_eq!(reference,Some(restored.clone()));
            let (weighted,_)=recover234(&tables,alive,p,32768,262144);
            if let Some(w)=weighted{assert_eq!(w,restored);}
            actual=coeff.iter().rposition(|&v|v!=0).map_or(-1,|i|i as i32);
            record=coeff.iter().map(|&v|if v==0{'0'}else{'1'}).collect();
            digest=hash_bytes(&coeff);
            recovered+=1;
            status=if actual<0{0}else{1};
        }
        cases+=1;
        let line=format!("CIPC235_CASE|groups={r}|node=1|precision={p}|floor={floor}|offset={offset}|degree_bound={degree}|degree={actual}|points={}|refusals={refusal}|pairs={total_pairs}|coefficient_bits={record}|sha256={digest}|status={status}\n",values.len());
        print!("{line}");receipts.push_str(&line);
    }
    assert_eq!(cases,2);
    println!("CIPC235_CENSUS|cases={cases}|recovered={recovered}|points={points}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC236: the first two normalized coefficient layers over the
// unramified dyadic extension (Z/4)[X]/(X^8+X^4+X^3+X+1).
// Each u16 holds eight coefficients of two bits each.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Ring236(u16);
impl Ring236{
    fn lift(x:u8)->Self{
        Self((0..8).fold(0,|a,i|a|(u16::from((x>>i)&1)<<(2*i))))
    }
    fn residue(self)->u8{
        (0..8).fold(0,|a,i|a|(((self.0>>(2*i))&1) as u8)<<i)
    }
    fn add(self,b:Self)->Self{Self((self.0^b.0)^((self.0&b.0&0x5555)<<1))}
    fn neg(self)->Self{Self(self.0^((self.0&0x5555)<<1))}
    fn twice(self)->Self{Self((self.0&0x5555)<<1)}
    fn mul(self,b:Self)->Self{
        let mut c=[0u8;15];
        for i in 0..8{
            let a=((self.0>>(2*i))&3) as u8;
            if a==0{continue;}
            for j in 0..8{
                let b=((b.0>>(2*j))&3) as u8;
                c[i+j]=(c[i+j]+a*b)&3;
            }
        }
        for i in (8..15).rev(){
            let v=c[i];
            for k in [8,7,5,4]{c[i-k]=c[i-k].wrapping_sub(v)&3;}
        }
        Self(c[..8].iter().enumerate().fold(0,|a,(i,&v)|a|(u16::from(v)<<(2*i))))
    }
    fn inverse(self)->Self{
        let u=Self::lift(inv235(self.residue()));
        let v=u.mul(Self(2).add(self.mul(u).neg()));
        assert_eq!(self.mul(v),Self(1));v
    }
}
fn eval236(coeff:&[Ring236],z:Ring236)->Ring236{
    coeff.iter().rev().fold(Ring236(0),|a,&c|a.mul(z).add(c))
}
fn interpolate236(values:&[Ring236])->Vec<Ring236>{
    assert!(!values.is_empty()&&values.len()<=256);
    let n=values.len();
    let mut dd=values.to_vec();
    for k in 1..n{
        for i in (k..n).rev(){
            let a=Ring236::lift(i as u8);
            let b=Ring236::lift((i-k) as u8);
            dd[i]=dd[i].add(dd[i-1].neg()).mul(a.add(b.neg()).inverse());
        }
    }
    let mut out=vec![dd[n-1]];
    for k in (0..n-1).rev(){
        let mut next=vec![Ring236(0);out.len()+1];next[0]=dd[k];
        let z=Ring236::lift(k as u8).neg();
        for (j,&c) in out.iter().enumerate(){
            next[j]=next[j].add(c.mul(z));next[j+1]=next[j+1].add(c);
        }
        out=next;
    }
    while out.len()>1&&out.last()==Some(&Ring236(0)){out.pop();}
    out
}
type Message236=BTreeMap<u64,Ring236>;
#[derive(Default)]
struct Work236{pairs:usize,entries:usize,peak:usize,width:u32}
fn add236(f:&mut Message236,s:u64,c:Ring236){
    let v=f.get(&s).copied().unwrap_or(Ring236(0)).add(c);
    if v.0==0{f.remove(&s);}else{f.insert(s,v);}
}
fn scope236(f:&Message236)->u64{f.keys().fold(0,|a,&b|a|b)}
fn product236(a:&Message236,b:&Message236,selected:u64,w:&mut Work236)->Option<Message236>{
    let work=a.len().checked_mul(b.len())?;
    if work>262144usize.saturating_sub(w.pairs){return None;}
    w.pairs+=work;
    let mut c=Message236::new();
    for (&s,&x) in a{
        for (&t,&y) in b{
            let overlap=(s&t&selected).count_ones();
            if overlap>=2{continue;}
            let v=x.mul(y);
            add236(&mut c,s|t,if overlap==1{v.twice()}else{v});
            w.peak=w.peak.max(c.len());
            if c.len()>32768{return None;}
        }
    }
    if c.len()>32768usize.saturating_sub(w.entries){return None;}
    w.entries+=c.len();
    Some(c)
}
fn contract236(mut factors:Vec<Message236>,mut alive:u64,selected:u64)->(Option<Ring236>,Work236){
    let mut w=Work236::default();
    let mut scalar=Ring236(1);
    while alive!=0{
        if factors.iter().any(BTreeMap::is_empty){return (Some(Ring236(0)),w);}
        factors.retain(|f|{
            if scope236(f)==0{scalar=scalar.mul(f[&0]);false}else{true}
        });
        if scalar.0==0{return (Some(scalar),w);}
        let mut graph=[0u64;48];
        for f in &factors{
            let s=scope236(f);
            for v in scope_ids(s){graph[v]|=s&!(1u64<<v);}
        }
        let v=choose220(&graph,alive);
        let bit=1u64<<v;alive&=!bit;
        let(mut bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|scope236(f)&bit!=0);
        factors=rest;
        if bucket.is_empty(){
            if selected&bit==0{scalar=scalar.twice();}
            continue;
        }
        w.width=w.width.max(bucket.iter().fold(0,|a,f|a|scope236(f)).count_ones().saturating_sub(1));
        bucket.sort_by_key(BTreeMap::len);
        let mut q=bucket.remove(0);
        for f in bucket{
            let Some(g)=product236(&q,&f,selected,&mut w)else{return (None,w);};
            q=g;
        }
        let mut msg=Message236::new();
        for (s,c) in q{
            add236(&mut msg,s&!bit,if selected&bit==0&&s&bit==0{c.twice()}else{c});
        }
        if msg.len()>32768usize.saturating_sub(w.entries){return (None,w);}
        w.entries+=msg.len();w.peak=w.peak.max(msg.len());
        factors.push(msg);
    }
    for f in factors{
        if f.is_empty(){return (Some(Ring236(0)),w);}
        assert_eq!(scope236(&f),0);
        scalar=scalar.mul(f[&0]);
    }
    (Some(scalar),w)
}
#[test]
fn cipc236_ring_controls(){
    let mut products=0;
    for a in 0..=255u8{
        for b in 0..=255u8{
            assert_eq!(Ring236::lift(a).mul(Ring236::lift(b)).residue(),gf235(a,b));
            products+=1;
        }
    }
    let mut inverses=0;
    for a in 1..=255u8{
        for b in [0,1,85,255]{
            let x=Ring236::lift(a).add(Ring236::lift(b).twice());
            assert_eq!(x.mul(x.inverse()),Ring236(1));inverses+=1;
        }
    }
    let mut checks=0;
    for seed in 0..32usize{
        for n in [16,40,54]{
            let coeff:Vec<_>=(0..n).map(|i|Ring236(((seed*17+i*13+1)%65536) as u16)).collect();
            let values:Vec<_>=(0..n).map(|i|eval236(&coeff,Ring236::lift(i as u8))).collect();
            let mut expected=coeff;
            while expected.len()>1&&expected.last()==Some(&Ring236(0)){expected.pop();}
            assert_eq!(interpolate236(&values),expected);
            checks+=1;
        }
    }
    let f=Message236::from([(0,Ring236(1)),(1,Ring236(3))]);
    let g=Message236::from([(0,Ring236(2)),(1,Ring236(1))]);
    // Product: 2 + 7y + 3y^2. Selected functional maps 1,y to 1
    // and y^2 to 2; ordinary functional maps 1 to 2 and y,y^2 to 1.
    assert_eq!(contract236(vec![f.clone(),g.clone()],1,1).0,Some(Ring236(3)));
    assert_eq!(contract236(vec![f,g],1,0).0,Some(Ring236(2)));
    assert_eq!((products,inverses,checks),(65536,1020,96));
    println!("CIPC236_CONTROL|products={products}|inverses={inverses}|interpolation={checks}|functional=2|status=PASS");
}
#[test]
fn cipc236_source_second_layer(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let alive=(1u64<<48)-1;
    let p=32u32;
    let(mut cases,mut recovered,mut points)=(0,0,0);
    let mut receipts=String::new();
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        let (tables,floor,_)=tables229(&base,&packets,1);
        assert_eq!(floor,358);
        let terms:Vec<_>=tables.iter().map(|f|coefficients233(f,p)).collect();
        let unit=terms.iter().flatten().filter(|&&(_,_,c)|c&1==1).fold(0,|s,&(m,_,_)|s|m);
        let selected=alive&!unit;
        let (offset,minima)=offset233(&terms,selected,p).unwrap();
        assert_eq!(offset,30);
        let bound_terms:Vec<_>=tables.iter().map(|f|terms229(f,p)).collect();
        let (lower,upper,_)=degree229(&bound_terms,selected,p);
        assert_eq!(lower,30);
        let degree=upper.unwrap();
        assert!((0..248).contains(&degree));
        // Use the wider source coefficients before exact local division.
        let weighted:Vec<Vec<(u64,usize,Ring236)>>=tables.iter().zip(minima).map(|(f,m)|{
            coefficients233(f,64).into_iter().filter_map(|(s,d,c)|{
                let exponent=m+(s&selected).count_ones() as i32;
                assert!(exponent<=30);
                let v=scaled234(c,exponent,2) as u16;
                (v!=0).then_some((s,d,Ring236(v)))
            }).collect()
        }).collect();
        let n=degree as usize+1;
        let max_local=weighted.iter().flatten().map(|&(_,d,_)|d).max().unwrap_or(0);
        let mut values=Vec::new();
        let(mut total_pairs,mut max_width,mut max_peak,mut refusal)=(0usize,0u32,0usize,0usize);
        for i in 0..n+8{
            let z=Ring236::lift(i as u8);
            let mut powers=vec![Ring236(1);max_local+1];
            for j in 1..powers.len(){powers[j]=powers[j-1].mul(z);}
            let f:Vec<_>=weighted.iter().map(|t|{
                let mut g=Message236::new();
                for &(s,d,c) in t{add236(&mut g,s,c.mul(powers[d]));}
                g
            }).collect();
            let (v,w)=contract236(f,alive,selected);
            total_pairs+=w.pairs;max_width=max_width.max(w.width);max_peak=max_peak.max(w.peak);
            if let Some(v)=v{values.push(v);points+=1;}else{refusal+=1;break;}
        }
        let(mut actual,mut record,mut digest,mut status)=(-1i32,String::from("NONE"),String::from("NONE"),2);
        if values.len()==n+8{
            let coeff=interpolate236(&values[..n]);
            assert!(coeff.iter().all(|v|v.0<4));
            for (i,&v) in values.iter().enumerate(){assert_eq!(eval236(&coeff,Ring236::lift(i as u8)),v);}
            let restored:Vec<_>=coeff.iter().map(|v|u128::from(v.0)<<30).collect();
            let mut reduced:Vec<_>=restored.iter().map(|&v|v&hermite_mask(31)).collect();
            while reduced.len()>1&&reduced.last()==Some(&0){reduced.pop();}
            assert_eq!(recover233(&tables,alive,31,32768,262144).0,Some(reduced));
            for reference in [recover233(&tables,alive,p,32768,262144).0,
                recover234(&tables,alive,p,32768,262144).0].into_iter().flatten(){assert_eq!(reference,restored);}
            actual=coeff.iter().rposition(|v|v.0!=0).map_or(-1,|i|i as i32);
            let bytes:Vec<_>=coeff.iter().map(|v|v.0 as u8).collect();
            record=bytes.iter().map(|&v|char::from(b'0'+v)).collect();
            digest=hash_bytes(&bytes);recovered+=1;status=if actual<0{0}else{1};
        }
        cases+=1;
        let line=format!("CIPC236_CASE|groups={r}|node=1|precision={p}|floor={floor}|offset={offset}|degree_bound={degree}|degree={actual}|points={}|refusals={refusal}|pairs={total_pairs}|width={max_width}|peak={max_peak}|coefficients_mod4={record}|sha256={digest}|status={status}\n",values.len());
        print!("{line}");receipts.push_str(&line);
    }
    assert_eq!(cases,2);
    println!("CIPC236_CENSUS|cases={cases}|recovered={recovered}|points={points}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}
// CIPC237: factor the first recovered binary layer, classify its roots,
// and prioritize root-conditioned second-layer evaluations.
const FIRST237:u64=0x4787c00000;
fn poly_mul237(mut a:u64,mut b:u64)->u64{
    let mut c=0;
    while b!=0{if b&1!=0{c^=a;}a<<=1;b>>=1;}
    c
}
fn poly_pow237(a:u64,n:usize)->u64{
    (0..n).fold(1,|v,_|poly_mul237(v,a))
}
fn first237()->Vec<u8>{(0..39).map(|i|((FIRST237>>i)&1) as u8).collect()}
#[test]
fn cipc237_first_layer_factorization(){
    let a=poly_mul237(1u64<<22,poly_pow237(3,11));
    let b=poly_mul237(a,poly_mul237(7,11));
    assert_eq!(b,FIRST237);
    let coefficients=first237();
    let bytes:Vec<_>=coefficients.iter().flat_map(|&v|(u128::from(v)<<30).to_le_bytes()).collect();
    assert_eq!(hash_bytes(&bytes),"3b4280b01650ee9872415bf8d41a78c107b2050dd876a90b742bb9e67d4f5635");
    let roots:Vec<_>=(0..=255u8).filter(|&z|eval235(&coefficients,z)==0).collect();
    assert_eq!(roots,[0,1,188,189]);
    let field16:Vec<_>=(0..16).map(|z|{
        let z=JetRing::lift(z);
        let c:Vec<_>=coefficients.iter().map(|&v|JetRing::scalar(u128::from(v))).collect();
        ring_evaluate(&c,z,1)
    }).collect();
    let roots16:Vec<_>=field16.iter().enumerate().filter(|(_,v)|**v==ring_zero()).map(|(i,_)|i).collect();
    assert_eq!(roots16,[0,1,6,7]);
    println!("CIPC237_FACTOR|degree=38|terms=10|roots16=4|nonroots16=12|roots256=4|nonroots256=252|status=PASS");
}
#[test]
fn cipc237_source_root_conditioned(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|
        scope_ids(f.scope).into_iter().map(move |v|(i,v))).collect();
    let rd=vec![2usize;base.len()];
    let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let alive=(1u64<<48)-1;
    let p=32u32;
    let(mut cases,mut completed,mut root_completed,mut higher,mut exact_next)=(0,0,0,0,0);
    let mut receipts=String::new();
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];
        let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let (rl,_)=balanced_labels217(&rd,r,i);
            let (cl,_)=balanced_labels217(&cd,r,i);
            for (v,&g) in rows.iter_mut().zip(&rl){v[i]=g;}
            for (v,&g) in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let (packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        let (tables,floor,_)=tables229(&base,&packets,1);
        assert_eq!(floor,358);
        let (first,_)=recover233(&tables,alive,31,32768,262144);
        let first=first.unwrap();
        let expected:Vec<_>=if r==32{vec![0]}else{first237().iter().map(|&v|u128::from(v)<<30).collect()};
        assert_eq!(first,expected);
        let terms:Vec<_>=tables.iter().map(|f|coefficients233(f,p)).collect();
        let unit=terms.iter().flatten().filter(|&&(_,_,c)|c&1==1).fold(0,|s,&(m,_,_)|s|m);
        let selected=alive&!unit;
        let (offset,minima)=offset233(&terms,selected,p).unwrap();
        assert_eq!(offset,30);
        let weighted:Vec<Vec<(u64,usize,Ring236)>>=tables.iter().zip(minima).map(|(f,m)|{
            coefficients233(f,64).into_iter().filter_map(|(s,d,c)|{
                let exponent=m+(s&selected).count_ones() as i32;
                assert!(exponent<=30);
                let v=scaled234(c,exponent,2) as u16;
                (v!=0).then_some((s,d,Ring236(v)))
            }).collect()
        }).collect();
        let max_local=weighted.iter().flatten().map(|&(_,d,_)|d).max().unwrap_or(0);
        let coeff:Vec<_>=first.iter().map(|&v|(v>>30) as u8).collect();
        for z in [0u8,1,188,189,2,3,4,5]{
            let root=eval235(&coeff,z)==0;
            let x=Ring236::lift(z);
            let mut powers=vec![Ring236(1);max_local+1];
            for j in 1..powers.len(){powers[j]=powers[j-1].mul(x);}
            let f:Vec<_>=weighted.iter().map(|t|{
                let mut g=Message236::new();
                for &(s,d,c) in t{add236(&mut g,s,c.mul(powers[d]));}
                g
            }).collect();
            let (v,w)=contract236(f,alive,selected);
            let mut status=3;
            if let Some(v)=v{
                assert_eq!(v.residue(),eval235(&coeff,z));
                completed+=1;
                if root{
                    root_completed+=1;
                    if v.0==0{higher+=1;status=0;}
                    else{exact_next+=1;status=1;}
                }else{status=2;}
            }
            cases+=1;
            let line=format!("CIPC237_CASE|groups={r}|node=1|precision={p}|point={z}|root={root}|value={:?}|pairs={}|entries={}|width={}|status={status}\n",v.map(|v|v.0),w.pairs,w.entries,w.width);
            print!("{line}");receipts.push_str(&line);
        }
    }
    assert_eq!(cases,16);
    println!("CIPC237_CENSUS|cases={cases}|completed={completed}|root_completed={root_completed}|divisible390={higher}|valuation389={exact_next}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC238 / OG-G5B: exact source boundary matrices over Z/(2^p).
// Elementary unit operations produce L A R = D and A = L^-1 D R^-1.
// Unit pivots give split extraction; nonunit pivots are kept explicitly.
type Mat238<const N:usize>=[[u128;N];N];
fn eye238<const N:usize>()->Mat238<N>{std::array::from_fn(|i|std::array::from_fn(|j|u128::from(i==j)))}
fn mul238<const N:usize>(a:&Mat238<N>,b:&Mat238<N>,mask:u128)->Mat238<N>{
    std::array::from_fn(|i|std::array::from_fn(|j|
        (0..N).fold(0u128,|s,k|s.wrapping_add(a[i][k].wrapping_mul(b[k][j])))&mask))
}
struct Split238<const N:usize>{d:Mat238<N>,l:Mat238<N>,r:Mat238<N>,li:Mat238<N>,ri:Mat238<N>}
impl<const N:usize> Split238<N>{
    fn left(&mut self,e:&Mat238<N>,ei:&Mat238<N>,mask:u128){
        self.d=mul238(e,&self.d,mask);
        self.l=mul238(e,&self.l,mask);
        self.li=mul238(&self.li,ei,mask);
    }
    fn right(&mut self,e:&Mat238<N>,ei:&Mat238<N>,mask:u128){
        self.d=mul238(&self.d,e,mask);
        self.r=mul238(&self.r,e,mask);
        self.ri=mul238(ei,&self.ri,mask);
    }
}
fn split238<const N:usize>(a:Mat238<N>,p:u32)->Split238<N>{
    let mask=hermite_mask(p);
    let mut s=Split238{d:a.map(|row|row.map(|v|v&mask)),l:eye238(),r:eye238(),li:eye238(),ri:eye238()};
    for k in 0..N{
        let mut best=(p,k,k);
        for i in k..N{for j in k..N{
            let v=s.d[i][j].trailing_zeros().min(p);
            if v<best.0{best=(v,i,j);}
        }}
        let (v,i,j)=best;
        if v==p{break;}
        if i!=k{
            let mut e=eye238();e.swap(i,k);s.left(&e,&e,mask);
        }
        if j!=k{
            let mut e=eye238();e.swap(j,k);s.right(&e,&e,mask);
        }
        let odd=s.d[k][k]>>v;
        let mut e=eye238();let mut ei=eye238();
        e[k][k]=hermite_inv(odd,p);ei[k][k]=odd;
        s.left(&e,&ei,mask);
        assert_eq!(s.d[k][k],1u128<<v);
        for i in k+1..N{
            let q=s.d[i][k]>>v;
            assert_eq!(q<<v,s.d[i][k]);
            let mut e=eye238();let mut ei=eye238();
            e[i][k]=0u128.wrapping_sub(q)&mask;ei[i][k]=q;
            s.left(&e,&ei,mask);
        }
        for j in k+1..N{
            let q=s.d[k][j]>>v;
            assert_eq!(q<<v,s.d[k][j]);
            let mut e=eye238();let mut ei=eye238();
            e[k][j]=0u128.wrapping_sub(q)&mask;ei[k][j]=q;
            s.right(&e,&ei,mask);
        }
    }
    s
}
fn verify238<const N:usize>(a:Mat238<N>,s:&Split238<N>,p:u32)->(usize,usize,Vec<u32>){
    let mask=hermite_mask(p);
    let a=a.map(|row|row.map(|v|v&mask));
    let eye=eye238();
    assert_eq!(mul238(&s.l,&s.li,mask),eye);
    assert_eq!(mul238(&s.li,&s.l,mask),eye);
    assert_eq!(mul238(&s.r,&s.ri,mask),eye);
    assert_eq!(mul238(&s.ri,&s.r,mask),eye);
    assert_eq!(mul238(&mul238(&s.l,&a,mask),&s.r,mask),s.d);
    assert_eq!(mul238(&mul238(&s.li,&s.d,mask),&s.ri,mask),a);
    let vals:Vec<_>=(0..N).map(|i|s.d[i][i].trailing_zeros().min(p)).collect();
    assert!(vals.windows(2).all(|v|v[0]<=v[1]));
    for (i,row) in s.d.iter().enumerate(){
        for (j,&x) in row.iter().enumerate(){
            assert_eq!(x,if i==j&&vals[i]<p{1u128<<vals[i]}else{0});
        }
    }
    let units=vals.iter().filter(|&&v|v==0).count();
    let nonzero=vals.iter().filter(|&&v|v<p).count();
    // Independent entrywise expansion of the compact diagonal factorization.
    for (i,row) in a.iter().enumerate(){
        for (j,&x) in row.iter().enumerate(){
            let actual=(0..nonzero).fold(0u128,|v,k|v.wrapping_add(
                s.li[i][k].wrapping_mul(s.d[k][k]).wrapping_mul(s.ri[k][j])))&mask;
            assert_eq!(x,actual);
        }
    }
    // Unit-only split extraction L_unit A R_unit = identity.
    for i in 0..units{for j in 0..units{
        let mut actual=0u128;
        for (u,row) in a.iter().enumerate(){for (v,&x) in row.iter().enumerate(){
            actual=actual.wrapping_add(s.l[i][u].wrapping_mul(x).wrapping_mul(s.r[v][j]));
        }}
        assert_eq!(actual&mask,u128::from(i==j));
    }}
    (units,nonzero,vals)
}
#[test]
fn cipc238_split_controls(){
    let mut cases=0;
    for p in [1,2,4,8]{
        let mask=hermite_mask(p);
        for a in 0..4u128{for b in 0..4u128{for c in 0..4u128{for d in 0..4u128{
            let m=[[a,b],[c,d]];
            let s=split238(m,p);
            let (u,n,v)=verify238(m,&s,p);
            let det=a.wrapping_mul(d).wrapping_sub(b.wrapping_mul(c))&mask;
            assert_eq!(u==2,det&1==1);
            assert_eq!(n==0,m.iter().flatten().all(|x|x&mask==0));
            assert_eq!(det.trailing_zeros().min(p),(v[0]+v[1]).min(p));
            cases+=1;
        }}}}
    }
    let m=[[2,0],[0,0]];
    let s=split238(m,2);
    assert_eq!(verify238(m,&s,2),(0,1,vec![1,2]));
    let mut bad=s.d;bad[0][0]=1;
    assert_ne!(mul238(&mul238(&s.li,&bad,3),&s.ri,3),m);
    assert_eq!(cases,1024);
    println!("CIPC238_CONTROL|matrices={cases}|nonunit=1|mutation=1|status=PASS");
}
fn boundary238(base:&[BoundFactor],scope:u64,p:u32)->[u128;16]{
    let mask=hermite_mask(p);
    let vars=scope_ids(scope);
    assert_eq!(vars.len(),4);
    std::array::from_fn(|a|{
        let assignment=vars.iter().enumerate().fold(0u64,|s,(i,&v)|s|((((a>>i)&1) as u64)<<v));
        base.iter().filter(|f|f.scope&scope==f.scope).fold(1u128,|prod,f|{
            let index=scope_ids(f.scope).iter().enumerate().fold(0,|s,(i,&v)|s|((((assignment>>v)&1) as usize)<<i));
            prod.wrapping_mul(u128::from(f.values[index]))&mask
        })
    })
}
fn record238<const N:usize>(m:Mat238<N>,p:u32)->(usize,usize,String){
    let s=split238(m,p);
    let (units,nonzero,vals)=verify238(m,&s,p);
    (units,nonzero,vals.iter().map(u32::to_string).collect::<Vec<_>>().join(","))
}
#[test]
fn cipc238_source_boundary_split_rank(){
    let Some(base)=crt_source() else{return;};
    assert_eq!(base.len(),572);
    let(mut pairs,mut clusters,mut cells)=(0,0,0);
    let mut pair_hist=[[0usize;3];4];
    let mut cluster_hist=[[0usize;5];4];
    let mut pair_nonzero=[[0usize;3];4];
    let mut cluster_nonzero=[[0usize;5];4];
    let mut receipts=String::new();
    for (pi,p) in [4,8,16,32].into_iter().enumerate(){
        let mask=hermite_mask(p);
        for (i,f) in base.iter().enumerate(){
            assert_eq!(f.scope.count_ones(),2);
            let m=std::array::from_fn::<_,2,_>(|a|std::array::from_fn::<_,2,_>(|b|u128::from(f.values[a|(b<<1)])));
            let (u,n,v)=record238(m,p);
            pair_hist[pi][u]+=1;pair_nonzero[pi][n]+=1;pairs+=1;cells+=4;
            let det=m[0][0].wrapping_mul(m[1][1]).wrapping_sub(m[0][1].wrapping_mul(m[1][0]))&mask;
            assert_eq!(u==2,det&1!=0);
            let line=format!("CIPC238_PAIR|precision={p}|factor={i}|scope={:012x}|units={u}|nonzero={n}|valuations={v}\n",f.scope);
            receipts.push_str(&line);
        }
        for center in 0..48{
            let bit=1u64<<center;
            let neighbors=base.iter().filter(|f|f.scope&bit!=0).fold(0u64,|s,f|s|f.scope)&!bit;
            let scope=scope_ids(neighbors).into_iter().take(3).fold(bit,|s,v|s|(1u64<<v));
            let values=boundary238(&base,scope,p);
            // Check the original truth rows against the earlier CIPC212 projection.
            let factors:Vec<_>=base.iter().filter(|f|f.scope&scope==f.scope).collect();
            for (a,&value) in values.iter().enumerate(){
                let v=factors.iter().fold(1u128,|prod,f|{
                    let index=mod11_projection(scope,f.scope).iter().enumerate().fold(0,|b,(j,&x)|b|(((a>>j)&1)*x));
                    prod.wrapping_mul(u128::from(f.values[index]))&mask
                });
                assert_eq!(value,v);
            }
            for (split,axes) in [[0,1,2,3],[0,2,1,3],[0,3,1,2]].into_iter().enumerate(){
                let m=std::array::from_fn::<_,4,_>(|a|std::array::from_fn::<_,4,_>(|b|{
                    let x=(a&1)<<axes[0]|(a>>1)<<axes[1]|(b&1)<<axes[2]|(b>>1)<<axes[3];
                    values[x]
                }));
                let(u,n,v)=record238(m,p);
                cluster_hist[pi][u]+=1;cluster_nonzero[pi][n]+=1;clusters+=1;cells+=16;
                let line=format!("CIPC238_CLUSTER|precision={p}|center={center}|scope={scope:012x}|split={split}|units={u}|nonzero={n}|valuations={v}\n");
                receipts.push_str(&line);
            }
        }
    }
    assert_eq!((pairs,clusters,cells),(2288,576,18368));
    for i in 0..4{
        assert_eq!(pair_hist[i].iter().sum::<usize>(),572);
        assert_eq!(cluster_hist[i].iter().sum::<usize>(),144);
        assert_eq!(pair_hist[0],pair_hist[i]);
        assert_eq!(cluster_hist[0],cluster_hist[i]);
    }
    println!("CIPC238_CENSUS|pair_matrices={pairs}|cluster_matrices={clusters}|cells={cells}|pair_units={pair_hist:?}|cluster_units={cluster_hist:?}|pair_nonzero={pair_nonzero:?}|cluster_nonzero={cluster_nonzero:?}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
    print!("{receipts}");
}


// CIPC239: generic three- and four-bit dyadic extension arithmetic.
// Eight coefficients, each in a four-bit lane; no floating point.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Ring239<const Q:u32>(u32);
impl<const Q:u32> Ring239<Q>{
    fn mask()->u32{(1u32<<Q)-1}
    fn lift(x:u8)->Self{Self((0..8).fold(0,|a,i|a|(u32::from((x>>i)&1)<<(4*i))))}
    fn residue(self)->u8{(0..8).fold(0,|a,i|a|(((self.0>>(4*i))&1) as u8)<<i)}
    fn add(self,b:Self)->Self{
        Self((0..8).fold(0,|a,i|a|(((self.0>>(4*i)).wrapping_add(b.0>>(4*i))&Self::mask())<<(4*i))))
    }
    fn neg(self)->Self{
        Self((0..8).fold(0,|a,i|a|((0u32.wrapping_sub(self.0>>(4*i))&Self::mask())<<(4*i))))
    }
    fn scale(self,k:u32)->Self{
        Self((0..8).fold(0,|a,i|a|(((self.0>>(4*i)).wrapping_mul(k)&Self::mask())<<(4*i))))
    }
    fn mul(self,b:Self)->Self{
        let mask=Self::mask();
        let mut c=[0u32;15];
        for i in 0..8{
            let a=(self.0>>(4*i))&mask;
            if a==0{continue;}
            for j in 0..8{
                let b=(b.0>>(4*j))&mask;
                c[i+j]=(c[i+j]+a*b)&mask;
            }
        }
        for i in (8..15).rev(){
            let v=c[i];
            for k in [8,7,5,4]{c[i-k]=c[i-k].wrapping_sub(v)&mask;}
        }
        Self(c[..8].iter().enumerate().fold(0,|a,(i,&v)|a|(v<<(4*i))))
    }
    fn inverse(self)->Self{
        assert_ne!(self.residue(),0);
        let mut u=Self::lift(inv235(self.residue()));
        for _ in 0..2{u=u.mul(Self(2).add(self.mul(u).neg()));}
        assert_eq!(self.mul(u),Self(1));u
    }
}
fn eval239<const Q:u32>(coeff:&[Ring239<Q>],z:Ring239<Q>)->Ring239<Q>{
    coeff.iter().rev().fold(Ring239(0),|a,&c|a.mul(z).add(c))
}
fn interpolate239<const Q:u32>(values:&[Ring239<Q>])->Vec<Ring239<Q>>{
    assert!(!values.is_empty()&&values.len()<=256);
    let n=values.len();
    let mut dd=values.to_vec();
    for k in 1..n{
        for i in (k..n).rev(){
            let a=Ring239::lift(i as u8);
            let b=Ring239::lift((i-k) as u8);
            dd[i]=dd[i].add(dd[i-1].neg()).mul(a.add(b.neg()).inverse());
        }
    }
    let mut out=vec![dd[n-1]];
    for k in (0..n-1).rev(){
        let mut next=vec![Ring239(0);out.len()+1];next[0]=dd[k];
        let z=Ring239::lift(k as u8).neg();
        for (j,&c) in out.iter().enumerate(){
            next[j]=next[j].add(c.mul(z));next[j+1]=next[j+1].add(c);
        }
        out=next;
    }
    while out.len()>1&&out.last()==Some(&Ring239(0)){out.pop();}
    out
}
type Message239<const Q:u32>=BTreeMap<u64,Ring239<Q>>;
fn add239<const Q:u32>(f:&mut Message239<Q>,s:u64,c:Ring239<Q>){
    let v=f.get(&s).copied().unwrap_or(Ring239(0)).add(c);
    if v.0==0{f.remove(&s);}else{f.insert(s,v);}
}
fn scope239<const Q:u32>(f:&Message239<Q>)->u64{f.keys().fold(0,|a,&b|a|b)}
fn product239<const Q:u32>(a:&Message239<Q>,b:&Message239<Q>,selected:u64,w:&mut Work236)->Option<Message239<Q>>{
    let work=a.len().checked_mul(b.len())?;
    if work>262144usize.saturating_sub(w.pairs){return None;}
    w.pairs+=work;
    let mut c=Message239::new();
    for (&s,&x) in a{
        for (&t,&y) in b{
            let overlap=(s&t&selected).count_ones();
            if overlap>=Q{continue;}
            add239(&mut c,s|t,x.mul(y).scale(1<<overlap));
            w.peak=w.peak.max(c.len());
            if c.len()>32768{return None;}
        }
    }
    if c.len()>32768usize.saturating_sub(w.entries){return None;}
    w.entries+=c.len();Some(c)
}
fn contract239<const Q:u32>(mut factors:Vec<Message239<Q>>,mut alive:u64,selected:u64)->(Option<Ring239<Q>>,Work236){
    let mut w=Work236::default();
    let mut scalar=Ring239(1);
    while alive!=0{
        if factors.iter().any(BTreeMap::is_empty){return (Some(Ring239(0)),w);}
        factors.retain(|f|{
            if scope239(f)==0{scalar=scalar.mul(f[&0]);false}else{true}
        });
        if scalar.0==0{return (Some(scalar),w);}
        let mut graph=[0u64;48];
        for f in &factors{
            let s=scope239(f);
            for v in scope_ids(s){graph[v]|=s&!(1u64<<v);}
        }
        let v=choose220(&graph,alive);
        let bit=1u64<<v;alive&=!bit;
        let(mut bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|scope239(f)&bit!=0);
        factors=rest;
        if bucket.is_empty(){
            if selected&bit==0{scalar=scalar.scale(2);}
            continue;
        }
        w.width=w.width.max(bucket.iter().fold(0,|a,f|a|scope239(f)).count_ones().saturating_sub(1));
        bucket.sort_by_key(BTreeMap::len);
        let mut q=bucket.remove(0);
        for f in bucket{
            let Some(g)=product239(&q,&f,selected,&mut w)else{return (None,w);};q=g;
        }
        let mut msg=Message239::new();
        for (s,c) in q{
            add239(&mut msg,s&!bit,if selected&bit==0&&s&bit==0{c.scale(2)}else{c});
        }
        if msg.len()>32768usize.saturating_sub(w.entries){return (None,w);}
        w.entries+=msg.len();w.peak=w.peak.max(msg.len());factors.push(msg);
    }
    for f in factors{
        if f.is_empty(){return (Some(Ring239(0)),w);}
        assert_eq!(scope239(&f),0);scalar=scalar.mul(f[&0]);
    }
    (Some(scalar),w)
}
fn controls239<const Q:u32>()->(usize,usize,usize){
    let(mut products,mut inverses,mut checks)=(0,0,0);
    for a in 0..=255u8{
        for b in 0..=255u8{
            let x=Ring239::<Q>::lift(a).add(Ring239::lift(b).scale(2));
            let y=Ring239::<Q>::lift(b).add(Ring239::lift(a).scale(4));
            let r=x.mul(y);
            assert_eq!(r.residue(),gf235(a,b));
            let reduce=|v:Ring239<Q>|Ring236((0..8).fold(0,|s,i|s|((((v.0>>(4*i))&3) as u16)<<(2*i))));
            assert_eq!(reduce(r),reduce(x).mul(reduce(y)));
            products+=1;
        }
    }
    for a in 1..=255u8{
        for b in [0,1,85,255]{
            let x=Ring239::<Q>::lift(a).add(Ring239::lift(b).scale(2));
            assert_eq!(x.mul(x.inverse()),Ring239(1));inverses+=1;
        }
    }
    for seed in 0..16u32{
        for n in [16,40,54]{
            let coeff:Vec<_>=(0..n).map(|i|Ring239::<Q>::lift((seed*17+i*13+1) as u8).add(Ring239::lift((i*7) as u8).scale(2)).add(Ring239::lift(seed as u8).scale(4))).collect();
            let values:Vec<_>=(0..n).map(|i|eval239(&coeff,Ring239::lift(i as u8))).collect();
            let mut expected=coeff;
            while expected.len()>1&&expected.last()==Some(&Ring239(0)){expected.pop();}
            assert_eq!(interpolate239(&values),expected);checks+=1;
        }
    }
    (products,inverses,checks)
}
#[test]
fn cipc239_lift_controls(){
    assert_eq!(controls239::<3>(),(65536,1020,48));
    assert_eq!(controls239::<4>(),(65536,1020,48));
    println!("CIPC239_CONTROL|products=131072|inverses=2040|interpolation=96|status=PASS");
}
const ACCEPTED239:[&str;2]=["000000000000000000000020000222220202220202","000000000000000000002031133222011330003000002"];
fn lift_source239<const Q:u32>(tables:&[JetTable229],r:usize,alive:u64)->(String,usize,usize){
    let p=30+Q;
    let terms:Vec<_>=tables.iter().map(|f|coefficients233(f,p)).collect();
    let unit=terms.iter().flatten().filter(|&&(_,_,c)|c&1==1).fold(0,|s,&(m,_,_)|s|m);
    let selected=alive&!unit;
    let(offset,minima)=offset233(&terms,selected,p).unwrap();
    assert_eq!(offset,30);
    let bound_terms:Vec<_>=tables.iter().map(|f|terms229(f,p)).collect();
    let(lower,upper,_)=degree229(&bound_terms,selected,p);
    assert_eq!(lower,30);
    let degree=upper.unwrap();assert!((0..248).contains(&degree));
    let weighted:Vec<Vec<(u64,usize,Ring239<Q>)>>=tables.iter().zip(minima).map(|(f,m)|{
        coefficients233(f,64).into_iter().filter_map(|(s,d,c)|{
            let exponent=m+(s&selected).count_ones() as i32;
            assert!(exponent<=30);
            let v=scaled234(c,exponent,Q) as u32;
            (v!=0).then_some((s,d,Ring239(v)))
        }).collect()
    }).collect();
    let n=degree as usize+1;
    let max_local=weighted.iter().flatten().map(|&(_,d,_)|d).max().unwrap_or(0);
    let mut values=vec![None;n+8];
    let(mut pairs,mut width,mut peak,mut completed)=(0usize,0u32,0usize,0usize);
    let known:Vec<_>=ACCEPTED239[usize::from(r==64)].bytes().map(|v|Ring239::<Q>(u32::from(v-b'0'))).collect();
    let mut root_values=Vec::new();
    // Attempt all required points independently; refusal at one point does not
    // suppress the other source checks. Recover only with every required point.
    for (i,slot) in values.iter_mut().enumerate(){
        let z=Ring239::lift(i as u8);
        let mut powers=vec![Ring239(1);max_local+1];
        for j in 1..powers.len(){powers[j]=powers[j-1].mul(z);}
        let f:Vec<_>=weighted.iter().map(|t|{
            let mut g=Message239::new();
            for &(s,d,c) in t{add239(&mut g,s,c.mul(powers[d]));}g
        }).collect();
        let(v,w)=contract239(f,alive,selected);
        pairs+=w.pairs;width=width.max(w.width);peak=peak.max(w.peak);
        if let Some(v)=v{
            assert_eq!(v.0&0x33333333,eval239(&known,z).0&0x33333333);
            *slot=Some(v);completed+=1;
        }
        if i<=1{root_values.push(v.map(|v|v.0));}
    }
    let(mut actual,mut record,mut digest,mut status)=(-1i32,String::from("NONE"),String::from("NONE"),2);
    if completed==n+8{
        let values:Vec<_>=values.into_iter().map(Option::unwrap).collect();
        let coeff=interpolate239(&values[..n]);
        assert!(coeff.iter().all(|v|v.0<(1<<Q)));
        for(i,&v)in values.iter().enumerate(){assert_eq!(eval239(&coeff,Ring239::lift(i as u8)),v);}
        let mut low:Vec<_>=coeff.iter().map(|v|(v.0&3) as u8).collect();
        while low.len()>1&&low.last()==Some(&0){low.pop();}
        assert_eq!(low,known.iter().map(|v|v.0 as u8).collect::<Vec<_>>());
        actual=coeff.iter().rposition(|v|v.0!=0).map_or(-1,|i|i as i32);
        let bytes:Vec<_>=coeff.iter().map(|v|v.0 as u8).collect();
        record=bytes.iter().map(|&v|format!("{v:x}")).collect::<Vec<_>>().join("");
        digest=hash_bytes(&bytes);status=if actual<0{0}else{1};
    }
    let line=format!("CIPC239_CASE|groups={r}|precision={p}|degree_bound={degree}|degree={actual}|points={completed}|required={}|pairs={pairs}|width={width}|peak={peak}|root_values={root_values:?}|coefficients={record}|sha256={digest}|status={status}\n",n+8);
    (line,completed,usize::from(status!=2))
}
#[test]
fn cipc239_source_higher_layers(){
    let Some(base)=crt_source() else{return;};
    let edges:Vec<_>=base.iter().enumerate().flat_map(|(i,f)|scope_ids(f.scope).into_iter().map(move|v|(i,v))).collect();
    let rd=vec![2usize;base.len()];let mut cd=vec![0usize;48];
    for &(_,v) in &edges{cd[v]+=1;}
    let alive=(1u64<<48)-1;
    let(mut points,mut recovered)=(0,0);let mut receipts=String::new();
    for r in [32,64]{
        let mut rows=vec![[0usize;2];rd.len()];let mut cols=vec![[0usize;2];cd.len()];
        for i in 0..2{
            let(rl,_)=balanced_labels217(&rd,r,i);let(cl,_)=balanced_labels217(&cd,r,i);
            for(v,&g)in rows.iter_mut().zip(&rl){v[i]=g;}
            for(v,&g)in cols.iter_mut().zip(&cl){v[i]=g;}
        }
        let(packets,_)=register_packets217(&edges,&rows,&cols,2);
        assert!(verify_packets217(&edges,&rows,&cols,2,&packets));
        let(tables,floor,_)=tables229(&base,&packets,1);assert_eq!(floor,358);
        for(line,n,k)in [lift_source239::<3>(&tables,r,alive),lift_source239::<4>(&tables,r,alive)]{
            print!("{line}");receipts.push_str(&line);points+=n;recovered+=k;
        }
    }
    println!("CIPC239_CENSUS|cases=4|recovered={recovered}|points={points}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC240/241: lossless valuation-graded lane records and indexed
// dictionaries. CIPC242/243: exact bilinear contraction and matched counts.
#[derive(Clone,Debug,PartialEq,Eq)]
struct Lane240<const N:usize>{v:u32,left:[u128;N],right:[u128;N]}
fn lanes240<const N:usize>(m:Mat238<N>)->Vec<Lane240<N>>{
    let s=split238(m,32);
    let(_,n,vals)=verify238(m,&s,32);
    vals.into_iter().take(n).enumerate().map(|(i,v)|{
        let mask=hermite_mask(32-v);
        Lane240{v,left:std::array::from_fn(|j|s.li[j][i]&mask),right:s.ri[i].map(|a|a&mask)}
    }).collect()
}
fn encode240<const N:usize>(lanes:&[Lane240<N>])->Vec<u8>{
    assert!(N<=8&&lanes.len()<=N);
    let mut out=vec![lanes.len() as u8];
    for l in lanes{
        assert!(l.v<32);
        let q=32-l.v;let bytes=q.div_ceil(8) as usize;
        out.push(l.v as u8);
        for a in [&l.left,&l.right]{
            let bitmap=a.iter().enumerate().fold(0u8,|s,(i,&v)|s|if v!=0{1<<i}else{0});
            out.push(bitmap);
            for &v in a{
                assert!(v<=hermite_mask(q));
                if v!=0{out.extend_from_slice(&v.to_le_bytes()[..bytes]);}
            }
        }
    }
    out
}
fn take240<'a>(bytes:&'a[u8],cursor:&mut usize,n:usize)->Option<&'a[u8]>{
    let end=cursor.checked_add(n)?;
    let slice=bytes.get(*cursor..end)?;*cursor=end;Some(slice)
}
fn decode240<const N:usize>(bytes:&[u8])->Option<Vec<Lane240<N>>>{
    if N>8{return None;}
    let mut cursor=0;
    let n=usize::from(take240(bytes,&mut cursor,1)?[0]);
    if n>N{return None;}
    let mut lanes=Vec::new();let mut prev=0;
    for _ in 0..n{
        let v=u32::from(take240(bytes,&mut cursor,1)?[0]);
        if v>=32||v<prev{return None;}prev=v;
        let q=32-v;let size=q.div_ceil(8) as usize;
        let mut left=[0;N];let mut right=[0;N];
        for a in [&mut left,&mut right]{
            let bitmap=take240(bytes,&mut cursor,1)?[0];
            if bitmap==0||u16::from(bitmap)>=(1u16<<N){return None;}
            for (i,x) in a.iter_mut().enumerate(){
                if bitmap&(1<<i)!=0{
                    let mut raw=[0u8;16];raw[..size].copy_from_slice(take240(bytes,&mut cursor,size)?);
                    *x=u128::from_le_bytes(raw);
                    if *x==0||*x>hermite_mask(q){return None;}
                }
            }
        }
        lanes.push(Lane240{v,left,right});
    }
    if cursor!=bytes.len(){return None;}
    Some(lanes)
}
fn restore240<const N:usize>(lanes:&[Lane240<N>],p:u32)->Mat238<N>{
    let mask=hermite_mask(p);
    std::array::from_fn(|i|std::array::from_fn(|j|lanes.iter().filter(|l|l.v<p).fold(0u128,|s,l|
        s.wrapping_add(l.left[i].wrapping_mul(l.right[j])<<l.v))&mask))
}
#[derive(Default)]
struct Book241{
    lookup:BTreeMap<Vec<u8>,u16>,records:Vec<Vec<u8>>,indices:Vec<u16>,
}
impl Book241{
    fn register(&mut self,record:Vec<u8>)->u16{
        let id=if let Some(&id)=self.lookup.get(&record){id}else{
            let id=u16::try_from(self.records.len()).unwrap();
            self.records.push(record.clone());self.lookup.insert(record,id);id
        };
        self.indices.push(id);id
    }
    fn archive(&self)->Vec<u8>{
        let mut out=Vec::new();out.extend_from_slice(&u16::try_from(self.records.len()).unwrap().to_le_bytes());
        for r in &self.records{
            out.extend_from_slice(&u16::try_from(r.len()).unwrap().to_le_bytes());out.extend_from_slice(r);
        }
        out.extend_from_slice(&u16::try_from(self.indices.len()).unwrap().to_le_bytes());
        for &i in &self.indices{out.extend_from_slice(&i.to_le_bytes());}
        out
    }
}
fn read241(bytes:&[u8])->Option<(Vec<Vec<u8>>,Vec<u16>)>{
    let mut cursor=0;
    let n=u16::from_le_bytes(take240(bytes,&mut cursor,2)?.try_into().ok()?);
    let mut records=Vec::new();let mut seen=BTreeSet::new();
    for _ in 0..n{
        let size=usize::from(u16::from_le_bytes(take240(bytes,&mut cursor,2)?.try_into().ok()?));
        let r=take240(bytes,&mut cursor,size)?.to_vec();
        if !seen.insert(r.clone()){return None;}records.push(r);
    }
    let k=u16::from_le_bytes(take240(bytes,&mut cursor,2)?.try_into().ok()?);
    let mut indices=Vec::new();let mut used=BTreeSet::new();
    for _ in 0..k{
        let i=u16::from_le_bytes(take240(bytes,&mut cursor,2)?.try_into().ok()?);
        if i>=n{return None;}indices.push(i);used.insert(i);
    }
    if cursor!=bytes.len()||used.len()!=usize::from(n){return None;}
    Some((records,indices))
}
fn raw241<const N:usize>(m:&Mat238<N>)->Vec<u8>{
    m.iter().flatten().flat_map(|&v|(v as u32).to_le_bytes()).collect()
}
#[derive(Default,Debug)]
struct Work242{dense:usize,graded:usize,shifts:usize,active:usize}
fn dot242<const N:usize>(a:&[u128;N],b:&[u128;N],mask:u128,work:&mut usize)->u128{
    a.iter().zip(b).fold(0u128,|s,(&x,&y)|{
        let x=x&mask;
        if x==0{s}else{*work+=1;s.wrapping_add(x.wrapping_mul(y))&mask}
    })
}
fn contract242<const N:usize>(m:&Mat238<N>,lanes:&[Lane240<N>],a:&[u128;N],b:&[u128;N],p:u32,w:&mut Work242){
    let mask=hermite_mask(p);
    let mut direct=0u128;
    for (i,row) in m.iter().enumerate(){
        let d=dot242(row,b,mask,&mut w.dense);
        if d!=0{w.dense+=1;direct=direct.wrapping_add(a[i].wrapping_mul(d))&mask;}
    }
    let mut graded=0u128;
    for l in lanes.iter().filter(|l|l.v<p){
        w.active+=1;
        let qmask=hermite_mask(p-l.v);
        let u=dot242(&l.left,a,qmask,&mut w.graded);
        let v=dot242(&l.right,b,qmask,&mut w.graded);
        if u!=0&&v!=0{
            w.graded+=1;w.shifts+=usize::from(l.v!=0);
            graded=graded.wrapping_add((u.wrapping_mul(v)&qmask)<<l.v)&mask;
        }
    }
    assert_eq!(graded,direct);
    let mut oracle=0u128;
    for (i,row) in m.iter().enumerate(){
        for (j,&v) in row.iter().enumerate(){
            oracle=oracle.wrapping_add(a[i].wrapping_mul(v).wrapping_mul(b[j]))&mask;
        }
    }
    assert_eq!(graded,oracle);
}
#[test]
fn cipc240_243_codebook_controls(){
    let mut count=0;
    let mut book=Book241::default();
    for a in 0..4u128{for b in 0..4u128{for c in 0..4u128{for d in 0..4u128{
        let m=[[a,b],[c,d]];
        let lanes=lanes240(m);let bytes=encode240(&lanes);
        assert_eq!(decode240::<2>(&bytes),Some(lanes.clone()));
        assert_eq!(restore240(&lanes,32),m);
        assert!(decode240::<2>(&bytes[..bytes.len()-1]).is_none());
        book.register(bytes);
        let mut work=Work242::default();
        for p in [1,2,4,8,16,32]{contract242(&m,&lanes,&[1,3],&[5,7],p,&mut work);}
        count+=1;
    }}}}
    let archive=book.archive();
    assert_eq!(read241(&archive),Some((book.records,book.indices)));
    assert!(read241(&archive[..archive.len()-1]).is_none());
    let mut bad=archive.clone();let n=bad.len();bad[n-2]=255;bad[n-1]=255;
    assert!(read241(&bad).is_none());
    assert_eq!(count,256);
    println!("CIPC240_243_CONTROL|matrices={count}|bilinear=1536|truncations=257|bad_index=1|status=PASS");
}
fn run_family243<const N:usize>(name:&str,matrices:&[(String,Mat238<N>)])->String{
    let mut graded=Book241::default();let mut raw=Book241::default();
    let mut receipts=String::new();
    let mut operations:Vec<Work242>=(0..6).map(|_|Work242::default()).collect();
    let(mut checks,mut entries,mut saved,mut tied,mut worse)=(0usize,0usize,0usize,0usize,0usize);
    for (id,m) in matrices{
        let lanes=lanes240(*m);let bytes=encode240(&lanes);
        let length=bytes.len();let rbytes=raw241(m);
        let packed=graded.register(bytes);let original=raw.register(rbytes);
        let decoded=decode240::<N>(&graded.records[usize::from(packed)]).unwrap();
        assert_eq!(decoded,lanes);
        for (pi,p) in [1,2,4,8,16,32].into_iter().enumerate(){
            assert_eq!(restore240(&decoded,p),m.map(|row|row.map(|v|v&hermite_mask(p))));
            entries+=N*N;
            for seed in 0..8u128{
                let a=std::array::from_fn(|i|seed.wrapping_mul(17).wrapping_add((3*i+1) as u128));
                let b=std::array::from_fn(|i|seed.wrapping_mul(13).wrapping_add((5*i+3) as u128));
                let mut w=Work242::default();
                contract242(m,&decoded,&a,&b,p,&mut w);
                match w.graded.cmp(&w.dense){std::cmp::Ordering::Less=>saved+=1,std::cmp::Ordering::Equal=>tied+=1,std::cmp::Ordering::Greater=>worse+=1,}
                operations[pi].dense+=w.dense;operations[pi].graded+=w.graded;
                operations[pi].shifts+=w.shifts;operations[pi].active+=w.active;
                checks+=1;
            }
        }
        let line=format!("CIPC240_CASE|family={name}|id={id}|raw_id={original}|graded_id={packed}|lanes={}|graded_bytes={length}|raw_sha256={}\n",lanes.len(),hash_bytes(&raw.records[usize::from(original)]));
        receipts.push_str(&line);
    }
    let g=graded.archive();let r=raw.archive();
    let(gr,gi)=read241(&g).unwrap();let(rr,ri)=read241(&r).unwrap();
    assert_eq!((&gr,&gi),(&graded.records,&graded.indices));
    assert_eq!((&rr,&ri),(&raw.records,&raw.indices));
    for ((_,m),(&g,&r)) in matrices.iter().zip(gi.iter().zip(&ri)){
        assert_eq!(restore240(&decode240::<N>(&gr[usize::from(g)]).unwrap(),32),*m);
        assert_eq!(rr[usize::from(r)],raw241(m));
    }
    assert_eq!(checks,matrices.len()*48);
    assert_eq!(saved+tied+worse,checks);
    let digest=hash_bytes(receipts.as_bytes());print!("{receipts}");
    // Publish the actual reusable archive, not only its hash.
    let hex=|bytes:&[u8]|bytes.iter().map(|v|format!("{v:02x}")).collect::<Vec<_>>().join("");
    println!("CIPC241_ARCHIVE|family={name}|graded_hex={}|graded_sha256={}|raw_sha256={}",hex(&g),hash_bytes(&g),hash_bytes(&r));
    for (p,w) in [1,2,4,8,16,32].into_iter().zip(operations){
        println!("CIPC242_WORK|family={name}|precision={p}|direct_products={}|graded_products={}|shifts={}|active_lanes={}",w.dense,w.graded,w.shifts,w.active);
    }
    format!("CIPC243_FAMILY|family={name}|matrices={}|entries={entries}|bilinear={checks}|graded_unique={}|raw_unique={}|graded_bytes={}|raw_indexed_bytes={}|raw_unindexed_bytes={}|fewer_products={saved}|equal_products={tied}|more_products={worse}|sha256={digest}|status=PASS\n",matrices.len(),gr.len(),rr.len(),g.len(),r.len(),matrices.len()*N*N*4)
}
#[test]
fn cipc240_243_source_codebook(){
    let Some(base)=crt_source() else{return;};
    let pairs:Vec<_>=base.iter().enumerate().map(|(i,f)|{
        let m=std::array::from_fn::<_,2,_>(|a|std::array::from_fn::<_,2,_>(|b|u128::from(f.values[a|(b<<1)])));
        (format!("{i}:{:012x}",f.scope),m)
    }).collect();
    let mut clusters=Vec::new();
    for center in 0..48{
        let bit=1u64<<center;
        let neighbors=base.iter().filter(|f|f.scope&bit!=0).fold(0u64,|s,f|s|f.scope)&!bit;
        let scope=scope_ids(neighbors).into_iter().take(3).fold(bit,|s,v|s|(1u64<<v));
        let values=boundary238(&base,scope,32);
        for (split,axes) in [[0,1,2,3],[0,2,1,3],[0,3,1,2]].into_iter().enumerate(){
            let m=std::array::from_fn::<_,4,_>(|a|std::array::from_fn::<_,4,_>(|b|{
                let x=(a&1)<<axes[0]|(a>>1)<<axes[1]|(b&1)<<axes[2]|(b>>1)<<axes[3];values[x]
            }));
            clusters.push((format!("{center}:{scope:012x}:{split}"),m));
        }
    }
    assert_eq!((pairs.len(),clusters.len()),(572,144));
    let a=run_family243("pair",&pairs);let b=run_family243("cluster",&clusters);
    print!("{a}{b}");
    println!("CIPC243_CENSUS|matrices=716|entries=27552|bilinear=34368|sha256={}|status=PASS",hash_bytes(format!("{a}{b}").as_bytes()));
}


// CIPC244: return to the complete global weighted CIPC203 network.
// Use precisely the six-private-slot weights of the accepted CIPC203 replay,
// not the already completed unit-weight ordinary count.
fn gcd244(mut a:u32,mut b:u32)->u32{
    while b!=0{let r=a%b;a=b;b=r;}a
}
fn source244()->Option<(Vec<BoundFactor>,Vec<u32>,usize,String)>{
    let ap=std::env::var("CIPC203_ARCHIVE_PATH");
    let sp=std::env::var("CIPC203_SOURCE_DIR");
    if ap.is_err()||sp.is_err(){
        assert_ne!(std::env::var("CIPC203_REQUIRED").as_deref(),Ok("1"),"source required");return None;
    }
    assert_eq!(hash_bytes(&std::fs::read(ap.unwrap()).unwrap()),ARCHIVE_SHA);
    let bytes=std::fs::read(Path::new(&sp.unwrap()).join("net_dense_w48_unseen_r2.cnf")).unwrap();
    assert_eq!(hash_bytes(&bytes),SOURCES[3].4);
    let cnf=Cnf::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
    assert_eq!((cnf.variables,cnf.clauses.len()),(3480,13543));
    let blocks=split(&cnf);assert_eq!(blocks.len(),572);
    let core:Vec<_>=blocks.iter().flat_map(|b|b.registration[..2].iter().copied()).collect::<BTreeSet<_>>().into_iter().collect();
    assert_eq!(core.len(),48);
    let weights:[[u128;2];6]=std::array::from_fn(|i|[1+(i%3) as u128,2+((i+1)%4) as u128]);
    let mut registered=FunctionBank::default();
    let mut base=Vec::new();let mut divisor=vec![1u32];let mut stream=Vec::new();
    let mut bound=48usize;
    let mut book=BTreeMap::<[u32;4],usize>::new();
    let mut index=Vec::new();
    for b in blocks{
        let r=registered.compile_registered(&b.clauses,b.registration).unwrap();
        let row=table(&b.local,&weights);
        assert_eq!(registered.play_registered(r,&weights),Some(row));
        let [a,c,e,d]=row.map(|x|u32::try_from(x).unwrap());
        let vals=[a,e,c,d];assert!(vals.iter().all(|&v|v>0));
        let g=vals.iter().copied().fold(0,gcd244);assert!(g>0);
        multiply_small(&mut divisor,g);
        let norm=vals.map(|x|x/g);
        assert_eq!(norm.map(|x|x*g),vals);
        let max=*norm.iter().max().unwrap();
        bound+=(32-(max-1).leading_zeros()) as usize;
        let next=book.len();let id=*book.entry(norm).or_insert(next);
        index.push((id,g,vals));
        let u=core.binary_search(&b.registration[0]).unwrap();
        let v=core.binary_search(&b.registration[1]).unwrap();
        let scope=(1u64<<u)|(1u64<<v);
        stream.extend_from_slice(&scope.to_le_bytes());
        for x in vals{stream.extend_from_slice(&x.to_le_bytes());}
        base.push(BoundFactor{scope,values:norm.to_vec()});
    }
    let mut records=vec![[0u32;4];book.len()];
    for (row,id) in book{records[id]=row;}
    for (f,(id,g,original)) in base.iter().zip(&index){
        assert_eq!(f.values,records[*id]);assert_eq!(records[*id].map(|x|x*g),*original);
    }
    let digest=hash_bytes(&stream);
    println!("CIPC244_SOURCE|factors=572|weighted_cells=2288|unique_primitive_tables={}|divisor_bits={}|quotient_bound_exp={bound}|sha256={digest}|status=PASS",records.len(),word_bits(&divisor));
    Some((base,divisor,bound,digest))
}
fn cut_assignment244(cut:&[usize],branch:usize)->u64{
    cut.iter().enumerate().fold(0u64,|a,(i,&v)|a|((((branch>>i)&1) as u64)<<v))
}
// If a local factor is identically zero on all remaining assignments,
// every product contributing to the conditional sum is zero modulo p.
fn zero244(base:&[BoundFactor],fixed:u64,assignment:u64,p:u32)->Option<usize>{
    base.iter().position(|f|{
        let vars=scope_ids(f.scope);
        f.values.iter().enumerate().all(|(j,&v)|{
            v%p==0||vars.iter().enumerate().any(|(i,&b)|
                fixed&(1u64<<b)!=0&&((assignment>>b)&1)!=((j>>i)&1) as u64)
        })
    })
}
#[test]
fn cipc244_weighted_global_pilot(){
    let Some((base,divisor,bound,source))=source244() else{return;};
    let fixed=CRT_CUT.iter().fold(0u64,|s,&v|s|(1u64<<v));
    let plan=PrimePlan::compile(base.clone(),&CRT_CUT,&CRT_ORDER);
    let mut reverse=CRT_CUT;reverse.reverse();
    let verify=PrimePlan::compile(base.clone(),&reverse,&CRT_ORDER);
    assert_eq!((plan.width,plan.work),(20,4389919));
    let mut modulus=vec![1u32];let mut p=2_147_483_647u32;let mut lanes=0usize;
    // Q <= 2^bound; modulus bit length >= bound+2 implies modulus > Q.
    while word_bits(&modulus)<=bound+1{
        if bound_prime(p){multiply_small(&mut modulus,p);lanes+=1;}p-=2;
    }
    println!("CIPC244_PLAN|branches=32768|width={}|work_per_branch={}|crt_primes={lanes}|modulus_bits={}|quotient_bound_exp={bound}|source_sha256={source}|status=PASS",plan.width,plan.work,word_bits(&modulus));
    let mut receipts=String::new();
    for p in [3u32,5,7,11,2147483647,2147483629]{
        let field=PrimeField::new(p);
        let(mut zero,mut computed,mut pending,mut total)=(0usize,0usize,0usize,0u32);
        let mut state=Vec::new();let mut exact_ids=Vec::new();
        for branch in 0usize..32768{
            let assignment=cut_assignment244(&CRT_CUT,branch);
            if let Some(i)=zero244(&base,fixed,assignment,p){
                let f=&base[i];
                // Independent explicit enumeration of compatible local rows.
                let free=f.scope&!fixed;
                for offset in mod11_indices(&mod11_projection(free,f.scope)){
                    let idx=scope_ids(f.scope).iter().enumerate().fold(0usize,|a,(k,&v)|a|if fixed&assignment&(1u64<<v)!=0{1<<k}else{0});
                    assert_eq!(f.values[idx|offset]%p,0);
                }
                zero+=1;state.extend_from_slice(&[0,0,0,0,0]);
            }else if computed<4{
                let value=plan.play(field,branch);
                let other=branch.reverse_bits()>>(usize::BITS-15);
                assert_eq!(assignment,cut_assignment244(&reverse,other));
                assert_eq!(value,verify.play(field,other));
                computed+=1;total=field.add(total,value);
                exact_ids.push(format!("{branch}:{value}"));
                state.push(1);state.extend_from_slice(&value.to_le_bytes());
            }else{
                pending+=1;state.extend_from_slice(&[2,0,0,0,0]);
            }
        }
        assert_eq!(zero+computed+pending,32768);
        let status=if pending==0{"COMPLETE_RESIDUE"}else{"HOLD"};
        let restored=if pending==0{field.mul(total,crt_limb_mod(&divisor,p)).to_string()}else{String::from("NONE")};
        let line=format!("CIPC244_PRIME|prime={p}|zero_branches={zero}|computed_branches={computed}|pending={pending}|normalized_sum={total}|restored_residue={restored}|computed_ids={}|ledger_sha256={}|status={status}\n",exact_ids.join(","),hash_bytes(&state));
        print!("{line}");receipts.push_str(&line);
    }
    println!("CIPC244_CENSUS|primes=6|branch_states=196608|sha256={}|global_weighted=HOLD|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC245: exact field factor simplification and global zero-support checks.
// The independent support test proves zero only on a contradictory implication
// closure. Satisfiable support alone does not determine a modular sum.
fn support245(base:&[BoundFactor],p:u32,alive:u64)->(bool,usize){
    let mut reach=[0u128;96];
    for (i,r) in reach.iter_mut().enumerate(){*r=1u128<<i;}
    let mut forbidden=0;
    for f in base{
        assert_eq!(f.scope&!alive,0);
        let vars=scope_ids(f.scope);
        assert!(vars.len()<=2);
        for (a,&v) in f.values.iter().enumerate(){
            if v%p!=0{continue;}
            forbidden+=1;
            match vars.as_slice(){
                []=>return (false,forbidden),
                &[x]=>{let l=2*x+(a&1);reach[l]|=1u128<<(l^1);}
                &[x,y]=>{
                    let l=2*x+(a&1);let r=2*y+(a>>1);
                    reach[l]|=1u128<<(r^1);reach[r]|=1u128<<(l^1);
                }
                _=>unreachable!(),
            }
        }
    }
    for k in 0..96{
        let row=reach[k];
        for r in &mut reach{if *r&(1u128<<k)!=0{*r|=row;}}
    }
    let sat=scope_ids(alive).into_iter().all(|v|
        reach[2*v]&(1u128<<(2*v+1))==0||reach[2*v+1]&(1u128<<(2*v))==0);
    (sat,forbidden)
}
fn compress245(mut f:BoundFactor,field:PrimeField)->BoundFactor{
    for x in &mut f.values{*x%=field.p;}
    for (i,&v) in scope_ids(f.scope).iter().enumerate().rev(){
        let bit=1usize<<i;
        if f.values.iter().enumerate().all(|(j,&x)|j&bit!=0||x==f.values[j|bit]){
            f.values=f.values.into_iter().enumerate().filter_map(|(j,x)|(j&bit==0).then_some(x)).collect();
            f.scope&=!(1u64<<v);
        }
    }
    f
}
fn prepare245(base:&[BoundFactor],field:PrimeField)->(Vec<BoundFactor>,usize){
    let mut out=Vec::new();let mut separated=0;
    for f in base{
        let f=compress245(f.clone(),field);
        if f.scope.count_ones()==2&&field.mul(f.values[0],f.values[3])==field.mul(f.values[1],f.values[2]){
            if let Some(j)=f.values.iter().position(|&v|v!=0){
                let x=j&1;let y=j&2;
                let inv=field.pow(f.values[j],field.p-2);
                let a=[f.values[y],f.values[y|1]];
                let b=[field.mul(f.values[x],inv),field.mul(f.values[x|2],inv)];
                for (k,&z) in f.values.iter().enumerate(){assert_eq!(field.mul(a[k&1],b[k>>1]),z);}
                let low=f.scope&f.scope.wrapping_neg();
                out.push(compress245(BoundFactor{scope:low,values:a.to_vec()},field));
                out.push(compress245(BoundFactor{scope:f.scope^low,values:b.to_vec()},field));
                separated+=1;continue;
            }
        }
        out.push(f);
    }
    (out,separated)
}
fn merge245(factors:Vec<BoundFactor>,field:PrimeField)->Vec<BoundFactor>{
    let mut grouped=BTreeMap::<u64,Vec<u32>>::new();
    for f in factors{
        let f=compress245(f,field);
        let row=grouped.entry(f.scope).or_insert_with(||vec![1;f.values.len()]);
        for (x,y) in row.iter_mut().zip(f.values){*x=field.mul(*x,y);}
    }
    grouped.into_iter().map(|(scope,values)|compress245(BoundFactor{scope,values},field)).collect()
}
fn restrict245(f:&BoundFactor,bit:u64,one:bool)->BoundFactor{
    if f.scope&bit==0{return f.clone();}
    let k=(f.scope&(bit-1)).count_ones();
    let values=f.values.iter().enumerate().filter_map(|(i,&v)|(((i>>k)&1!=0)==one).then_some(v)).collect();
    BoundFactor{scope:f.scope&!bit,values}
}
#[derive(Default,Debug)]
struct Work245{cells:u64,products:u64,width:u32,branches:u64,forced:u64,zeros:u64,peak:usize}
fn contract245(mut factors:Vec<BoundFactor>,mut alive:u64,field:PrimeField,reverse:bool,w:&mut Work245,cap:u64)->Option<u32>{
    let mut scalar=1u32;
    loop{
        factors=merge245(factors,field);
        if factors.iter().any(|f|f.values.iter().all(|&x|x==0)){w.zeros+=1;return Some(0);}
        factors.retain(|f|{
            if f.scope==0{scalar=field.mul(scalar,f.values[0]);false}else{true}
        });
        if scalar==0{w.zeros+=1;return Some(0);}
        if alive==0{assert!(factors.is_empty());return Some(scalar);}
        if let Some((bit,one))=factors.iter().find_map(|f|{
            (f.scope.count_ones()==1&&f.values.contains(&0)).then_some((f.scope,f.values[0]==0))
        }){
            assert_ne!(alive&bit,0);
            factors=factors.iter().map(|f|restrict245(f,bit,one)).collect();
            alive&=!bit;w.forced+=1;continue;
        }
        let graph=adjacency220(&factors);
        let v=if reverse{
            scope_ids(alive).into_iter().min_by_key(|&v|{
                let nb=graph[v]&alive;
                let missing=scope_ids(nb).iter().map(|&u|(nb&!graph[u]&!(1u64<<u)).count_ones()).sum::<u32>()/2;
                (missing,nb.count_ones(),47-v)
            }).unwrap()
        }else{choose220(&graph,alive)};
        let bit=1u64<<v;
        let scope=graph[v]&alive;
        let width=scope.count_ones();
        if width>16{
            // Deterministic branching; count both children before claiming a sum.
            // Branch on maximum live degree to reduce the residual graph.
            if w.branches>=4096{return None;}
            let cut=scope_ids(alive).into_iter().max_by_key(|&v|((graph[v]&alive).count_ones(),if reverse{v}else{47-v})).unwrap();
            let cutbit=1u64<<cut;
            w.branches+=1;
            let a=contract245(factors.iter().map(|f|restrict245(f,cutbit,false)).collect(),alive&!cutbit,field,reverse,w,cap)?;
            let b=contract245(factors.iter().map(|f|restrict245(f,cutbit,true)).collect(),alive&!cutbit,field,reverse,w,cap)?;
            return Some(field.mul(scalar,field.add(a,b)));
        }
        let (bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|f.scope&bit!=0);
        factors=rest;alive&=!bit;
        if bucket.is_empty(){scalar=field.mul(scalar,2);continue;}
        let size=1usize<<width;
        let work=2*(size as u64)*(bucket.len() as u64);
        if work>cap.saturating_sub(w.products){return None;}
        w.cells+=size as u64;w.products+=work;w.width=w.width.max(width);
        w.peak=w.peak.max(size);
        let mut zero=vec![1u32;size];let mut one=zero.clone();
        for f in bucket{
            let projection=mod11_projection(scope,f.scope);
            let offset=1usize<<(f.scope&(bit-1)).count_ones();
            for ((a,b),i) in zero.iter_mut().zip(&mut one).zip(mod11_indices(&projection)){
                *a=field.mul(*a,f.values[i]);*b=field.mul(*b,f.values[i|offset]);
            }
        }
        for (a,b) in zero.iter_mut().zip(one){*a=field.add(*a,b);}
        factors.push(BoundFactor{scope,values:zero});
    }
}
fn direct245(base:&[BoundFactor],alive:u64,field:PrimeField)->u32{
    let vars=scope_ids(alive);
    assert!(vars.len()<=12);
    (0..1usize<<vars.len()).fold(0,|s,a|{
        let assignment=vars.iter().enumerate().fold(0u64,|m,(i,&v)|m|((((a>>i)&1) as u64)<<v));
        let weight=base.iter().fold(1,|v,f|{
            let index=scope_ids(f.scope).iter().enumerate().fold(0,|s,(i,&x)|s|((((assignment>>x)&1) as usize)<<i));
            field.mul(v,f.values[index]%field.p)
        });
        field.add(s,weight)
    })
}
#[test]
fn cipc245_global_controls(){
    let mut checks=0;let mut zero=0;
    for p in [3,5,7,11,65521]{
        let field=PrimeField::new(p);
        for seed in 0..64u32{
            let fs:Vec<_>=[3u64,6,12,9,5,10].into_iter().enumerate().map(|(i,scope)|BoundFactor{
                scope,values:(0..4).map(|j|(seed.wrapping_mul(17)+(i as u32)*11+j*7+j*j*seed)%19).collect()
            }).collect();
            let expected=direct245(&fs,15,field);
            let (sat,_)=support245(&fs,p,15);
            if !sat{assert_eq!(expected,0);zero+=1;}
            let (reduced,_)=prepare245(&fs,field);
            assert_eq!(direct245(&reduced,15,field),expected);
            for reverse in [false,true]{
                assert_eq!(contract245(reduced.clone(),15,field,reverse,&mut Work245::default(),262144),Some(expected));
                checks+=1;
            }
        }
    }
    let contradiction=vec![BoundFactor{scope:1,values:vec![1,0]},BoundFactor{scope:1,values:vec![0,1]}];
    assert!(!support245(&contradiction,3,1).0);
    let dense=vec![BoundFactor{scope:3,values:vec![1,2,2,2]}];
    assert_eq!(contract245(dense,3,PrimeField::new(5),false,&mut Work245::default(),0),None);
    assert_eq!(checks,640);
    println!("CIPC245_CONTROL|direct={checks}|support_zero={zero}|contradiction=1|refusal=1|status=PASS");
}
#[test]
fn cipc245_complete_small_prime_residues(){
    let Some((base,divisor,_,source))=source244() else{return;};
    let alive=(1u64<<48)-1;
    let mut receipts=String::new();let(mut complete,mut zeros)=(0,0);
    for p in [3,5,7,11,13,17,19,23]{
        let field=PrimeField::new(p);
        let(sat,forbidden)=support245(&base,p,alive);
        let(reduced,separated)=prepare245(&base,field);
        let(sat2,_)=support245(&reduced,p,alive);
        assert_eq!(sat,sat2);
        let mut w=Work245::default();let mut v=Work245::default();
        let(a,b)=if sat{
            (contract245(reduced.clone(),alive,field,false,&mut w,16_000_000),
             contract245(reduced,alive,field,true,&mut v,16_000_000))
        }else{zeros+=1;(Some(0),Some(0))};
        if let (Some(x),Some(y))=(a,b){assert_eq!(x,y);}
        let agreed=a.zip(b).map(|(x,_)|x);
        complete+=usize::from(agreed.is_some());
        let restored=agreed.map(|x|field.mul(x,crt_limb_mod(&divisor,p)));
        let line=format!("CIPC245_PRIME|prime={p}|support_sat={sat}|forbidden={forbidden}|separated={separated}|normalized={agreed:?}|restored={restored:?}|forward={a:?}|reverse={b:?}|products={}|independent_products={}|width={}|branches={}|forced={}|source_sha256={source}|status={}\n",w.products,v.products,w.width.max(v.width),w.branches+v.branches,w.forced+v.forced,if agreed.is_some(){"COMPLETE_RESIDUE"}else{"HOLD"});
        print!("{line}");receipts.push_str(&line);
    }
    println!("CIPC245_CENSUS|primes=8|complete={complete}|support_zero={zeros}|sha256={}|global_weighted=HOLD|status=PASS",hash_bytes(receipts.as_bytes()));
}


// CIPC247: strengthen the weighted CRT envelope without repeating a residue.
// Every assignment product is divisible by D. Mini-bucket minima are
// lower bounds because independent minimizations relax shared variables.
fn weighted_floor247(base:&[BoundFactor],p:u32,cap:u32)->u32{
    let fs=base.iter().map(|f|BoundFactor{scope:f.scope,values:f.values.iter().map(|&x|valuation(x,p)).collect()}).collect();
    bounded_extremum(fs,&BOUND_ORDER,cap,false)
}
fn prime_factors247(mut v:u32,primes:&mut BTreeSet<u32>){
    let mut p=2;
    while p<=v/p{
        if v%p==0{
            primes.insert(p);
            while v%p==0{v/=p;}
        }
        p+=1;
    }
    if v>1{primes.insert(v);}
}
fn log_bound247(base:&[BoundFactor],cap:u32)->usize{
    let mut cache=BTreeMap::new();
    let fs=base.iter().map(|f|BoundFactor{scope:f.scope,values:f.values.iter().map(|&x|
        *cache.entry(x).or_insert_with(||log_upper256(x))).collect()}).collect();
    let score=bounded_extremum(fs,&BOUND_ORDER,cap,true);
    48+score.div_ceil(256) as usize
}
#[test]
fn cipc247_weighted_crt_envelope(){
    let Some((base,local_divisor,old_bound,source))=source244() else{return;};
    let alive=(1u64<<48)-1;
    let mut primes=BTreeSet::new();
    for f in &base{for &v in &f.values{prime_factors247(v,&mut primes);}}
    assert!(primes.iter().all(|&p|bound_prime(p)));
    let mut divisor=vec![1u32];
    let mut receipts=String::new();
    let mut positive=0;
    for p in primes.iter().copied(){
        let (sat,forbidden)=support245(&base,p,alive);
        // If a nonzero product exists, the minimum valuation is exactly zero.
        let (lo12,lo16)=if sat{(0,0)}else{
            (weighted_floor247(&base,p,12),weighted_floor247(&base,p,16))
        };
        let k=lo12.max(lo16).max(u32::from(!sat));
        if k>0{positive+=1;}
        for _ in 0..k{multiply_small(&mut divisor,p);}
        let line=format!("CIPC247_FACTOR|prime={p}|support_sat={sat}|forbidden={forbidden}|min12={lo12}|min16={lo16}|floor={k}\n");
        print!("{line}");receipts.push_str(&line);
    }
    for p in [3,5,7,11,13,17,19,23]{assert_eq!(crt_limb_mod(&divisor,p),0);}
    let upper12=log_bound247(&base,12);
    let upper16=log_bound247(&base,16);
    let mut direct_upper=vec![1u32];
    for _ in 0..48{multiply_small(&mut direct_upper,2);}
    for f in &base{multiply_small(&mut direct_upper,*f.values.iter().max().unwrap());}
    let direct_bits=word_bits(&direct_upper);
    let upper=old_bound.min(direct_bits).min(upper12).min(upper16);
    let bits=word_bits(&divisor);
    assert!(bits<=upper+1);
    let quotient=upper-(bits-1);
    let mut modulus=vec![1u32];let mut lanes=Vec::new();let mut p=2147483647u32;
    while word_bits(&modulus)<=quotient+1{
        if bound_prime(p)&&crt_limb_mod(&divisor,p)!=0{
            multiply_small(&mut modulus,p);lanes.push(p);
        }
        p-=2;
    }
    assert!(!lanes.is_empty());
    assert!(word_bits(&modulus)>quotient+1);
    let hex=|x:&[u32]|x.iter().rev().map(|v|format!("{v:08x}")).collect::<Vec<_>>().join("");
    println!("CIPC247_ENVELOPE|source={source}|candidate_primes={}|positive_floors={positive}|old_bound={old_bound}|direct_upper_bits={direct_bits}|upper12={upper12}|upper16={upper16}|upper={upper}|local_divisor_bits={}|extra_divisor_bits={bits}|quotient_bound_exp={quotient}|large_primes={}|modulus_bits={}|divisor_hex={}|prime_list={}|sha256={}|global_weighted=HOLD|status=PASS",
        primes.len(),word_bits(&local_divisor),lanes.len(),word_bits(&modulus),hex(&divisor),
        lanes.iter().map(u32::to_string).collect::<Vec<_>>().join(","),hash_bytes(receipts.as_bytes()));
}
#[test]
fn cipc247_floor_controls(){
    let mut checks=0;
    for seed in 0..64u32{
        let fs:Vec<_>=[3u64,6,12,9,5,10].into_iter().enumerate().map(|(i,scope)|BoundFactor{
            scope,values:(0..4).map(|j|1+(seed*17+(i as u32)*11+j*7+j*j*seed)%63).collect()
        }).collect();
        for p in [2,3,5,7,11]{
            let vals:Vec<_>=fs.iter().map(|f|BoundFactor{scope:f.scope,values:f.values.iter().map(|&x|valuation(x,p)).collect()}).collect();
            let exact=(0usize..16).map(|a|vals.iter().map(|f|{
                let index=scope_ids(f.scope).iter().enumerate().fold(0usize,|s,(i,&v)|s|(((a>>v)&1)<<i));
                f.values[index]
            }).sum::<u32>()).min().unwrap();
            assert!(weighted_floor247(&fs,p,2)<=exact);
            assert_eq!(weighted_floor247(&fs,p,4),exact);
            let (sat,_)=support245(&fs,p,15);
            assert_eq!(sat,exact==0);
            checks+=1;
        }
    }
    assert_eq!(checks,320);
    println!("CIPC247_CONTROL|exact={checks}|relaxation={checks}|support={checks}|status=PASS");
}

// CIPC248: fixed canonical universe, no duplicate clauses, at most three
// distinct nonempty, non-tautological clauses of width at most three.
// This is an address bijection, not an assumed answer lookup table.
fn choose248(n:usize,k:usize)->u128{
    if k>n{return 0;}
    let k=k.min(n-k);
    (1..=k).fold(1u128,|a,i|a.checked_mul((n-i+1) as u128).unwrap()/(i as u128))
}
fn capacity248(c:usize,m:usize)->u128{(0..=m).map(|k|choose248(c,k)).sum()}
fn rank248(c:usize,m:usize,ids:&[usize])->Option<u128>{
    if ids.len()>m||ids.iter().any(|&i|i>=c)||ids.windows(2).any(|w|w[0]>=w[1]){return None;}
    Some((0..ids.len()).map(|k|choose248(c,k)).sum::<u128>()+
        ids.iter().enumerate().map(|(i,&v)|choose248(v,i+1)).sum::<u128>())
}
fn unrank248(c:usize,m:usize,mut address:u128)->Option<Vec<usize>>{
    if address>=capacity248(c,m){return None;}
    let mut k=0;
    while address>=choose248(c,k){address-=choose248(c,k);k+=1;}
    let mut ids=vec![0;k];let mut hi=c;
    for i in (1..=k).rev(){
        let mut low=i-1;let mut high=hi-1;
        while low<high{
            let mid=low+(high-low).div_ceil(2);
            if choose248(mid,i)<=address{low=mid;}else{high=mid-1;}
        }
        ids[i-1]=low;address-=choose248(low,i);hi=low;
    }
    assert_eq!(address,0);Some(ids)
}
fn clauses248(n:usize)->Vec<(usize,usize)>{
    let mut out=Vec::new();
    for scope in 1usize..1usize<<n{
        if scope.count_ones()>3{continue;}
        let mut positive=scope;
        loop{
            out.push((positive,scope^positive));
            if positive==0{break;}
            positive=(positive-1)&scope;
        }
    }
    out
}
fn clause248(c:(usize,usize),a:usize,n:usize)->bool{
    let (pos,neg)=c;
    (0..n).any(|i|{
        let b=1usize<<i;
        (pos&b!=0&&a&b!=0)||(neg&b!=0&&a&b==0)
    })
}
#[test]
fn cipc248_finite_universe_address(){
    let mut receipts=String::new();let(mut formulas,mut assignments)=(0usize,0usize);
    for (n,m,expected) in [(4usize,2usize,2081u128),(5,2,8516),(4,3,43745)]{
        let cs=clauses248(n);
        assert_eq!(cs.len() as u128,2*n as u128+4*choose248(n,2)+8*choose248(n,3));
        let count=capacity248(cs.len(),m);
        assert_eq!(count,expected);
        let full=(1u64<<(1usize<<n))-1;
        let masks:Vec<_>=cs.iter().map(|&(pos,neg)|{
            (0..1usize<<n).fold(0u64,|mask,a|mask|
                (u64::from((a&pos)!=0||((!a)&neg)!=0)<<a))
        }).collect();
        let mut sat=0;let mut unsat=0;let mut bytes=Vec::new();
        for address in 0..count{
            let ids=unrank248(cs.len(),m,address).unwrap();
            assert_eq!(rank248(cs.len(),m,&ids),Some(address));
            let answer=ids.iter().fold(full,|a,&i|a&masks[i]);
            let direct=(0..1usize<<n).fold(0u64,|mask,a|mask|
                (u64::from(ids.iter().all(|&i|clause248(cs[i],a,n)))<<a));
            assert_eq!(answer,direct);
            if answer==0{unsat+=1;}else{
                sat+=1;
                let witness=answer.trailing_zeros() as usize;
                assert!(ids.iter().all(|&i|clause248(cs[i],witness,n)));
            }
            bytes.extend_from_slice(&address.to_le_bytes());
            bytes.extend_from_slice(&answer.to_le_bytes());
        }
        assert_eq!(sat+unsat,count);
        assert!(unrank248(cs.len(),m,count).is_none());
        assert!(rank248(cs.len(),m,&[0,0]).is_none());
        assert!(rank248(cs.len(),m,&[cs.len()]).is_none());
        assert!(rank248(cs.len(),m,&[1,0]).is_none());
        let line=format!("CIPC248_DOMAIN|variables={n}|clauses={m}|clause_types={}|formulas={count}|sat={sat}|unsat={unsat}|address_bits={}|assignment_checks={}|sha256={}\n",
            cs.len(),128-(count-1).leading_zeros(),count*(1u128<<n),hash_bytes(&bytes));
        print!("{line}");receipts.push_str(&line);
        formulas+=count as usize;assignments+=(count as usize)*(1usize<<n);
    }
    assert_eq!((formulas,assignments),(54342,1005728));
    println!("CIPC248_CENSUS|domains=3|formulas={formulas}|assignment_checks={assignments}|sha256={}|status=PASS",hash_bytes(receipts.as_bytes()));
}

 
// CIPC250: retain cut variables in mini-bucket extrema and evaluate all
// branch bounds from one symbolic elimination per objective.
fn conditional_extremum250(mut factors:Vec<BoundFactor>,order:&[usize],cap:u32,maximum:bool)->(u32,Vec<BoundFactor>) {
    let mut scalar=0u32;
    for &v in order {
        let bit=1u64<<v;
        let (mut bucket,rest):(Vec<_>,Vec<_>)=factors.into_iter().partition(|f|f.scope&bit!=0);
        factors=rest;
        bucket.sort_by_cached_key(|f|(std::cmp::Reverse(f.scope.count_ones()),scope_ids(f.scope)));
        let mut groups:Vec<(u64,Vec<BoundFactor>)>=Vec::new();
        for f in bucket {
            assert!(f.scope.count_ones()<=cap);
            let best=groups.iter().enumerate().filter_map(|(i,(s,_))|{
                let size=(*s|f.scope).count_ones();
                (size<=cap).then_some((size,i))
            }).min();
            if let Some((_,i))=best {
                groups[i].0|=f.scope;
                groups[i].1.push(f);
            } else {
                groups.push((f.scope,vec![f]));
            }
        }
        for (union,group) in groups {
            let scope=union&!bit;
            let size=1usize<<scope.count_ones();
            let mut zero=vec![0u32;size];
            let mut one=vec![0u32;size];
            for f in group {
                let projection=mod11_projection(scope,f.scope);
                let split=projection.len().min(10);
                let lo=mod11_indices(&projection[..split]);
                let hi=mod11_indices(&projection[split..]);
                let low_mask=lo.len()-1;
                let offset=1usize<<(f.scope&(bit-1)).count_ones();
                for (i,(a,b)) in zero.iter_mut().zip(one.iter_mut()).enumerate(){
                    let index=lo[i&low_mask]|hi[i>>split];
                    *a=a.checked_add(f.values[index]).unwrap();
                    *b=b.checked_add(f.values[index|offset]).unwrap();
                }
            }
            for (a,b) in zero.iter_mut().zip(one) {
                *a=if maximum {(*a).max(b)} else {(*a).min(b)};
            }
            if scope==0 {scalar=scalar.checked_add(zero[0]).unwrap();}
            else {factors.push(BoundFactor{scope,values:zero});}
        }
    }
    (scalar,factors)
}
fn conditional_values250(base:Vec<BoundFactor>,cut:&[usize],order:&[usize],cap:u32,maximum:bool)->Vec<u32>{
    let (scalar,factors)=conditional_extremum250(base,order,cap,maximum);
    let fixed=cut.iter().fold(0u64,|s,&v|s|(1u64<<v));
    assert!(factors.iter().all(|f|f.scope&!fixed==0));
    let mut out=vec![scalar;1usize<<cut.len()];
    for f in factors{
        let vars=scope_ids(f.scope);
        let positions:Vec<_>=vars.iter().map(|v|cut.iter().position(|c|c==v).unwrap()).collect();
        for (b,value) in out.iter_mut().enumerate(){
            let index=positions.iter().enumerate().fold(0usize,|a,(i,&p)|a|(((b>>p)&1)<<i));
            *value=value.checked_add(f.values[index]).unwrap();
        }
    }
    out
}
#[test]
fn cipc250_conditional_bound_controls(){
    let mut comparisons=0;
    for seed in 0..64u32{
        let fs:Vec<_>=[3u64,6,12,9,5,10].into_iter().enumerate().map(|(i,scope)|BoundFactor{
            scope,values:(0..4).map(|j|(seed*17+i as u32*11+j*7+j*j*seed)%63).collect()
        }).collect();
        for cap in [2,4]{
            let lower=conditional_values250(fs.clone(),&[3,1],&[0,2],cap,false);
            let upper=conditional_values250(fs.clone(),&[3,1],&[0,2],cap,true);
            for b in 0..4{
                let fixed=cut_assignment244(&[3,1],b);
                let scores:Vec<u32>=(0..16u64).filter(|&a|a&10==fixed).map(|a|fs.iter().map(|f|{
                    let v=scope_ids(f.scope);
                    f.values[((a>>v[0])&1) as usize|((((a>>v[1])&1) as usize)<<1)]
                }).sum()).collect();
                assert!(lower[b]<=*scores.iter().min().unwrap());
                assert!(upper[b]>=*scores.iter().max().unwrap());
                if cap==4{assert_eq!(lower[b],*scores.iter().min().unwrap());assert_eq!(upper[b],*scores.iter().max().unwrap());}
                comparisons+=1;
            }
        }
    }
    assert_eq!(comparisons,512);
    println!("CIPC250_CONTROL|branches={comparisons}|status=PASS");
}
#[test]
fn cipc250_source_branch_bounds(){
    let Some((base,_,_,source))=source244() else{return;};
    assert_eq!(source,"4f7fdab43cffd7a7c027d83dd2e782fdf3565bc15f69bd0a551455207a41bb72");
    let alive=(1u64<<48)-1;
    let fixed=CRT_CUT.iter().fold(0u64,|s,&v|s|(1u64<<v));
    let order:Vec<_>=BOUND_ORDER.into_iter().filter(|&v|fixed&(1u64<<v)==0).collect();
    assert_eq!(order.len(),33);
    let mut cache=BTreeMap::new();
    let logs:Vec<_>=base.iter().map(|f|BoundFactor{scope:f.scope,values:f.values.iter().map(|&v|
        *cache.entry(v).or_insert_with(||log_upper256(v))).collect()}).collect();
    let upper=conditional_values250(logs,&CRT_CUT,&order,16,true);
    let max_global=log_bound247(&base,16)-48;
    let primes=[2u32,3,5,7,11,13,17,19,23];
    let mut low_logs=vec![0u32;32768];
    let mut exponents=vec![[0u32;9];32768];
    let mut divisor=vec![1u32];
    for (pi,p) in primes.into_iter().enumerate(){
        let global=weighted_floor247(&base,p,16).max(weighted_floor247(&base,p,12))
            .max(u32::from(!support245(&base,p,alive).0));
        for _ in 0..global{multiply_small(&mut divisor,p);}
        let factors=base.iter().map(|f|BoundFactor{scope:f.scope,values:f.values.iter().map(|&v|valuation(v,p)).collect()}).collect();
        let lower=conditional_values250(factors,&CRT_CUT,&order,16,false);
        let log_floor=log_upper256(p)-u32::from(!p.is_power_of_two());
        for ((acc,e),k) in low_logs.iter_mut().zip(&mut exponents).zip(lower){
            e[pi]=global.max(k);*acc+=e[pi]*log_floor;
        }
    }
    let global_bits=word_bits(&divisor)-1;
    let mut modulus=vec![1u32];let mut schedule=Vec::new();let mut bits=vec![word_bits(&modulus)];
    let mut p=2_147_483_647u32;
    while schedule.len()<81{
        if bound_prime(p){schedule.push(p);multiply_small(&mut modulus,p);bits.push(word_bits(&modulus));}
        p-=2;
    }
    let mut histogram=BTreeMap::<usize,usize>::new();
    let mut ledger=String::new();let mut total=0usize;
    for (b,(hi,lo)) in upper.into_iter().zip(low_logs).enumerate(){
        let exp=33+(hi.div_ceil(256) as usize).min(max_global);
        let floor=global_bits.max((lo/256) as usize);
        assert!(exp>=floor);
        let q=exp-floor;
        let n=bits.iter().position(|&v|v>q+1).expect("global schedule must suffice");
        *histogram.entry(n).or_default()+=1;total+=n;
        use std::fmt::Write as _;
        let powers=exponents[b].iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        writeln!(&mut ledger,"CIPC250_BRANCH|id={b}|upper_exp={exp}|divisor_floor_exp={floor}|quotient_exp={q}|primes={n}|exponents={powers}").unwrap();
    }
    assert_eq!(histogram.values().sum::<usize>(),32768);
    assert!(total<=81*32768);
    if let Ok(path)=std::env::var("CIPC250_BRANCH_OUTPUT"){std::fs::write(path,&ledger).unwrap();}
    for (n,count) in histogram{println!("CIPC250_HIST|primes={n}|branches={count}");}
    println!("CIPC250_CENSUS|source={source}|branches=32768|branch_prime_tasks={total}|global_tasks=2654208|sha256={}|status=PASS",hash_bytes(ledger.as_bytes()));
}

// CIPC251: actual normalized 572-table weighted CNF export. A separate
// literal evaluator verifies unique extension for all rows of every factor.
#[test]
fn cipc251_weighted_cnf_export(){
    let Some((base,divisor,_,source))=source244() else{return;};
    assert_eq!(source,"4f7fdab43cffd7a7c027d83dd2e782fdf3565bc15f69bd0a551455207a41bb72");
    assert_eq!(base.len(),572);
    let mut cnf=String::from("c t wmc\nc CIPC251 normalized weighted source; no projection\np cnf 2336 6864\n");
    let mut map=String::new();let mut checks=0;
    use std::fmt::Write as _;
    for (i,f) in base.iter().enumerate(){
        let vars=scope_ids(f.scope);
        assert_eq!(vars.len(),2);
        let core=[vars[0] as i32+1,vars[1] as i32+1];
        let selectors=std::array::from_fn::<_,4,_>(|row|49+(4*i+row) as i32);
        let mut clauses=Vec::<Vec<i32>>::new();
        for (row,&s) in selectors.iter().enumerate(){
            let lits=std::array::from_fn::<_,2,_>(|k|if row&(1<<k)==0{-core[k]}else{core[k]});
            clauses.push(vec![-s,lits[0]]);clauses.push(vec![-s,lits[1]]);
            clauses.push(vec![s,-lits[0],-lits[1]]);
            writeln!(&mut map,"CIPC251_ROW|factor={i}|scope={:012x}|row={row}|selector={s}|weight={}",f.scope,f.values[row]).unwrap();
        }
        for row in 0..4usize{
            for mask in 0..16usize{
                let holds=clauses.iter().all(|c|c.iter().any(|&l|{
                    let v=l.abs();
                    let value=if let Some(k)=core.iter().position(|&x|x==v){row&(1<<k)!=0}
                        else{mask&(1<<selectors.iter().position(|&x|x==v).unwrap())!=0};
                    value==(l>0)
                }));
                assert_eq!(holds,mask==1<<row);
                if holds{assert_eq!(f.values[mask.trailing_zeros() as usize],f.values[row]);}
                checks+=1;
            }
        }
        for c in clauses{for l in c{write!(&mut cnf,"{l} ").unwrap();}cnf.push_str("0\n");}
        for (row,&s) in selectors.iter().enumerate(){
            writeln!(&mut cnf,"c p weight {s} {} 0",f.values[row]).unwrap();
            writeln!(&mut cnf,"c p weight {} 1 0",-s).unwrap();
        }
    }
    for v in 1..=48{writeln!(&mut cnf,"c p weight {v} 1 0").unwrap();writeln!(&mut cnf,"c p weight {} 1 0",-v).unwrap();}
    assert_eq!(checks,36608);
    assert_eq!(map.lines().count(),2288);
    assert_eq!(cnf.lines().filter(|l|!l.starts_with('c')&&!l.starts_with('p')).count(),6864);
    let divisor_hex=divisor.iter().rev().map(|v|format!("{v:08x}")).collect::<Vec<_>>().join("");
    if let Ok(path)=std::env::var("CIPC251_CNF_OUTPUT"){std::fs::write(path,&cnf).unwrap();}
    if let Ok(path)=std::env::var("CIPC251_MAP_OUTPUT"){std::fs::write(path,&map).unwrap();}
    println!("CIPC251_EXPORT|source={source}|factors=572|variables=2336|clauses=6864|local_checks={checks}|cnf_sha256={}|map_sha256={}|local_divisor_hex={divisor_hex}|external_result=HOLD|status=PASS",hash_bytes(cnf.as_bytes()),hash_bytes(map.as_bytes()));
}


// CIPC252: reparse actual serialized WMC bytes, independent of the
// exporter's clause ordering and row-map formatting. Every auxiliary is
// used by exactly its own three defining clauses; all literal weights
// are explicit. Compare each block to the authenticated source table.
fn verify_wcnf252(text:&str,base:&[BoundFactor],core_count:usize)->Option<usize>{
    let n=core_count.checked_add(base.len().checked_mul(4)?)?;
    let m=base.len().checked_mul(12)?;
    let n_i32=i32::try_from(n).ok()?;
    let mut header=false;
    let mut kind=false;
    let mut weights=BTreeMap::<i32,u32>::new();
    let mut clauses=BTreeSet::<Vec<i32>>::new();
    for line in text.lines(){
        let tokens:Vec<_>=line.split_whitespace().collect();
        if tokens.is_empty(){continue;}
        match tokens.as_slice(){
            ["c","t","wmc"] if !kind=>kind=true,
            ["c","p","weight",l,w,"0"]=>{
                let lit=l.parse::<i32>().ok()?;
                if lit==0||lit.checked_abs()? > n_i32{return None;}
                if weights.insert(lit,w.parse::<u32>().ok()?).is_some(){return None;}
            }
            ["p","cnf",v,c] if !header=>{
                if v.parse::<usize>().ok()?!=n||c.parse::<usize>().ok()?!=m{return None;}
                header=true;
            }
            ["c",rest @ ..] if !matches!(rest.first(),Some(&"p")|Some(&"t"))=>{},
            _=>{
                if !header||tokens.last()!=Some(&"0"){return None;}
                let mut lits=tokens[..tokens.len()-1].iter().map(|t|t.parse::<i32>()).collect::<Result<Vec<_>,_>>().ok()?;
                if lits.is_empty()||lits.iter().any(|&l|l==0||!matches!(l.checked_abs(),Some(a) if a<=n_i32)){return None;}
                lits.sort_unstable();
                if lits.windows(2).any(|w|w[0]==w[1])||!clauses.insert(lits){return None;}
            }
        }
    }
    if !header||!kind||weights.len()!=2*n||clauses.len()!=m{return None;}
    for v in 1..=i32::try_from(core_count).ok()?{
        if weights.remove(&v)!=Some(1)||weights.remove(&-v)!=Some(1){return None;}
    }
    let mut checks=0;
    for (i,f) in base.iter().enumerate(){
        let ids=scope_ids(f.scope);
        if ids.len()!=2||ids[1]>=core_count||f.values.len()!=4{return None;}
        let x=i32::try_from(ids[0]+1).ok()?;
        let y=i32::try_from(ids[1]+1).ok()?;
        for (row,&value) in f.values.iter().enumerate(){
            let selector=i32::try_from(core_count+4*i+row+1).ok()?;
            if weights.remove(&selector)!=Some(value)||weights.remove(&-selector)!=Some(1){return None;}
            let a=if row&1==0{-x}else{x};
            let b=if row&2==0{-y}else{y};
            for mut clause in [vec![a,-selector],vec![b,-selector],vec![-a,-b,selector]]{
                clause.sort_unstable();
                if !clauses.remove(&clause){return None;}
                checks+=1;
            }
        }
    }
    if !clauses.is_empty()||!weights.is_empty(){return None;}
    Some(checks)
}
#[test]
fn cipc252_serialized_semantic_control(){
    let f=vec![BoundFactor{scope:3,values:vec![2,3,5,7]}];
    let mut text=String::from("c t wmc\np cnf 6 12\n-3 -1 0\n-3 -2 0\n3 1 2 0\n-4 1 0\n-4 -2 0\n4 -1 2 0\n-5 -1 0\n-5 2 0\n5 1 -2 0\n-6 1 0\n-6 2 0\n6 -1 -2 0\n");
    for (v,w) in [1,1,2,3,5,7].into_iter().enumerate(){
        use std::fmt::Write as _;
        writeln!(&mut text,"c p weight {} {w} 0\nc p weight -{} 1 0",v+1,v+1).unwrap();
    }
    assert_eq!(verify_wcnf252(&text,&f,2),Some(12));
    for (old,new) in [("-3 -1 0","-3 1 0"),("c p weight 4 3 0","c p weight 4 7 0"),
        ("c p weight -4 1 0","c p weight -3 1 0"),("p cnf 6 12","p cnf 7 12"),
        ("c t wmc","c t pwmc"),("6 -1 -2 0","6 -1 -2 0\n6 -1 -2 0"),
        ("-5 2 0","-5 2 -2147483648 0"),("c p weight 1 1 0","c p weight 1 0 0")]{
        assert!(verify_wcnf252(&text.replace(old,new),&f,2).is_none());
    }
    let mut body:Vec<_>=text.lines().skip(2).collect();
    body.reverse();
    let reversed=format!("c t wmc\np cnf 6 12\n{}",body.join("\n"));
    assert_eq!(verify_wcnf252(&reversed,&f,2),Some(12));
    println!("CIPC252_CONTROL|semantic=12|mutation_rejections=8|reordered=PASS|status=PASS");
}
#[test]
fn cipc252_source_serialized_semantics(){
    let Ok(path)=std::env::var("CIPC252_CNF_INPUT") else{return;};
    let (base,_,_,source)=source244().expect("CIPC252 requires authenticated source");
    let text=std::fs::read_to_string(path).unwrap();
    assert_eq!(verify_wcnf252(&text,&base,48),Some(6864));
    println!("CIPC252_SOURCE|source={source}|clauses=6864|weights=4672|cnf_sha256={}|external_count=HOLD|status=PASS",hash_bytes(text.as_bytes()));
}


// CIPC256: execute the accepted adaptive schedule through exact branch
// recovery. Reuse CIPC209's limb arithmetic, rather than the older 64-lane
// interface, which cannot represent all of CIPC250's 64..71-prime schedules.
const CIPC256_SOURCE:&str="4f7fdab43cffd7a7c027d83dd2e782fdf3565bc15f69bd0a551455207a41bb72";
const CIPC256_LEDGER:&str="7462ab0e135fc98305d65baec55ba5199d06e8f7fc9f07109a9379a01ed71a96";
const CIPC256_FACTORS:[u32;9]=[2,3,5,7,11,13,17,19,23];

fn large_primes256(count:usize)->Vec<u32>{
    let mut ps=Vec::new();
    let mut p=2_147_483_647u32;
    while ps.len()<count{
        if bound_prime(p){ps.push(p);}
        p-=2;
    }
    ps
}
fn in_bound256(x:&[u32],exp:usize)->bool{
    let bits=word_bits(x);
    bits<=exp||(bits==exp+1&&x.iter().map(|w|w.count_ones()).sum::<u32>()==1)
}
fn reconstruct256(lanes:&[(u32,u32)],exp:usize,witness:(u32,u32))->Option<Vec<u32>>{
    if lanes.is_empty()||lanes.len()>81||exp>4096{return None;}
    let mut seen=BTreeSet::new();
    let mut x=vec![0u32];
    let mut modulus=vec![1u32];
    for &(p,r) in lanes{
        if p<=2||p>=1u32<<31||r>=p||!bound_prime(p)||!seen.insert(p){return None;}
        let field=PrimeField::new(p);
        let mm=crt_limb_mod(&modulus,p);
        if mm==0{return None;}
        let current=crt_limb_mod(&x,p);
        let delta=if r>=current{r-current}else{p-(current-r)};
        let k=field.mul(delta,field.pow(mm,p-2));
        crt_add_scaled(&mut x,&modulus,k);
        multiply_small(&mut modulus,p);
    }
    let (p,r)=witness;
    if p<=2||p>=1u32<<31||r>=p||!bound_prime(p)||seen.contains(&p){return None;}
    if word_bits(&modulus)<=exp+1||!in_bound256(&x,exp)||crt_limb_mod(&x,p)!=r{return None;}
    if lanes.iter().any(|&(p,r)|crt_limb_mod(&x,p)!=r){return None;}
    Some(x)
}
fn divisor256(exponents:&[u32;9])->Vec<u32>{
    let mut d=vec![1];
    for (&p,&e) in CIPC256_FACTORS.iter().zip(exponents){
        for _ in 0..e{multiply_small(&mut d,p);}
    }
    d
}
fn hex256(x:&[u32])->String{
    x.iter().rev().map(|w|format!("{w:08x}")).collect::<Vec<_>>().join("")
}
#[derive(Debug)]
struct BranchBound256{upper:usize,floor:usize,quotient:usize,lanes:usize,exponents:[u32;9]}
fn read_bound256(text:&str,branch:usize)->Option<BranchBound256>{
    if branch>=32768||hash_bytes(text.as_bytes())!=CIPC256_LEDGER{return None;}
    let mut found=None;
    let mut count=0usize;
    let mut tasks=0usize;
    for (id,line) in text.lines().enumerate(){
        let fields:Vec<_>=line.split('|').collect();
        if fields.len()!=7||fields[0]!="CIPC250_BRANCH"||fields[1].strip_prefix("id=")?.parse::<usize>().ok()?!=id{return None;}
        let upper=fields[2].strip_prefix("upper_exp=")?.parse::<usize>().ok()?;
        let floor=fields[3].strip_prefix("divisor_floor_exp=")?.parse::<usize>().ok()?;
        let quotient=fields[4].strip_prefix("quotient_exp=")?.parse::<usize>().ok()?;
        let lanes=fields[5].strip_prefix("primes=")?.parse::<usize>().ok()?;
        let exponents:[u32;9]=fields[6].strip_prefix("exponents=")?.split(',').map(str::parse::<u32>)
            .collect::<Result<Vec<_>,_>>().ok()?.try_into().ok()?;
        if upper>4075||floor>upper||upper-floor!=quotient||!(64..=71).contains(&lanes)
            ||exponents.iter().any(|&e|e>10000){return None;}
        if id==branch{found=Some(BranchBound256{upper,floor,quotient,lanes,exponents});}
        count+=1;tasks+=lanes;
    }
    if count!=32768||tasks!=2223844{return None;}
    found
}
#[test]
fn cipc256_wide_recovery_controls(){
    let ps=large_primes256(72);
    let mut x=vec![1u32];
    for _ in 0..2050{multiply_small(&mut x,2);}
    crt_add_scaled(&mut x,&[1],12345);
    let lanes:Vec<_>=ps[..69].iter().map(|&p|(p,crt_limb_mod(&x,p))).collect();
    let p=ps[69];let witness=(p,crt_limb_mod(&x,p));
    assert_eq!(reconstruct256(&lanes,2110,witness),Some(x.clone()));
    assert!(reconstruct256(&lanes[..64],2110,witness).is_none());
    assert!(reconstruct256(&lanes,2049,witness).is_none());
    assert!(reconstruct256(&lanes,2110,(p,(witness.1+1)%p)).is_none());
    let mut duplicate=lanes.clone();duplicate[1]=duplicate[0];
    assert!(reconstruct256(&duplicate,2110,witness).is_none());
    let mut changed=lanes.clone();changed[0].1=(changed[0].1+1)%changed[0].0;
    assert!(reconstruct256(&changed,2110,witness).is_none());
    assert!(reconstruct256(&lanes,2110,lanes[0]).is_none());
    assert!(read_bound256("",0).is_none());
    println!("CIPC256_CONTROL|lanes=69|value_bits=2051|negative_controls=7|status=PASS");
}
#[test]
fn cipc256_adaptive_source_branch(){
    let Ok(id)=std::env::var("CIPC256_BRANCH") else{return;};
    let branch=id.parse::<usize>().unwrap();
    let text=std::fs::read_to_string(std::env::var("CIPC256_LEDGER_INPUT").unwrap()).unwrap();
    let bound=read_bound256(&text,branch).expect("accepted CIPC250 branch ledger");
    let (base,_,_,source)=source244().expect("original weighted source required");
    assert_eq!(source,CIPC256_SOURCE);
    let divisor=divisor256(&bound.exponents);
    assert!(word_bits(&divisor)>bound.floor);
    let ps=large_primes256(bound.lanes+1);
    let mut modulus=vec![1u32];
    for &p in &ps[..bound.lanes-1]{multiply_small(&mut modulus,p);}
    assert!(word_bits(&modulus)<=bound.quotient+1);
    multiply_small(&mut modulus,ps[bound.lanes-1]);
    assert!(word_bits(&modulus)>bound.quotient+1);
    let plan=PrimePlan::compile(base.clone(),&CRT_CUT,&CRT_ORDER);
    let mut reversed=CRT_CUT;reversed.reverse();
    let replay=PrimePlan::compile(base,&reversed,&CRT_ORDER);
    let reverse_id=branch.reverse_bits()>>(usize::BITS-15);
    assert_eq!(cut_assignment244(&CRT_CUT,branch),cut_assignment244(&reversed,reverse_id));
    let mut lanes=Vec::new();
    let mut raw=Vec::new();
    let mut receipt=String::new();
    use std::fmt::Write as _;
    for (index,&p) in ps.iter().enumerate(){
        let field=PrimeField::new(p);
        let residue=if index==bound.lanes{replay.play(field,reverse_id)}else{plan.play(field,branch)};
        let d=crt_limb_mod(&divisor,p);
        assert_ne!(d,0);
        let normalized=field.mul(residue,field.pow(d,p-2));
        assert_eq!(field.mul(normalized,d),residue);
        let line=format!("CIPC256_LANE|branch={branch}|index={index}|prime={p}|raw={residue}|reduced={normalized}|witness={}\n",index==bound.lanes);
        print!("{line}");receipt.push_str(&line);
        lanes.push((p,normalized));raw.push((p,residue));
    }
    let witness=lanes.pop().unwrap();
    let x=reconstruct256(&lanes,bound.quotient,witness).expect("complete bounded CRT with witness");
    let mut restored=x.clone();
    for (&p,&e) in CIPC256_FACTORS.iter().zip(&bound.exponents){
        for _ in 0..e{multiply_small(&mut restored,p);}
    }
    assert!(in_bound256(&restored,bound.upper));
    assert!(raw.iter().all(|&(p,r)|crt_limb_mod(&restored,p)==r));
    assert_ne!(restored,[0]);
    writeln!(&mut receipt,"CIPC256_BRANCH|id={branch}|source={source}|ledger={CIPC256_LEDGER}|lanes={}|witness_prime={}|upper_exp={}|quotient_exp={}|divisor_bits={}|quotient_bits={}|count_bits={}|divisor_hex={}|quotient_hex={}|count_hex={}|status=EXACT_BRANCH",
        bound.lanes,witness.0,bound.upper,bound.quotient,word_bits(&divisor),word_bits(&x),word_bits(&restored),hex256(&divisor),hex256(&x),hex256(&restored)).unwrap();
    if let Ok(path)=std::env::var("CIPC256_OUTPUT"){std::fs::write(path,&receipt).unwrap();}
    print!("{}",receipt.lines().last().unwrap());
    println!();
    println!("CIPC256_RECEIPT|branch={branch}|sha256={}|global_weighted=HOLD|status=PASS",hash_bytes(receipt.as_bytes()));
}

// CIPC254: a fixed prime and fixed compiled plan determine each intermediate
// message as a function of only the cut variables in its dependency cone.
// The cache key retains the complete relevant cut assignment, not a hash.
fn dependencies254(plan:&PrimePlan)->Vec<usize>{
    let mut masks=vec![0usize;plan.slots];
    for (i,input) in plan.inputs.iter().enumerate(){
        let union=input.factors.iter().fold(0u64,|a,f|a|f.scope);
        for (k,&v) in plan.cut.iter().enumerate(){
            if union&(1u64<<v)!=0{masks[i]|=1usize<<k;}
        }
    }
    for step in &plan.steps{
        masks[step.output]=step.ops.iter().fold(0,|s,op|s|masks[op.input]);
    }
    masks
}
fn cache_selection254(plan:&PrimePlan,masks:&[usize],budget:u64)->(Vec<bool>,u64,u64,u64){
    let branches=1u64<<plan.cut.len();
    let mut candidates=Vec::new();
    let mut baseline=0u64;
    for (i,step) in plan.steps.iter().enumerate(){
        let unique=1u64<<masks[step.output].count_ones();
        let cells=unique*step.size as u64;
        let work=2*step.size as u64*step.ops.len() as u64;
        baseline+=branches*work;
        let savings=(branches-unique)*work;
        if savings>0&&cells<=budget{candidates.push((i,cells,savings));}
    }
    candidates.sort_by_key(|&(i,_,s)|(std::cmp::Reverse(s),i));
    let mut selected=vec![false;plan.steps.len()];
    let(mut used,mut saved)=(0u64,0u64);
    for (i,cells,savings) in candidates{
        if cells<=budget-used{
            selected[i]=true;used+=cells;saved+=savings;
        }
    }
    (selected,used,baseline,saved)
}
#[derive(Default)]
struct ReuseWork254{
    hits:u64,misses:u64,products:u64,copied_cells:u64,retained_cells:u64,
}
struct Reuse254<'a>{
    plan:&'a PrimePlan,
    field:PrimeField,
    masks:Vec<usize>,
    selected:Vec<bool>,
    cache:Vec<BTreeMap<usize,Vec<u32>>>,
    work:ReuseWork254,
}
impl<'a> Reuse254<'a>{
    fn new(plan:&'a PrimePlan,field:PrimeField,budget:u64)->Self{
        let masks=dependencies254(plan);
        let (selected,_,_,_)=cache_selection254(plan,&masks,budget);
        Self{plan,field,masks,selected,cache:(0..plan.steps.len()).map(|_|BTreeMap::new()).collect(),work:ReuseWork254::default()}
    }
    fn play(&mut self,branch:usize)->u32{
        let plan=self.plan;
        let field=self.field;
        assert!(branch<1usize<<plan.cut.len());
        let assignment=cut_assignment244(&plan.cut,branch);
        let mut values:Vec<Option<Vec<u32>>>=vec![None;plan.slots];
        for (i,g) in plan.inputs.iter().enumerate(){
            let mut row=vec![1;1usize<<g.scope.count_ones()];
            for f in &g.factors{
                let fixed=scope_ids(f.scope).into_iter().enumerate().fold(0usize,|s,(k,v)|{
                    if f.scope&!g.scope&assignment&(1u64<<v)!=0{s|(1usize<<k)}else{s}
                });
                for (a,index) in row.iter_mut().zip(mod11_indices(&mod11_projection(g.scope,f.scope))){
                    *a=field.mul(*a,f.values[fixed|index]%field.p);
                }
            }
            values[i]=Some(row);
        }
        for (i,step) in plan.steps.iter().enumerate(){
            let key=branch&self.masks[step.output];
            if self.selected[i]{
                if let Some(table)=self.cache[i].get(&key){
                    for op in &step.ops{assert!(values[op.input].take().is_some());}
                    values[step.output]=Some(table.clone());
                    self.work.hits+=1;self.work.copied_cells+=table.len() as u64;
                    continue;
                }
                self.work.misses+=1;
            }
            let mut zero=vec![1;step.size];
            let mut one=vec![1;step.size];
            for op in &step.ops{
                let table=values[op.input].take().unwrap();
                let mask=op.lo.len()-1;
                let shift=op.lo.len().trailing_zeros();
                for (j,(a,b)) in zero.iter_mut().zip(one.iter_mut()).enumerate(){
                    let index=op.lo[j&mask]|op.hi[j>>shift];
                    *a=field.mul(*a,table[index]);
                    *b=field.mul(*b,table[index|op.offset]);
                }
            }
            self.work.products+=2*step.size as u64*step.ops.len() as u64;
            for (a,b) in zero.iter_mut().zip(one){*a=field.add(*a,b);}
            if self.selected[i]{
                assert!(self.cache[i].insert(key,zero.clone()).is_none());
                self.work.retained_cells+=zero.len() as u64;
                self.work.copied_cells+=zero.len() as u64;
            }
            values[step.output]=Some(zero);
        }
        plan.final_slots.iter().fold(1,|a,&i|field.mul(a,values[i].as_ref().unwrap()[0]))
    }
}
#[test]
fn cipc254_dependency_controls(){
    let mut checks=0;
    let mut hits=0;
    for seed in 0..32u32{
        let base:Vec<_>=[5u64,10,20,40,48,3].into_iter().enumerate().map(|(i,scope)|BoundFactor{
            scope,values:(0..4).map(|j|1+(seed*17+i as u32*11+j*7+j*j*seed)%31).collect()
        }).collect();
        let plan=PrimePlan::compile(base,&[1,0],&[2,3,4,5]);
        for p in [17,65521]{
            let field=PrimeField::new(p);
            let (_,cells,baseline,saved)=cache_selection254(&plan,&dependencies254(&plan),1024);
            let mut reuse=Reuse254::new(&plan,field,1024);
            for branch in 0..4{
                assert_eq!(reuse.play(branch),plan.play(field,branch));
                checks+=1;
            }
            assert!(reuse.work.retained_cells<=cells);
            assert_eq!(reuse.work.products,baseline-saved);
            hits+=reuse.work.hits;
        }
    }
    assert_eq!(checks,256);
    assert!(hits>0);
    println!("CIPC254_CONTROL|comparisons={checks}|hits={hits}|status=PASS");
}
#[test]
fn cipc254_weighted_source_reuse(){
    if std::env::var("CIPC254_RUN").as_deref()!=Ok("1"){return;}
    let (base,_,_,source)=source244().expect("authenticated source required");
    assert_eq!(source,"4f7fdab43cffd7a7c027d83dd2e782fdf3565bc15f69bd0a551455207a41bb72");
    let plan=PrimePlan::compile(base,&CRT_CUT,&CRT_ORDER);
    let masks=dependencies254(&plan);
    let budget=4_194_304u64;
    let (selected,cells,baseline,saved)=cache_selection254(&plan,&masks,budget);
    let mut receipt=String::new();
    use std::fmt::Write as _;
    for (i,step) in plan.steps.iter().enumerate(){
        writeln!(&mut receipt,"CIPC254_STEP|step={i}|cut_mask={:04x}|unique_keys={}|cells={}|operands={}|cached={}",masks[step.output],1u64<<masks[step.output].count_ones(),step.size,step.ops.len(),selected[i]).unwrap();
    }
    print!("{receipt}");
    let field=PrimeField::new(2_147_483_647);
    let mut reuse=Reuse254::new(&plan,field,budget);
    let sample=[0,1,2,3,4,5,6,7];
    for branch in sample{
        assert_eq!(reuse.play(branch),plan.play(field,branch));
    }
    let sample_baseline=2*plan.operand_cells*sample.len() as u64;
    assert!(reuse.work.products<=sample_baseline);
    assert!(reuse.work.retained_cells<=cells);
    println!("CIPC254_SOURCE|source={source}|branches=32768|steps={}|selected={}|cache_cells_bound={cells}|baseline_products={baseline}|projected_saved_products={saved}|sample=8|sample_baseline_products={sample_baseline}|sample_products={}|sample_hits={}|copied_cells={}|retained_cells={}|sha256={}|status=PASS",
        plan.steps.len(),selected.iter().filter(|&&s|s).count(),reuse.work.products,reuse.work.hits,reuse.work.copied_cells,reuse.work.retained_cells,hash_bytes(receipt.as_bytes()));
}


// CIPC255: evaluate contraction orders without materializing tensors.
// The score mirrors PrimePlan's grouped input scopes and CIPC254 masks.
// Only complete permutations of the residual variables are admissible.
#[derive(Clone,Debug,PartialEq,Eq)]
struct PlanScore255{
    width:u32,products:u64,saved:u64,cache_cells:u64,output_cells:u64,
}
impl PlanScore255{
    fn cost(&self)->(u64,u64,u32,u64){
        (self.products-self.saved,self.output_cells,self.width,self.cache_cells)
    }
}
fn plan_score255(base:&[BoundFactor],cut:&[usize],order:&[usize],budget:u64)->Option<PlanScore255>{
    let mut fixed=0u64;
    for &v in cut{
        if v>=48||fixed&(1u64<<v)!=0{return None;}
        fixed|=1u64<<v;
    }
    let mut active=BTreeMap::<u64,usize>::new();
    let mut universe=0u64;
    for f in base{
        universe|=f.scope;
        let mut mask=0usize;
        for (i,&v) in cut.iter().enumerate(){
            if f.scope&(1u64<<v)!=0{mask|=1usize<<i;}
        }
        *active.entry(f.scope&!fixed).or_default()|=mask;
    }
    let mut seen=fixed;
    let branches=1u64<<cut.len();
    let mut messages:Vec<_>=active.into_iter().collect();
    let mut score=PlanScore255{width:0,products:0,saved:0,cache_cells:0,output_cells:0};
    let mut choices=Vec::new();
    for (i,&v) in order.iter().enumerate(){
        if v>=48||seen&(1u64<<v)!=0{return None;}
        let bit=1u64<<v;seen|=bit;
        let (bucket,rest):(Vec<_>,Vec<_>)=messages.into_iter().partition(|&(s,_)|s&bit!=0);
        let scope=bucket.iter().fold(0u64,|a,(s,_)|a|s)&!bit;
        let mask=bucket.iter().fold(0usize,|a,(_,m)|a|m);
        let width=scope.count_ones();
        if width>20{return None;}
        let size=1u64<<width;
        let work=2*size*bucket.len() as u64;
        let unique=1u64<<mask.count_ones();
        let cells=unique*size;
        let saved=(branches-unique)*work;
        score.width=score.width.max(width);
        score.products+=branches*work;
        score.output_cells+=size;
        if saved>0&&cells<=budget{choices.push((i,cells,saved));}
        messages=rest;messages.push((scope,mask));
    }
    if universe&!seen!=0||messages.iter().any(|&(s,_)|s!=0){return None;}
    choices.sort_by_key(|&(i,_,saved)|(std::cmp::Reverse(saved),i));
    for (_,cells,saved) in choices{
        if cells<=budget-score.cache_cells{score.cache_cells+=cells;score.saved+=saved;}
    }
    Some(score)
}
fn optimize255(base:&[BoundFactor],cut:&[usize],initial:&[usize],budget:u64,rounds:usize)
    ->(Vec<usize>,PlanScore255,usize,usize){
    let mut best=initial.to_vec();
    let mut score=plan_score255(base,cut,&best,budget).unwrap();
    let mut valid=0;let mut improvements=0;
    let mut state=0x7e49_81c5_291a_5e3bu64;
    for k in 0..rounds{
        let mut trial=best.clone();
        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let i=(state>>32) as usize%trial.len();
        state=state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let j=(state>>32) as usize%trial.len();
        if k%3==0{let v=trial.remove(i);trial.insert(j,v);}else{trial.swap(i,j);}
        if let Some(next)=plan_score255(base,cut,&trial,budget){
            valid+=1;
            if next.cost()<score.cost(){best=trial;score=next;improvements+=1;}
        }
    }
    (best,score,valid,improvements)
}
fn check_plan_score255(plan:&PrimePlan,budget:u64,score:&PlanScore255){
    let (_,cells,baseline,saved)=cache_selection254(plan,&dependencies254(plan),budget);
    assert_eq!((plan.width,baseline,saved,cells,plan.work),
        (score.width,score.products,score.saved,score.cache_cells,score.output_cells));
}
#[test]
fn cipc255_order_controls(){
    let mut checks=0;
    for seed in 0..32u32{
        let base:Vec<_>=[3u64,5,6,12,24,48,33,10].into_iter().enumerate().map(|(i,scope)|BoundFactor{
            scope,values:(0..4).map(|j|1+(seed*17+i as u32*11+j*7+j*j*seed)%31).collect()
        }).collect();
        let cut=[1,0];let initial=[2,3,4,5];let budget=1024;
        assert!(plan_score255(&base,&cut,&[2,2,4,5],budget).is_none());
        assert!(plan_score255(&base,&cut,&[2,3,4],budget).is_none());
        let baseline=plan_score255(&base,&cut,&initial,budget).unwrap();
        let (order,score,_,_)=optimize255(&base,&cut,&initial,budget,64);
        assert!(score.cost()<=baseline.cost());
        let plan=PrimePlan::compile(base.clone(),&cut,&order);
        check_plan_score255(&plan,budget,&score);
        let old=PrimePlan::compile(base,&cut,&initial);
        for p in [17,65521]{
            let field=PrimeField::new(p);
            for branch in 0..4{
                assert_eq!(plan.play(field,branch),old.play(field,branch));
                checks+=1;
            }
        }
    }
    assert_eq!(checks,256);
    println!("CIPC255_CONTROL|comparisons={checks}|invalid_orders=64|status=PASS");
}
#[test]
fn cipc255_source_order_competition(){
    if std::env::var("CIPC255_RUN").as_deref()!=Ok("1"){return;}
    let (base,_,_,source)=source244().expect("authenticated source required");
    assert_eq!(source,"4f7fdab43cffd7a7c027d83dd2e782fdf3565bc15f69bd0a551455207a41bb72");
    let budget=4_194_304;
    let baseline=plan_score255(&base,&CRT_CUT,&CRT_ORDER,budget).unwrap();
    let (order,score,valid,improvements)=optimize255(&base,&CRT_CUT,&CRT_ORDER,budget,512);
    assert!(score.cost()<=baseline.cost());
    let old=PrimePlan::compile(base.clone(),&CRT_CUT,&CRT_ORDER);
    check_plan_score255(&old,budget,&baseline);
    let new=PrimePlan::compile(base,&CRT_CUT,&order);
    check_plan_score255(&new,budget,&score);
    let mut comparisons=0;
    for p in [65521,2_147_483_647]{
        let field=PrimeField::new(p);
        for branch in [0,1,16384,32767]{
            assert_eq!(new.play(field,branch),old.play(field,branch));
            comparisons+=1;
        }
    }
    let sequence=order.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
    println!("CIPC255_SOURCE|source={source}|trials=512|valid={valid}|improvements={improvements}|baseline_width={}|selected_width={}|baseline_products={}|selected_products={}|baseline_after_cache={}|selected_after_cache={}|cache_cells={}|comparisons={comparisons}|order={sequence}|status=PASS",
        baseline.width,score.width,baseline.products,score.products,baseline.products-baseline.saved,score.products-score.saved,score.cache_cells);
}


// CIPC257: native inheritance of the already computed first-prime branch
// residues. Authenticate the canonical byte stream, not merely its sum.
const PRIME0_257:u32=2_147_483_647;
const LEDGER257:&str="bc61310940b3d77f978a04f60554da51d1c4f232939469a32ca87a68506e69c6";
fn parse_residue257(line:&str)->Option<(usize,u32)>{
    let mut f=line.split('|');
    if f.next()? != "CIPC246_SLICE"{return None;}
    let id=f.next()?.strip_prefix("id=")?.parse::<usize>().ok()?;
    let r=f.next()?.strip_prefix("residue=")?.parse::<u32>().ok()?;
    if f.next().is_some()||r>=PRIME0_257{return None;}
    Some((id,r))
}
fn canonical257(text:&str,n:usize,digest:&str,expected:u32)->Option<Vec<u32>>{
    if hash_bytes(text.as_bytes())!=digest||!text.ends_with('\n'){return None;}
    let mut values=Vec::with_capacity(n);
    for (i,line) in text.lines().enumerate(){
        let (id,r)=parse_residue257(line)?;
        if id!=i||line!=format!("CIPC246_SLICE|id={id}|residue={r}"){return None;}
        values.push(r);
    }
    let sum=values.iter().map(|&r|u64::from(r)).sum::<u64>()%u64::from(PRIME0_257);
    if values.len()!=n||sum!=u64::from(expected){return None;}
    Some(values)
}
#[test]
fn cipc257_import_controls(){
    let valid="CIPC246_SLICE|id=0|residue=9\nCIPC246_SLICE|id=1|residue=13\n";
    let digest=hash_bytes(valid.as_bytes());
    assert_eq!(canonical257(valid,2,&digest,22),Some(vec![9,13]));
    for bad in [valid.replace("id=1","id=0"),valid.replace("residue=13","residue=2147483647"),
        valid.replace("id=1","id=2"),valid.replace("id=1","id=01"),valid.trim_end().to_owned(),
        valid.replace("residue=9","residue=8")]{
        let h=hash_bytes(bad.as_bytes());
        assert!(canonical257(&bad,2,&h,22).is_none());
    }
    assert!(canonical257(valid,2,&"0".repeat(64),22).is_none());
    println!("CIPC257_CONTROL|negative=7|status=PASS");
}
#[test]
fn cipc257_native_archive_import(){
    let Ok(dir)=std::env::var("CIPC257_SHARDS") else{return;};
    let mut values=vec![None;32768];
    for shard in 0..32{
        let text=std::fs::read_to_string(Path::new(&dir).join(format!("shard-{shard}.hbp"))).unwrap();
        let mut n=0;
        for line in text.lines().filter(|l|l.starts_with("CIPC246_SLICE|")){
            let (id,r)=parse_residue257(line).unwrap();
            assert_eq!(id,shard+32*n);
            assert!(values[id].replace(r).is_none());
            n+=1;
        }
        assert_eq!(n,1024);
    }
    let mut canonical=String::new();
    use std::fmt::Write as _;
    for (id,r) in values.into_iter().enumerate(){
        writeln!(&mut canonical,"CIPC246_SLICE|id={id}|residue={}",r.unwrap()).unwrap();
    }
    assert_eq!(canonical.len(),1_348_199);
    let raw=canonical257(&canonical,32768,LEDGER257,508857695).expect("accepted canonical branch ledger");
    assert_eq!(raw.len(),32768);
    std::fs::write(std::env::var("CIPC257_OUTPUT").unwrap(),canonical).unwrap();
    println!("CIPC257_IMPORT|source={CIPC256_SOURCE}|prime={PRIME0_257}|branches=32768|shards=32|sum=508857695|sha256={LEDGER257}|new_contractions=0|status=PASS");
}

// CIPC258: eight new complete branches per batch, prime-major scheduling
// permits reuse across branches. The original plan on reversed cut order
// remains the extra-prime witness. Existing four exact branches are excluded.
const ORDER258:[usize;33]=[8,23,0,42,3,9,1,43,34,46,40,13,31,10,15,16,26,27,20,11,29,18,12,22,33,24,14,35,39,38,36,37,19];
struct Recovery258{
    id:usize,bound:BranchBound256,divisor:Vec<u32>,lanes:Vec<(u32,u32)>,raw:Vec<(u32,u32)>,
}
#[test]
fn cipc258_inherited_batch(){
    let Ok(group)=std::env::var("CIPC258_GROUP") else{return;};
    let group=group.parse::<usize>().unwrap();
    assert!(group<4);
    let ledger=std::fs::read_to_string(std::env::var("CIPC257_INPUT").unwrap()).unwrap();
    let inherited=canonical257(&ledger,32768,LEDGER257,508857695).unwrap();
    let bounds=std::fs::read_to_string(std::env::var("CIPC256_LEDGER_INPUT").unwrap()).unwrap();
    let (base,_,_,source)=source244().expect("authenticated original weighted source");
    assert_eq!(source,CIPC256_SOURCE);
    let plan=PrimePlan::compile(base.clone(),&CRT_CUT,&ORDER258);
    let score=plan_score255(&base,&CRT_CUT,&ORDER258,4_194_304).unwrap();
    check_plan_score255(&plan,4_194_304,&score);
    assert_eq!(score.products-score.saved,3_441_789_960_192);
    let mut reversed=CRT_CUT;reversed.reverse();
    let witness_plan=PrimePlan::compile(base,&reversed,&CRT_ORDER);
    let mut states=Vec::new();
    for id in 2+group*8..10+group*8{
        let bound=read_bound256(&bounds,id).unwrap();
        let divisor=divisor256(&bound.exponents);
        assert!(word_bits(&divisor)>bound.floor);
        states.push(Recovery258{id,bound,divisor,lanes:Vec::new(),raw:Vec::new()});
    }
    let maximum=states.iter().map(|s|s.bound.lanes).max().unwrap();
    let primes=large_primes256(maximum+1);
    assert_eq!(primes[0],PRIME0_257);
    let output=std::env::var("CIPC258_OUTPUT").unwrap();
    std::fs::create_dir_all(&output).unwrap();
    let mut new_lanes=0usize;let mut witness_lanes=0usize;
    let mut products=0u64;let mut hits=0u64;let mut copies=0u64;
    use std::fmt::Write as _;
    for (index,&p) in primes.iter().enumerate(){
        let field=PrimeField::new(p);
        let mut cache=Reuse254::new(&plan,field,4_194_304);
        let mut receipt=String::new();
        for s in &mut states{
            if index>s.bound.lanes{continue;}
            let witness=index==s.bound.lanes;
            let raw=if index==0{inherited[s.id]}else if witness{
                let rev=s.id.reverse_bits()>>(usize::BITS-15);
                assert_eq!(cut_assignment244(&CRT_CUT,s.id),cut_assignment244(&reversed,rev));
                witness_lanes+=1;
                witness_plan.play(field,rev)
            }else{new_lanes+=1;cache.play(s.id)};
            let d=crt_limb_mod(&s.divisor,p);
            assert_ne!(d,0);
            let r=field.mul(raw,field.pow(d,p-2));
            assert_eq!(field.mul(r,d),raw);
            s.lanes.push((p,r));s.raw.push((p,raw));
            writeln!(&mut receipt,"CIPC258_LANE|branch={}|index={index}|prime={p}|raw={raw}|reduced={r}|inherited={}|witness={witness}",s.id,index==0).unwrap();
        }
        products+=cache.work.products;hits+=cache.work.hits;copies+=cache.work.copied_cells;
        assert!(cache.work.retained_cells<=4_194_304);
        let digest=hash_bytes(receipt.as_bytes());
        std::fs::write(Path::new(&output).join(format!("prime-{index:02}.hbp")),&receipt).unwrap();
        println!("CIPC258_PRIME|group={group}|index={index}|prime={p}|sha256={digest}|status=PASS");
    }
    let mut complete=String::new();
    for s in &mut states{
        assert_eq!(s.lanes.len(),s.bound.lanes+1);
        let witness=s.lanes.pop().unwrap();
        let q=reconstruct256(&s.lanes,s.bound.quotient,witness).expect("exact adaptive CRT");
        let mut count=q.clone();
        for (&p,&e) in CIPC256_FACTORS.iter().zip(&s.bound.exponents){
            for _ in 0..e{multiply_small(&mut count,p);}
        }
        assert!(in_bound256(&count,s.bound.upper));
        assert!(s.raw.iter().all(|&(p,r)|crt_limb_mod(&count,p)==r));
        assert_ne!(count,[0]);
        writeln!(&mut complete,"CIPC258_BRANCH|id={}|lanes={}|witness_prime={}|upper_exp={}|quotient_exp={}|count_bits={}|divisor_hex={}|quotient_hex={}|count_hex={}|status=EXACT_BRANCH",s.id,s.bound.lanes,witness.0,s.bound.upper,s.bound.quotient,word_bits(&count),hex256(&s.divisor),hex256(&q),hex256(&count)).unwrap();
    }
    assert_eq!(witness_lanes,8);
    assert_eq!(new_lanes+8,states.iter().map(|s|s.bound.lanes).sum::<usize>());
    std::fs::write(Path::new(&output).join("EXACT_BRANCHES.hbp"),&complete).unwrap();
    println!("CIPC258_BATCH|group={group}|branches=8|inherited=8|new_lanes={new_lanes}|witness={witness_lanes}|products={products}|hits={hits}|copied_cells={copies}|sha256={}|global_weighted=HOLD|status=PASS",hash_bytes(complete.as_bytes()));
}
