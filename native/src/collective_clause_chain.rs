//! CIPC167: eight elementary edges generate every local three-variable
//! Boolean relation. Ordered boundary operators inherit across clause chains.
//! Bounded exact model counter, not a general CNF solver.
use crate::ternary::Cnf;
use std::collections::BTreeMap;

type Table = [[u128; 4]; 4];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BoundaryOperator(Table);

#[derive(Default, Debug, Eq, PartialEq)]
pub struct Work {
    pub lookups: usize,
    pub reused: usize,
    pub built: usize,
    pub key_bytes: usize,
    pub products: usize,
}

fn local(forbidden: u8) -> BoundaryOperator {
    let mut t = [[0; 4]; 4];
    for (i, row) in t.iter_mut().enumerate() {
        for c in 0..2 {
            if forbidden & (1 << (2 * i + c)) == 0 {
                row[2 * (i % 2) + c] = 1;
            }
        }
    }
    BoundaryOperator(t)
}

impl BoundaryOperator {
    fn then(&self, next: &Self, work: &mut Work) -> Option<Self> {
        let mut out = [[0u128; 4]; 4];
        for (a, c) in self.0.iter().zip(out.iter_mut()) {
            for (&v, b) in a.iter().zip(next.0.iter()) {
                if v != 0 {
                    for (u, &w) in c.iter_mut().zip(b.iter()) {
                        if w != 0 {
                            *u = u.checked_add(v.checked_mul(w)?)?;
                            work.products += 1;
                        }
                    }
                }
            }
        }
        Some(Self(out))
    }
    /// Counts for every incoming and outgoing boundary pair.
    pub fn table(&self) -> Table { self.0 }
    /// The first two Boolean variables are unrestricted.
    pub fn count(&self) -> u128 { self.0.iter().flatten().sum() }
    /// Transfer a new incoming weight vector without retaining any past result.
    pub fn play(&self, input: [u128; 4]) -> Option<[u128; 4]> {
        let mut out = [0u128; 4];
        for (&v, row) in input.iter().zip(self.0.iter()) {
            for (u, &w) in out.iter_mut().zip(row.iter()) {
                *u = u.checked_add(v.checked_mul(w)?)?;
            }
        }
        Some(out)
    }
}

/// Register the original CNF, preserving all literals. Only clauses on
/// three distinct consecutive variables are supported; no silent dropping.
fn register(cnf: &Cnf) -> Result<Vec<u8>, &'static str> {
    if !(3..=120).contains(&cnf.variables) || cnf.clauses.len() > 8192 {
        return Err("HOLD_CHAIN_SIZE");
    }
    let mut word = vec![0u8; cnf.variables - 2];
    for clause in &cnf.clauses {
        let mut c: [i32; 3] = clause.as_slice().try_into().map_err(|_| "HOLD_CLAUSE_ARITY")?;
        c.sort_unstable_by_key(|v| v.unsigned_abs());
        let [a,b,d] = c.map(|v| v.unsigned_abs() as usize);
        if a == 0 || d > cnf.variables || b != a + 1 || d != b + 1 {
            return Err("HOLD_NONLOCAL_OR_DUPLICATE");
        }
        let bit = usize::from(c[0] < 0) * 4 + usize::from(c[1] < 0) * 2 + usize::from(c[2] < 0);
        word[a - 1] |= 1 << bit;
    }
    Ok(word)
}

