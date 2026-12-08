// CIPC96: HEB-C HTTP/0 matrix rooms, integer-only, no dense allocation.
// HTTP/0 here is the project's local backend convention using HTTP/1.1 framing.
#![forbid(unsafe_code)]
#[path = "../../../native/src/sha256.rs"]
mod sha256;
use sha256::hash_bytes;
use std::{fs,io::{BufRead,BufReader,Read,Write},net::{TcpListener,TcpStream},path::Path,process::{Command,Stdio},time::Instant};
const CELLS:u64=27;
#[derive(Clone)]
struct Nat(Vec<u32>);
impl Nat{
    fn one()->Self{Self(vec![1])}
    fn zero()->Self{Self(Vec::new())}
    fn mul_small(&mut self,b:u32){
        if b==0{self.0.clear();return;}
        let mut carry=0u64;
        for x in &mut self.0{let z=u64::from(*x)*u64::from(b)+carry;*x=z as u32;carry=z>>32;}
        if carry!=0{self.0.push(carry as u32);}
    }
    fn add(&mut self,b:&Self){
        self.0.resize(self.0.len().max(b.0.len()),0);
        let mut carry=0u64;
        for (i,x) in self.0.iter_mut().enumerate(){let z=u64::from(*x)+u64::from(*b.0.get(i).unwrap_or(&0))+carry;*x=z as u32;carry=z>>32;}
        if carry!=0{self.0.push(carry as u32);}
    }
    fn hex(&self)->String{
        use std::fmt::Write as _;
        let mut out=String::new();let mut xs=self.0.iter().rev();
        if let Some(x)=xs.next(){write!(&mut out,"{x:x}").unwrap();for x in xs{write!(&mut out,"{x:08x}").unwrap();}}else{out.push('0');}
        out
    }
}
struct Factor{axes:Vec<usize>,table:Vec<u32>}
struct Matrix{source:String,sha:String,k:usize,s:usize,factors:Vec<Factor>,bytes:usize}
impl Matrix{
    fn load(path:&Path)->Self{
        let raw=fs::read(path).unwrap();let sha=hash_bytes(&raw);let text=std::str::from_utf8(&raw).unwrap();
        let mut words=text.split_whitespace();assert_eq!(words.next(),Some("HEBCVM1"));
        let source=words.next().unwrap().to_string();assert_eq!(source.len(),64);assert!(source.bytes().all(|x|x.is_ascii_hexdigit()));
        let k:usize=words.next().unwrap().parse().unwrap();let s:usize=words.next().unwrap().parse().unwrap();
        let m:usize=words.next().unwrap().parse().unwrap();assert!(k<=14&&s<=56&&k+s<=56&&m<=2000);
        let mut factors=Vec::new();
        for _ in 0..m{
            let a:usize=words.next().unwrap().parse().unwrap();assert!(a<=2);
            let axes:Vec<usize>=(0..a).map(|_|words.next().unwrap().parse().unwrap()).collect();
            assert!(axes.iter().all(|&v|v<k+s));assert!(a<2||axes[0]!=axes[1]);
            // A bucket history contains only factors touching its latent set.
            assert!(a==0||axes.iter().any(|&v|v<k));
            let table:Vec<u32>=(0..1<<a).map(|_|words.next().unwrap().parse().unwrap()).collect();
            assert!(table.iter().all(|&v|v<=256));
            factors.push(Factor{axes,table});
        }
        assert!(words.next().is_none());Self{source,sha,k,s,factors,bytes:raw.len()}
    }
    fn extent(&self)->u64{1u64<<self.s}
    fn value(&self,a:u64)->Nat{
        assert!(a<self.extent());
        let base=a<<self.k;let mut sum=Nat::zero();
        for z in 0..1u64<<self.k{
            let w=base|z;let mut product=Nat::one();
            for f in &self.factors{
                let i=f.axes.iter().enumerate().fold(0usize,|x,(j,&v)|x|(((w>>v)&1)as usize)<<j);
                product.mul_small(f.table[i]);if product.0.is_empty(){break;}
            }
            sum.add(&product);
        }sum
    }
    fn room(&self,r:u64)->Option<String>{
        let start=r.checked_mul(CELLS)?;if start>=self.extent(){return None;}
        use std::fmt::Write as _;
        let mut out=String::new();
        for a in start..(start+CELLS).min(self.extent()){
            writeln!(&mut out,"CELL|index={a}|value={}|json=0",self.value(a).hex()).unwrap();
        }Some(out)
    }
}
fn serve(path:&Path){
    let m=Matrix::load(path);let l=TcpListener::bind(("127.0.0.1",0)).unwrap();
    println!("READY|port={}|sha={}",l.local_addr().unwrap().port(),m.sha);std::io::stdout().flush().unwrap();
    for stream in l.incoming(){
        let mut s=stream.unwrap();let mut line=String::new();let mut rd=BufReader::new(&mut s);
        rd.read_line(&mut line).unwrap();
        let route=line.strip_prefix("GET ").and_then(|x|x.strip_suffix(" HTTP/1.1\r\n")).unwrap_or("").to_string();
        for _ in 0..16{line.clear();rd.read_line(&mut line).unwrap();if line=="\r\n"||line.is_empty(){break;}}
        drop(rd);
        let prefix=format!("/matrix/{}/",m.sha);
        let stop=route==format!("/stop/{}",m.sha);
        let body=if stop{Some("STOP|json=0\n".to_string())}else{route.strip_prefix(&prefix).and_then(|x|x.parse::<u64>().ok()).and_then(|r|m.room(r))};
        let (status,b)=match body{Some(b)=>("200 OK",b),None=>("422 Unprocessable Content","REJECT|json=0\n".to_string())};
        write!(s,"HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}",b.len()).unwrap();s.flush().unwrap();
        if stop{break;}
    }
}
fn request(port:u16,route:&str)->(bool,Vec<u8>){
    let mut s=TcpStream::connect(("127.0.0.1",port)).unwrap();
    write!(s,"GET {route} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").unwrap();
    let mut rd=BufReader::new(s);let mut line=String::new();rd.read_line(&mut line).unwrap();
    let ok=line=="HTTP/1.1 200 OK\r\n";assert!(ok||line=="HTTP/1.1 422 Unprocessable Content\r\n");
    let mut n=None;
    loop{line.clear();assert!(rd.read_line(&mut line).unwrap()>0);if line=="\r\n"{break;}
        if let Some(x)=line.strip_prefix("Content-Length: "){assert!(n.is_none());n=Some(x.trim().parse::<usize>().unwrap());}}
    let len=n.unwrap();assert!(len<=65536);
    let mut out=vec![0;len];rd.read_exact(&mut out).unwrap();let mut extra=Vec::new();rd.read_to_end(&mut extra).unwrap();assert!(extra.is_empty());(ok,out)
}
fn audit(path:&Path,queries:&Path,out:&Path){
    let m=Matrix::load(path);fs::create_dir_all(out).unwrap();
    let mut child=Command::new(std::env::current_exe().unwrap()).arg("serve").arg(path).stdout(Stdio::piped()).spawn().unwrap();
    let mut ready=String::new();BufReader::new(child.stdout.take().unwrap()).read_line(&mut ready).unwrap();
    let port=ready.strip_prefix("READY|port=").unwrap().split('|').next().unwrap().parse::<u16>().unwrap();
    assert!(ready.trim_end().ends_with(&m.sha));
    let mut hbp=String::from("HBPHEADER|schema=pnp.hebc.virtual.matrix.v1|seal=HBI-HBP-SHA-SH-HASH|json=0\n");
    let mut hbi=String::from("HBIHEADER|for=matrix.hbp|json=0\n");
    let mut prev=hash_bytes(b"CIPC96 virtual matrix genesis");
    let mut count=0u64;let mut traffic=0usize;let t=Instant::now();
    for row in fs::read_to_string(queries).unwrap().lines(){
        let mut a=row.split_whitespace();let r:u64=a.next().unwrap().parse().unwrap();let expected=a.next().unwrap();assert!(a.next().is_none());
        let route=format!("/matrix/{}/{r}",m.sha);
        let (ok,body)=request(port,&route);assert!(ok);let sha=hash_bytes(&body);assert_eq!(sha,expected);
        let cells=CELLS.min(m.extent()-r*CELLS);count+=cells;traffic+=body.len();
        let payload=format!("MATRIXROOM|source_sha={}|descriptor_sha={}|room={r}|cells={cells}|body_sha={sha}|sh={}",m.source,m.sha,&sha[..16]);
        let receipt=hash_bytes(payload.as_bytes());let chain=hash_bytes(format!("{prev}|{receipt}").as_bytes());
        let line=format!("{payload}|receipt_sha={receipt}|prev_hash={prev}|hash={chain}|json=0\n");
        let offset=hbp.len();let len=line.len();let line_sha=hash_bytes(line.as_bytes());
        use std::fmt::Write as _;
        writeln!(&mut hbi,"HBI|room={r}|offset={offset}|len={len}|hbp_sha={line_sha}|hash={chain}|json=0").unwrap();
        hbp.push_str(&line);prev=chain;
    }
    let elapsed=t.elapsed().as_nanos();
    assert!(!request(port,&format!("/matrix/{}/{}",m.sha,m.extent().div_ceil(CELLS))).0);
    assert!(!request(port,&format!("/matrix/{}/0","0".repeat(64))).0);
    assert!(request(port,&format!("/stop/{}",m.sha)).0);assert!(child.wait().unwrap().success());
    fs::write(out.join("matrix.hbp"),&hbp).unwrap();fs::write(out.join("matrix.hbi"),&hbi).unwrap();
    let roots=format!("ANCHOR|source_sha={}|descriptor_sha={}|hbp_sha={}|hbi_sha={}|hash={prev}|json=0",m.source,m.sha,hash_bytes(hbp.as_bytes()),hash_bytes(hbi.as_bytes()));
    fs::write(out.join("matrix.anchor"),format!("{roots}|anchor_sha={}\n",hash_bytes(roots.as_bytes()))).unwrap();
    println!("CIPC96_MATRIX|descriptor_sha={}|virtual_entries={}|latent={}|factors={}|descriptor_bytes={}|dense_residue_bytes={}|dense_allocated_entries=0|probed_entries={count}|body_bytes={traffic}|query_ns={elapsed}|negative_controls=2|status=PASS|json=0",m.sha,m.extent(),m.k,m.factors.len(),m.bytes,u128::from(m.extent())*8);
}
fn main(){
    let a:Vec<_>=std::env::args().collect();match a[1].as_str(){"serve"=>{assert_eq!(a.len(),3);serve(Path::new(&a[2]));},"audit"=>{assert_eq!(a.len(),5);audit(Path::new(&a[2]),Path::new(&a[3]),Path::new(&a[4]));},_=>panic!("serve DESCRIPTOR or audit DESCRIPTOR QUERIES OUT")}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn large_integer(){let mut a=Nat::one();for _ in 0..100{a.mul_small(2);}assert_eq!(a.hex(),"10000000000000000000000000");let b=a.clone();a.add(&b);assert_eq!(a.hex(),"20000000000000000000000000");a.mul_small(0);assert_eq!(a.hex(),"0");}
}
