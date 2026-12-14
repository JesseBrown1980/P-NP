//! Original Rust transfer controls: exact pair-table to literal-weighted CNF,
//! branch partition / local CRT and first weighted residue conversion.
//! No third-party runtime or source code is imported.
#[derive(Clone, Copy)]
struct Clause {
    pos: u64,
    neg: u64,
}

impl Clause {
    fn holds(self, assignment: u64) -> bool {
        assignment & self.pos != 0 || !assignment & self.neg != 0
    }
}

fn pair_encoding(a: u64, b: u64, start: u32) -> Vec<Clause> {
    let mut out = Vec::new();
    for row in 0..4u32 {
        let s = 1u64 << (start + row);
        let pos = (if row & 1 != 0 { a } else { 0 })
            | (if row & 2 != 0 { b } else { 0 });
        let neg = (a | b) ^ pos;
        for bit in [a,b] {
            out.push(Clause { pos: pos & bit, neg: (neg & bit) | s });
        }
        out.push(Clause { pos: neg | s, neg: pos });
    }
    out
}

#[test]
fn cipc249_exact_literal_weight_transfer() {
    // Four auxiliary selectors, exactly one extension of each pair row.
    // Positive selector weight is the table entry; negative weight is one.
    let clauses = pair_encoding(1,2,2);
    let mut checks = 0;
    for seed in 0..64u64 {
        let table = [seed % 7, (seed + 1) % 11,
            (seed * 3 + 2) % 13, (seed * 5 + 3) % 17];
        for row in 0..4u64 {
            let mut extensions = 0;
            let mut total = 0;
            for selectors in 0..16u64 {
                let assignment = row | (selectors << 2);
                let actual = clauses.iter().all(|c| c.holds(assignment));
                assert_eq!(actual, selectors == 1 << row);
                checks += 1;
                if actual {
                    extensions += 1;
                    total += table.iter().enumerate().filter(|(i,_)|
                        selectors & (1 << i) != 0).map(|(_,v)| *v).product::<u64>();
                }
            }
            assert_eq!(extensions,1);
            assert_eq!(total, table[row as usize]);
        }
    }
    // Composition on a shared variable; each factor has its own selector IDs.
    let mut clauses = pair_encoding(1,2,3);
    clauses.extend(pair_encoding(2,4,7));
    let tables = [[0u64,2,3,7],[5u64,0,11,13]];
    let mut observed = [0u64;8];
    let mut extension_counts = [0u64;8];
    for assignment in 0..2048u64 {
        if clauses.iter().all(|c| c.holds(assignment)) {
            let row = (assignment & 7) as usize;
            let first = ((assignment >> 3) & 15).trailing_zeros() as usize;
            let second = ((assignment >> 7) & 15).trailing_zeros() as usize;
            observed[row] += tables[0][first] * tables[1][second];
            extension_counts[row] += 1;
        }
    }
    for (row, &value) in observed.iter().enumerate() {
        assert_eq!(extension_counts[row],1);
        assert_eq!(value,tables[0][row & 3]*tables[1][(row >> 1) & 3]);
    }
    assert_eq!(checks,4096);
    println!("CIPC249_LITERAL_WEIGHT|local_checks={checks}|composition_assignments=2048|status=PASS");
}

fn gcd(mut a:u64,mut b:u64)->u64 {
    while b!=0 { (a,b)=(b,a%b); }
    a
}

fn pow_mod(mut a:u64,mut e:u64,p:u64)->u64 {
    let mut result=1;
    while e!=0 {
        if e&1!=0 {result=result*a%p;}
        a=a*a%p;
        e>>=1;
    }
    result
}

#[test]
fn cipc249_first_reduced_residue() {
    let p=2_147_483_647u64;
    let divisor=[(2,514),(3,369),(5,162),(7,19),(11,6),(13,2),
        (17,1),(19,1),(23,1)].into_iter()
        .fold(1,|a,(base,exponent)|a*pow_mod(base,exponent,p)%p);
    assert_eq!(divisor,616_819_110);
    let inverse=pow_mod(divisor,p-2,p);
    assert_eq!(divisor*inverse%p,1);
    let q=508_857_695u64;
    let reduced=q*inverse%p;
    assert_eq!(reduced,1_855_857_075);
    assert_eq!(reduced*divisor%p,q);
    println!("CIPC249_REDUCED|prime={p}|divisor={divisor}|quotient={reduced}|original={q}|status=PASS");
}

// Small-domain demonstration of independent branch completion.
// Bound uses local maxima, divisor local row gcds; neither uses the answer.
#[test]
fn cipc249_branch_local_crt() {
    let primes=[3u64,5,7,11,13,17,19,23,29,31];
    let mut comparisons=0;
    let mut lanes=0;
    for seed in 1..=128u64 {
        let left=[seed%9+1,seed%11+1,(seed%5+1)*12,(seed%7+1)*12];
        let right=[seed%13+1,seed%17+1,(seed%3+1)*10,(seed%5+1)*10];
        let mut recovered=0;
        let mut direct=0;
        // Branch on the common high bit of both pair tables.
        for branch in 0..2 {
            let i=branch*2;
            let l=[left[i],left[i+1]];
            let r=[right[i],right[i+1]];
            let d=gcd(l[0],l[1])*gcd(r[0],r[1]);
            let upper=4*l[0].max(l[1])*r[0].max(r[1])/d;
            let exact=(l[0]+l[1])*(r[0]+r[1]);
            let mut x=0;
            let mut m=1;
            for p in primes {
                if m>upper {break;}
                // Direct reduced local products, not an inverse of d modulo p.
                let mut residue=0;
                for a in l {
                    for b in r {
                        assert_eq!((a*b)%d,0);
                        residue=(residue+(a*b/d)%p)%p;
                    }
                }
                while x%p!=residue {x+=m;}
                m*=p;
                lanes+=1;
            }
            assert!(m>upper);
            assert!(x<=upper);
            assert_eq!(x*d,exact);
            recovered+=x*d;
            direct+=exact;
            comparisons+=1;
        }
        assert_eq!(recovered,direct);
    }
    assert_eq!(comparisons,256);
    println!("CIPC249_BRANCH_CRT|branches={comparisons}|lanes={lanes}|status=PASS");
}
