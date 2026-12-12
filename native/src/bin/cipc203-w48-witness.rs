#![forbid(unsafe_code)]
//! Exact SAT witness for the authenticated CIPC203 w48 component family.
//! Existential projection to two-variable relations, then implication closure.
use pnp_native::sha256::hash_bytes;
use pnp_native::ternary::{Cnf, Trit};
use std::collections::{BTreeSet, VecDeque};
use std::{env, fs};

const SOURCE_SHA: &str = "7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9";

#[derive(Debug)]
struct Block {
    vars: [usize; 8],
    clauses: Vec<Vec<(usize, bool)>>,
}

fn split(cnf: &Cnf) -> Result<(Vec<usize>, Vec<Block>), String> {
    let n = cnf.variables;
    let mut adj = vec![BTreeSet::new(); n + 1];
    for clause in &cnf.clauses {
        for &a in clause {
            for &b in clause {
                let a = a.unsigned_abs() as usize;
                let b = b.unsigned_abs() as usize;
                if a != b {
                    adj[a].insert(b);
                }
            }
        }
    }
    let core: Vec<_> = (1..=n).filter(|&v| adj[v].len() > 7).collect();
    let mut seen = vec![false; n + 1];
    for &v in &core {
        seen[v] = true;
    }
    let mut owner = vec![None; n + 1];
    let mut interiors = Vec::new();
    for start in 1..=n {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut queue = VecDeque::from([start]);
        let mut inside = Vec::new();
        while let Some(v) = queue.pop_front() {
            inside.push(v);
            owner[v] = Some(interiors.len());
            for &u in &adj[v] {
                if !seen[u] {
                    seen[u] = true;
                    queue.push_back(u);
                }
            }
        }
        inside.sort_unstable();
        if inside.len() != 6 {
            return Err("non-six-variable interior".into());
        }
        interiors.push(inside);
    }
    let mut grouped = vec![Vec::new(); interiors.len()];
    for clause in &cnf.clauses {
        let owners: BTreeSet<_> = clause.iter()
            .filter_map(|lit| owner[lit.unsigned_abs() as usize]).collect();
        if owners.len() != 1 {
            return Err("clause has no unique interior owner".into());
        }
        grouped[*owners.iter().next().ok_or("missing owner")?].push(clause);
    }
    let mut blocks = Vec::new();
    for (inside, clauses) in interiors.iter().zip(grouped) {
        let boundary: BTreeSet<_> = clauses.iter().flat_map(|cl| cl.iter())
            .map(|lit| lit.unsigned_abs() as usize)
            .filter(|&v| owner[v].is_none()).collect();
        if boundary.len() != 2 {
            return Err("non-pair boundary".into());
        }
        let vars: [usize; 8] = boundary.into_iter().chain(inside.iter().copied())
            .collect::<Vec<_>>().try_into().map_err(|_| "invalid registration")?;
        let mut local = Vec::new();
        for clause in clauses {
            let mut converted = Vec::new();
            for &lit in clause {
                let index = vars.iter().position(|&v| v == lit.unsigned_abs() as usize)
                    .ok_or("unregistered literal")?;
                converted.push((index, lit > 0));
            }
            local.push(converted);
        }
        blocks.push(Block { vars, clauses: local });
    }
    Ok((core, blocks))
}

fn local_valid(block: &Block, value: usize) -> bool {
    block.clauses.iter().all(|cl| cl.iter().any(|&(i, positive)| {
        ((value >> (7 - i)) & 1 != 0) == positive
    }))
}

fn project(block: &Block) -> [Option<u8>; 4] {
    std::array::from_fn(|pair| {
        (0u8..64).find(|&x| local_valid(block, pair * 64 + usize::from(x)))
    })
}

