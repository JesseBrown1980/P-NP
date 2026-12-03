//! Synthetic CNF counting with verified literal-permutation classes.
//! The scope is syntactic transposition symmetry, not unrestricted SAT.
use crate::ternary::{Cnf, Trit};
use std::collections::BTreeSet;

type Clauses = BTreeSet<Vec<i32>>;

fn canonical(cnf: &Cnf) -> Clauses {
    cnf.clauses.iter().cloned().map(|mut clause| {
        clause.sort_unstable();
        clause.dedup();
        clause
    }).collect()
}

fn swapped(lit: i32, a: i32, b: i32) -> i32 {
    let v = lit.abs();
    lit.signum() * if v == a { b } else if v == b { a } else { v }
}

#[derive(Default, Debug)]
struct Work {
    swap_checks: u64,
    swap_literals: u64,
    cells: u64,
    evaluated_literals: u64,
}

fn preserves(source: &Clauses, a: usize, b: usize, work: &mut Work) -> bool {
    work.swap_checks += 1;
    // Both operands are bounded by 81 in this experimental kernel.
    let a = a as i32 + 1;
    let b = b as i32 + 1;
    source.iter().all(|clause| {
        work.swap_literals += clause.len() as u64;
        let mut image: Vec<_> = clause.iter().map(|&l| swapped(l,a,b)).collect();
        image.sort_unstable();
        source.contains(&image)
    })
}

fn discover(n: usize, source: &Clauses, work: &mut Work) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for v in 0..n {
        if let Some(group) = groups.iter_mut().find(|g| preserves(source,g[0],v,work)) {
            group.push(v);
        } else {
            groups.push(vec![v]);
        }
    }
    groups
}

fn verify(n: usize, source: &Clauses, groups: &[Vec<usize>], work: &mut Work) -> bool {
    let mut seen = vec![false; n];
    for g in groups {
        let Some(&first) = g.first() else { return false; };
        for &v in g {
            if v >= n || seen[v] { return false; }
            seen[v] = true;
            if v != first && !preserves(source,first,v,work) { return false; }
        }
    }
    seen.into_iter().all(|x| x)
}

fn binomial(n: usize, k: usize) -> u128 {
    let k = k.min(n-k);
    (1..=k).fold(1, |a,i| a * (n-k+i) as u128 / i as u128)
}

fn representative(groups: &[Vec<usize>], counts: &[usize], n: usize) -> Vec<Trit> {
    let mut m = vec![Trit::Minus; n];
    for (g,&k) in groups.iter().zip(counts) {
        for &v in &g[..k] { m[v] = Trit::Plus; }
    }
    m
}

fn exact_count(cnf: &Cnf, groups: &[Vec<usize>], source: &Clauses, work: &mut Work)
    -> Option<(u128, Option<Vec<Trit>>)>
{
    if cnf.variables > 81 || *source != canonical(cnf) || !verify(cnf.variables,source,groups,work) { return None; }
    let limit = groups.iter().try_fold(1_u64, |a,g| a.checked_mul((g.len()+1) as u64))?;
    // Explicit budget: unsupported large quotients remain HOLD.
    if limit > 1_000_000 { return None; }
    let mut counts = vec![0; groups.len()];
    let mut total = 0_u128;
    let mut witness = None;
    for mut index in 0..limit {
        work.cells += 1;
        for (c,g) in counts.iter_mut().zip(groups) {
            *c = (index % (g.len()+1) as u64) as usize;
            index /= (g.len()+1) as u64;
        }
        let model = representative(groups,&counts,cnf.variables);
        let sat = source.iter().all(|clause| clause.iter().any(|&l| {
            work.evaluated_literals += 1;
            model[l.unsigned_abs() as usize-1] == Trit::from_literal(l)
        }));
        if sat {
            total += groups.iter().zip(&counts).map(|(g,&k)| binomial(g.len(),k)).product::<u128>();
            if witness.is_none() {
                assert!(cnf.valid_complete_model(&model));
                witness = Some(model);
            }
        }
    }
    Some((total,witness))
}