/// Cache complete ordered operators, not counts for one boundary input.
/// Keys include the full local relation word, including changes in signs.
#[derive(Default)]
pub struct Bank {
    entries: BTreeMap<Vec<u8>, BoundaryOperator>,
}
impl Bank {
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    /// Logical payload only: one byte per word symbol, 16 u128 entries.
    pub fn payload_bytes(&self) -> usize {
        self.entries.keys().map(|k| k.len() + 256).sum()
    }
    fn compile_word(&mut self, word: &[u8], work: &mut Work) -> Result<BoundaryOperator, &'static str> {
        work.lookups += 1;
        work.key_bytes += word.len();
        if let Some(&v) = self.entries.get(word) {
            work.reused += 1;
            return Ok(v);
        }
        if self.entries.len() >= 8192 { return Err("HOLD_BANK_CAP"); }
        let value = if word.len() == 1 {
            local(word[0])
        } else {
            let mut pieces = word.chunks(word.len().div_ceil(3));
            let mut v = self.compile_word(pieces.next().ok_or("HOLD_EMPTY_WORD")?, work)?;
            for piece in pieces {
                let next = self.compile_word(piece, work)?;
                v = v.then(&next, work).ok_or("HOLD_OVERFLOW")?;
            }
            v
        };
        if self.entries.len() >= 8192 { return Err("HOLD_BANK_CAP"); }
        self.entries.insert(word.to_vec(), value);
        work.built += 1;
        Ok(value)
    }
    pub fn compile(&mut self, cnf: &Cnf) -> Result<(BoundaryOperator, Work), &'static str> {
        let word = register(cnf)?;
        let mut work = Work::default();
        let operator = self.compile_word(&word, &mut work)?;
        Ok((operator, work))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ternary::Trit;

    fn formula(word: &[u8]) -> Cnf {
        let mut clauses = Vec::new();
        for (i, &m) in word.iter().enumerate() {
            for bit in 0..8 {
                if m & (1 << bit) != 0 {
                    clauses.push((0..3).map(|k| {
                        let v = (i + k + 1) as i32;
                        if bit & (1 << (2-k)) != 0 { -v } else { v }
                    }).collect());
                }
            }
        }
        Cnf { variables: word.len() + 2, clauses }
    }
    // Independent direct state extension, no matrix multiplication or cache.
    fn direct(word: &[u8]) -> (Table, usize) {
        let mut table = [[0; 4]; 4];
        let mut adds = 0;
        for (start, row) in table.iter_mut().enumerate() {
            let mut v = [0; 4]; v[start] = 1;
            for &m in word {
                let mut w = [0; 4];
                for (i, &x) in v.iter().enumerate() {
                    for c in 0..2 {
                        if x != 0 && m & (1 << (2*i+c)) == 0 {
                            w[2*(i%2)+c] += x;
                            adds += 1;
                        }
                    }
                }
                v = w;
            }
            *row = v;
        }
        (table, adds)
    }
    fn brute(cnf: &Cnf) -> Table {
        let mut out = [[0; 4]; 4];
        for a in 0..1usize << cnf.variables {
            let model: Vec<_> = (0..cnf.variables).map(|k|
                if a & (1 << k) != 0 { Trit::Plus } else { Trit::Minus }).collect();
            if cnf.valid_complete_model(&model) {
                let first = 2*(a&1) + ((a>>1)&1);
                let last = 2*((a>>(cnf.variables-2))&1) + ((a>>(cnf.variables-1))&1);
                out[first][last] += 1;
            }
        }
        out
    }

    #[test]
    fn all_256_relations_and_brute_controls() {
        let mut bank = Bank::default();
        for m in 0..=255u8 {
            let cnf = formula(&[m]);
            let (op, _) = bank.compile(&cnf).unwrap();
            assert_eq!(op.table(), brute(&cnf));
            assert_eq!(op.count(), 8 - u128::from(m.count_ones()));
        }
        for seed in 0..27 {
            let word: Vec<_> = (0..6).map(|t| ((seed*17+t*31+t*t*5)%256) as u8).collect();
            let cnf = formula(&word);
            assert_eq!(bank.compile(&cnf).unwrap().0.table(), brute(&cnf));
        }
        // Actual native DIMACS parsing, clause permutation and repeated clause.
        let parsed = Cnf::parse("p cnf 3 2\n3 -1 2 0\n-1 2 3 0\n").unwrap();
        assert_eq!(bank.compile(&parsed).unwrap().0.count(), 7);
        for bad in ["p cnf 4 1\n1 3 4 0\n",
                    "p cnf 3 1\n1 1 2 0\n",
                    "p cnf 3 1\n1 2 0\n",
                    "p cnf 3 1\n0\n"] {
            assert!(bank.compile(&Cnf::parse(bad).unwrap()).is_err());
        }
        let ab = bank.compile(&formula(&[0,1])).unwrap().0;
        let ba = bank.compile(&formula(&[1,0])).unwrap().0;
        assert_ne!(ab, ba);
        let mut noncommuting = 0;
        for a in [0,1,2,4,8,16,32,64,128,255] {
            for b in [0,1,2,4,8,16,32,64,128,255] {
                if local(a).then(&local(b), &mut Work::default()) != local(b).then(&local(a), &mut Work::default()) {
                    noncommuting += 1;
                }
            }
        }
        assert_eq!(noncommuting, 72);
        println!("CIPC167|relations=256|brute_boundaries=4528|noncommuting_pairs={noncommuting}|PASS");
    }

    #[test]
    fn train_small_inherit_large_and_change_values() {
        let mut bank = Bank::default();
        let motif = [1,2,4];
        for (n, expected, products, reused) in [
            (3,24,37,0),
            (9,854,128,3),
            (27,38_739_578,128,3),
            (81,3_616_262_221_991_210_370_374,128,3),
        ] {
            let word = motif.repeat(n/3);
            let (op, work) = bank.compile(&formula(&word)).unwrap();
            assert_eq!(op.table(), direct(&word).0);
            assert_eq!(op.count(), expected);
            assert_eq!((work.products,work.reused), (products,reused));
        }
        let mixed = [motif.repeat(9), [8,16,32].repeat(9), motif.repeat(9)].concat();
        let perturbed = [motif.repeat(13), vec![0,2,4], motif.repeat(13)].concat();
        for (word,expected) in [
            (mixed,2_594_179_344_585_882_018_981),
            (perturbed,3_937_607_168_724_837_568_915),
            (vec![0;81],1u128<<83),
        ] {
            let (op,_) = bank.compile(&formula(&word)).unwrap();
            let (ref_table,_) = direct(&word);
            assert_eq!(op.table(),ref_table);
            assert_eq!(op.count(),expected);
            let incoming = [11,17,23,29];
            assert_eq!(op.play(incoming), Some(std::array::from_fn(|j|
                ref_table.iter().zip(incoming).map(|(row,v)|row[j]*v).sum())));
        }
        assert_eq!(bank.len(),23);
        // Fresh bank: train three 27-window blocks; test all 27 distinct
        // three-block compositions, never reuse a complete held-out word.
        let mut bank = Bank::default();
        let motifs = [motif.repeat(9), [8,16,32].repeat(9), [64,128,1].repeat(9)];
        let mut training = Work::default();
        for word in &motifs {
            let (op, w) = bank.compile(&formula(word)).unwrap();
            assert_eq!(op.table(), direct(word).0);
            training.products += w.products;
            training.lookups += w.lookups;
        }
        assert_eq!((bank.len(),bank.payload_bytes(),training.products,training.lookups),(17,4477,817,30));
        let mut totals = Work::default();
        let mut direct_adds = 0;
        let mut counts = std::collections::BTreeSet::new();
        for seed in 0..27 {
            let word: Vec<_> = [seed/9,seed/3%3,seed%3].into_iter()
                .flat_map(|d| motifs[d].iter().copied()).collect();
            let (op,work) = bank.compile(&formula(&word)).unwrap();
            let (d,adds) = direct(&word);
            assert_eq!(op.table(),d);
            assert_eq!((work.built,work.reused,work.lookups),(1,3,4));
            assert!(counts.insert(op.count()));
            direct_adds += adds;
            totals.lookups += work.lookups; totals.reused += work.reused;
            totals.built += work.built; totals.products += work.products;
            totals.key_bytes += work.key_bytes;
        }
        assert_eq!((totals.lookups,totals.reused,totals.built,totals.products,totals.key_bytes,direct_adds,bank.len()),
            (108,81,27,3456,4374,60021,44));
        assert_eq!(bank.payload_bytes(),13576);
        let wide = Cnf { variables: 16, clauses: (1..=16).flat_map(|a|
            (a+1..=16).flat_map(move |b| (b+1..=16).map(move |c|vec![a,b,c]))).collect() };
        assert!(bank.compile(&wide).is_err());
        println!("CIPC168|heldout_boundaries=432|distinct_counts=27|hits=81|new=27|products=3456|direct_adds=60021|PASS");
    }
}