// Literal index 2*v+b means variable v has Boolean value b.
// Forbid (x=a,y=b): (x=a)->(y!=b), (y=b)->(x!=a).
fn forbid(reach: &mut [u128], x: usize, y: usize, a: usize, b: usize) {
    let p = 2 * x + a;
    let q = 2 * y + b;
    reach[p] |= 1u128 << (q ^ 1);
    reach[q] |= 1u128 << (p ^ 1);
}

fn consistent(bits: u128, n: usize) -> bool {
    (0..n).all(|v| ((bits >> (2 * v)) & 3) != 3)
}

fn solve_pairs(n: usize, relations: &[(usize, usize, u8)]) -> Option<Vec<bool>> {
    if n == 0 || n > 64 || relations.iter().any(|&(x,y,m)| x >= n || y >= n || x == y || m > 15) {
        return None;
    }
    let mut reach: Vec<u128> = (0..2*n).map(|i| 1u128 << i).collect();
    for &(x, y, mask) in relations {
        for pair in 0..4 {
            if mask & (1 << pair) == 0 {
                forbid(&mut reach, x, y, pair / 2, pair % 2);
            }
        }
    }
    for k in 0..reach.len() {
        let row = reach[k];
        for r in &mut reach {
            if (*r >> k) & 1 != 0 {
                *r |= row;
            }
        }
    }
    for v in 0..n {
        if ((reach[2*v] >> (2*v+1)) & 1 != 0) &&
           ((reach[2*v+1] >> (2*v)) & 1 != 0) {
            return None;
        }
    }
    let mut chosen = 0u128;
    let mut model = Vec::with_capacity(n);
    for v in 0..n {
        let zero = chosen | reach[2*v];
        let value = !consistent(zero, n);
        chosen = if value { chosen | reach[2*v+1] } else { zero };
        if !consistent(chosen, n) {
            return None;
        }
        model.push(value);
    }
    if !relations.iter().all(|&(x,y,m)| {
        m & (1 << (2*usize::from(model[x])+usize::from(model[y]))) != 0
    }) {
        return None;
    }
    Some(model)
}

fn read_source(path: &str) -> Result<Cnf, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    if hash_bytes(&bytes) != SOURCE_SHA {
        return Err("w48 source digest mismatch".into());
    }
    let cnf = Cnf::parse(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)?;
    if (cnf.variables, cnf.clauses.len()) != (3480, 13543) {
        return Err("unexpected w48 dimensions".into());
    }
    Ok(cnf)
}

fn check(cnf: &Cnf, model: &[bool]) -> bool {
    let trits: Vec<_> = model.iter().map(|&v| if v { Trit::Plus } else { Trit::Minus }).collect();
    model.len() == cnf.variables && cnf.valid_complete_model(&trits) &&
        cnf.clauses.iter().all(|cl| cl.iter().any(|&l| model[l.unsigned_abs() as usize-1] == (l > 0)))
}

fn decode_model(bytes: &[u8], n: usize) -> Result<Vec<bool>, String> {
    if bytes.len() != n + 1 || bytes[n] != b'\n' {
        return Err("incorrect model length".into());
    }
    bytes[..n].iter().map(|&b| match b {
        b'0' => Ok(false), b'1' => Ok(true), _ => Err("invalid model bit".into())
    }).collect()
}