// Generator for public non-cryptographic exactly-one group constraints.
fn fixture(sizes: &[usize], impossible: bool) -> Cnf {
    let mut clauses = Vec::new();
    let mut offset = 1_i32;
    for &size in sizes {
        let variables: Vec<_> = (offset..offset+size as i32).collect();
        clauses.push(variables.clone());
        for (i,&a) in variables.iter().enumerate() {
            for &b in &variables[i+1..] { clauses.push(vec![-a,-b]); }
        }
        if impossible && offset == 1 {
            for &a in &variables { clauses.push(vec![-a]); }
        }
        offset += size as i32;
    }
    Cnf {variables: (offset-1) as usize, clauses}
}

fn brute(cnf: &Cnf) -> u128 {
    assert!(cnf.variables <= 12);
    (0..1_u64<<cnf.variables).filter(|&bits| {
        let model: Vec<_> = (0..cnf.variables).map(|v|
            if bits & (1<<v) == 0 {Trit::Minus} else {Trit::Plus}).collect();
        cnf.valid_complete_model(&model)
    }).count() as u128
}

#[test]
fn matched_small_and_symmetry_breaking() {
    let mut cases = 0;
    for n in 3..=12 {
        for impossible in [false,true] {
            let base = fixture(&[n/3,(n+1)/3,n.div_ceil(3)],impossible);
            for broken in 0..=2 {
                let mut cnf = base.clone();
                for v in 1..=broken {cnf.clauses.push(vec![v]);}
                let source = canonical(&cnf);
                let mut w = Work::default();
                let groups = discover(n,&source,&mut w);
                let (count,witness) = exact_count(&cnf,&groups,&source,&mut w).expect("small budget");
                assert_eq!(count,brute(&cnf));
                assert_eq!(count!=0,witness.is_some());
                cases+=1;
            }
        }
    }
    assert_eq!(cases,60);
}

#[test]
fn scaling_and_forged_class_rejection() {
    for n in [27,60,81] {
        let sizes = [n/3,n/3,n/3];
        for impossible in [false,true] {
            let cnf = fixture(&sizes,impossible);
            let source = canonical(&cnf);
            let mut w = Work::default();
            let groups = discover(n,&source,&mut w);
            assert_eq!(groups.iter().map(Vec::len).collect::<Vec<_>>(),sizes);
            let discovery_checks = w.swap_checks;
            let discovery_literals = w.swap_literals;
            let (count,witness) = exact_count(&cnf,&groups,&source,&mut w).expect("bounded quotient");
            assert_eq!(count,if impossible {0} else {sizes.iter().product::<usize>() as u128});
            assert_eq!(count!=0,witness.is_some());
            assert_eq!(w.cells,(sizes[0]+1).pow(3) as u64);
            let forged = vec![(0..n).collect()];
            assert!(exact_count(&cnf,&forged,&source,&mut Work::default()).is_none());
            let mut broken = cnf.clone();
            broken.clauses.push(vec![1]);
            let bs = canonical(&broken);
            assert!(exact_count(&broken,&groups,&bs,&mut Work::default()).is_none());
            println!("SAT_CLASS|n={n}|groups=3|unsat={impossible}|assignments={}|count={count}|discovery_checks={discovery_checks}|discovery_literals={discovery_literals}|verify_checks={}|verify_literals={}|cells={}|evaluate_literals={}|scope=SYNTHETIC|json=0",
                1_u128<<n,w.swap_checks-discovery_checks,w.swap_literals-discovery_literals,w.cells,w.evaluated_literals);
        }
    }
}

#[test]
fn no_symmetry_budget_hold() {
    // Distinct incidence signatures force singleton classes.
    let cnf = Cnf{variables:27,clauses:(1..=27).map(|i| (1..=i).collect()).collect()};
    let source = canonical(&cnf);
    let mut w = Work::default();
    let groups = discover(cnf.variables,&source,&mut w);
    assert_eq!(groups.len(),27);
    assert!(exact_count(&cnf,&groups,&source,&mut w).is_none());
    assert_eq!(w.cells,0);
}
