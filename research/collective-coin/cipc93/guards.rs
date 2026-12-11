#![forbid(unsafe_code)]
// Finite negative-example guard acquisition, not a neural GNN trainer.
// Source-linked examples inspire these independently enumerable abstractions.
#[derive(Clone,Copy)]
struct Sample{mask:u8,valid:bool}
fn learn(s:&[Sample],n:usize)->u8{
    (0..1u8<<n).filter(|&m|s.iter().all(|x|x.mask&m!=m||x.valid))
        .max_by_key(|&m|(s.iter().filter(|x|x.mask&m==m).count(),std::cmp::Reverse(m.count_ones()),std::cmp::Reverse(m))).unwrap()
}
fn push(v:&mut Vec<Sample>,features:&[bool],valid:bool){
    let mask=features.iter().enumerate().fold(0,|m,(i,&x)|m|(u8::from(x)<<i));v.push(Sample{mask,valid});
}
fn spectrum(n:i32)->Vec<Sample>{
    let mut s=Vec::new();
    for a in -n..=n{for b in -n..=n{for c in -n..=n{
        let max=a.max(b).max(c);let has_zero=a==0||b==0||c==0;
        push(&mut s,&[max<=0,a<=0,b<=0,c<=0],has_zero==(max==0));
    }}}s
}
fn bias(n:i32)->Vec<Sample>{
    let mut s=Vec::new();
    for b in 0..=n{for cap in 0..=3*n{for t in 0..=cap{for l in 1..=4{
        // lambda=l/4. Multiply recurrence by 8, no division or rounding.
        let next=(8-l)*t+2*l*b;
        push(&mut s,&[cap>=2*b,cap>=b,b==0],next<=8*cap);
    }}}}s
}
fn nonzero(n:i32)->Vec<Sample>{
    let mut s=Vec::new();
    for a in 0..n{for b in 0..n{for e in 1..=4{
        // p is prime, positive exponent: a^e nonzero iff a nonzero.
        let p=n;let x=(0..e).fold(1,|r,_|r*a%p);let y=(0..e).fold(1,|r,_|r*b%p);
        push(&mut s,&[a!=0&&b!=0,a!=0,b!=0],x!=0&&y!=0);
    }}}s
}
fn cdf(n:i32)->Vec<Sample>{
    let mut s=Vec::new();
    for x in 0..=n{for y in 0..=n{for u in 0..=n{for v in 0..=n{
        let pts=[(x,y),(y,x)];
        let actual=pts.iter().filter(|&&(a,b)|a<=u&&b<=v).count();
        for single in [true,false]{
            let f=|a:i32,b:i32|pts.iter().filter(|&&(p,q)|p<=a&&q<=b).count();
            let f0=|a:i32|pts.iter().filter(|&&(p,_)|p<=a).count();
            let f1=|b:i32|pts.iter().filter(|&&(_,q)|q<=b).count();
            let agg=pts.iter().filter(|&&(a,b)|if single{f0(a)<=f0(u)&&f1(b)<=f1(v)}else{f(a,b)<=f(u,v)}).count();
            push(&mut s,&[single,x==y],agg==actual);
        }
    }}}}s
}
fn counit(n:i32)->Vec<Sample>{
    let mut s=Vec::new();
    // Two distinct support points, two equal masses, represented on denominator 2*n.
    for a in 0..2*n{for b in a+1..=2*n{
        push(&mut s,&[a==n&&b==2*n,b==2*n,a==n],a==n&&b==2*n);
    }}s
}
fn check(name:&str,a:Vec<Sample>,b:Vec<Sample>,n:usize,expected:u8){
    let guard=learn(&a,n);assert_eq!(guard,expected);
    let invalid=b.iter().filter(|x|!x.valid).count();
    let accepted=b.iter().filter(|x|x.mask&guard==guard).count();
    let bad=b.iter().filter(|x|x.mask&guard==guard&&!x.valid).count();
    assert!(invalid>0&&accepted>0&&bad==0);
    println!("CIPC93_GUARD|family={name}|train={}|holdout={}|guard_mask={guard}|unguarded_errors={invalid}|guarded_accepted={accepted}|guarded_errors={bad}",a.len(),b.len());
}
fn main(){
    check("spectrum",spectrum(2),spectrum(5),4,1);
    check("bias",bias(3),bias(7),3,1);
    check("finite_field_nonzero",nonzero(3),nonzero(7),3,1);
    check("cdf_aggregation",cdf(2),cdf(4),2,1);
    check("cdf_counit",counit(2),counit(5),3,1);
    println!("CIPC93_GUARDS|status=PASS|families=5|scope=finite_abstractions|source_lean_replay=NOT_RUN|trained_gnn=NOT_RUN");
}