fn run(args: &[String]) -> Result<(), String> {
    if args.len() != 4 || !matches!(args[1].as_str(), "solve" | "verify") {
        return Err("usage: cipc203-w48-witness solve|verify SOURCE_CNF MODEL_FILE".into());
    }
    let cnf = read_source(&args[2])?;
    if args[1] == "verify" {
        let bytes = fs::read(&args[3]).map_err(|e| e.to_string())?;
        let model = decode_model(&bytes, cnf.variables)?;
        if !check(&cnf, &model) {
            return Err("model falsifies original source".into());
        }
        println!("CIPC203_W48_WITNESS_VERIFY|variables=3480|clauses=13543|source_sha256={SOURCE_SHA}|model_sha256={}|status=PASS", hash_bytes(&bytes));
        return Ok(());
    }
    let (core, blocks) = split(&cnf)?;
    if core.len() != 48 || blocks.len() != 572 || core.len()+6*blocks.len() != cnf.variables {
        return Err("source decomposition mismatch".into());
    }
    let projected: Vec<_> = blocks.iter().map(project).collect();
    let mut relations = Vec::new();
    let mut forbidden = 0;
    for (block, table) in blocks.iter().zip(&projected) {
        let x = core.binary_search(&block.vars[0]).map_err(|_| "unknown core address")?;
        let y = core.binary_search(&block.vars[1]).map_err(|_| "unknown core address")?;
        let mask = table.iter().enumerate().fold(0u8, |m,(i,w)| m | (u8::from(w.is_some()) << i));
        forbidden += 4-mask.count_ones();
        relations.push((x,y,mask));
    }
    let core_model = solve_pairs(core.len(), &relations).ok_or("no projected SAT model")?;
    let mut model = vec![false; cnf.variables];
    let mut assigned = vec![false; cnf.variables];
    for (&v,&b) in core.iter().zip(&core_model) {
        model[v-1] = b;
        assigned[v-1] = true;
    }
    for (block, table) in blocks.iter().zip(projected) {
        let pair = 2*usize::from(model[block.vars[0]-1])+usize::from(model[block.vars[1]-1]);
        let local = table[pair].ok_or("missing local witness")?;
        for (i,&v) in block.vars[2..].iter().enumerate() {
            if assigned[v-1] {
                return Err("duplicate interior assignment".into());
            }
            model[v-1] = (local >> (5-i)) & 1 != 0;
            assigned[v-1] = true;
        }
    }
    if !assigned.iter().all(|&b| b) || !check(&cnf, &model) {
        return Err("full source verification failed".into());
    }
    let mut bytes: Vec<u8> = model.iter().map(|&b| b'0'+u8::from(b)).collect();
    bytes.push(b'\n');
    // Never overwrite an existing witness.
    use std::io::Write;
    let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&args[3])
        .map_err(|e| e.to_string())?;
    f.write_all(&bytes).map_err(|e| e.to_string())?;
    println!("CIPC203_W48_WITNESS|variables=3480|clauses=13543|core=48|components=572|pair_rows=2288|forbidden_rows={forbidden}|source_sha256={SOURCE_SHA}|model_sha256={}|status=SAT", hash_bytes(&bytes));
    Ok(())
}

fn main() {
    if let Err(e) = run(&env::args().collect::<Vec<_>>()) {
        eprintln!("CIPC203_W48_WITNESS|status=REFUSED|reason={e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_three_variable_binary_relation_networks() {
        for a in 0u8..16 {
            for b in 0u8..16 {
                for c in 0u8..16 {
                    let rel = [(0,1,a),(0,2,b),(1,2,c)];
                    let expected = (0..8).any(|v| rel.iter().all(|&(x,y,m)| {
                        let p = 2*((v>>x)&1)+((v>>y)&1);
                        m & (1 << p) != 0
                    }));
                    assert_eq!(solve_pairs(3,&rel).is_some(),expected);
                }
            }
        }
    }
    #[test]
    fn local_projection_and_full_witness_rejection() {
        let block = Block { vars: [1,2,3,4,5,6,7,8], clauses: vec![vec![(0,true),(1,false)],vec![(2,true)]] };
        assert_eq!(project(&block),[Some(32),None,Some(32),Some(32)]);
        let cnf = Cnf::parse("p cnf 2 2\n1 0\n-2 0\n").unwrap();
        assert!(check(&cnf,&[true,false]));
        assert!(!check(&cnf,&[false,false]));
        assert!(!check(&cnf,&[true,true]));
        assert!(decode_model(b"10\n",2).is_ok());
        assert!(decode_model(b"1x\n",2).is_err());
        assert!(decode_model(b"10",2).is_err());
    }
}
