//! Symbolic min-plus composition for provably disjoint Boolean factors.
//! A crossing factor must be joined or rejected, never independently minimized.
pub type Table = Vec<Vec<u64>>;
pub type Clause = Vec<(usize, usize)>;

fn validate(a: &Table) -> Result<usize, &'static str> {
    let d = a.len();
    if d == 0 || !a.iter().all(|row| row.len() == d) {
        return Err("invalid factor table");
    }
    Ok(d)
}

pub fn product(a: &Table, b: &Table) -> Result<(Table, Vec<Vec<usize>>), &'static str> {
    let d = validate(a)?;
    if validate(b)? != d {
        return Err("factor dimension mismatch");
    }
    let mut c = vec![vec![u64::MAX; d]; d];
    let mut arg = vec![vec![0; d]; d];
    for (i, row) in a.iter().enumerate() {
        for (k, &left) in row.iter().enumerate() {
            for (j, &right) in b[k].iter().enumerate() {
                let cost = left.checked_add(right).ok_or("action overflow")?;
                if cost < c[i][j] {
                    c[i][j] = cost;
                    arg[i][j] = k;
                }
            }
        }
    }
    Ok((c, arg))
}

/// Verify ownership of each original literal before independent minimization.
/// Variable IDs 0..w are left boundary, w..2*w are right boundary.
pub fn check_partition(widths: &[usize], clauses: &[Clause]) -> Result<(), &'static str> {
    let mut owners = Vec::new();
    for (g, &w) in widths.iter().enumerate() {
        if w == 0 || w > 16 {
            return Err("invalid factor width");
        }
        owners.extend(std::iter::repeat(g).take(w));
    }
    let w = owners.len();
    if w == 0 {
        return Err("empty partition");
    }
    for clause in clauses {
        let mut owner = None;
        if clause.is_empty() {
            return Err("empty clause requires constant action handling");
        }
        for &(p,b) in clause {
            if p >= 2*w || b > 1 {
                return Err("invalid literal");
            }
            let g=owners[p%w];
            if owner.is_some_and(|v| v!=g) {
                return Err("cross-factor clause requires join");
            }
            owner=Some(g);
        }
    }
    Ok(())
}

pub fn table(w: usize, clauses: &[Clause]) -> Result<Table, &'static str> {
    if w == 0 || w > 16 || clauses.iter().flatten().any(|&(p,b)| p>=2*w || b>1) {
        return Err("invalid local source");
    }
    let d=1_usize<<w;
    let mut out=vec![vec![0;d];d];
    for (x,row) in out.iter_mut().enumerate() {
        for (y,v) in row.iter_mut().enumerate() {
            *v=clauses.iter().filter(|c| c.iter().all(|&(p,b)| {
                let bit=if p<w {(x>>p)&1} else {(y>>(p-w))&1};
                bit!=b
            })).count() as u64;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(cell:usize, trial:usize, g:usize, side:usize, w:usize)->Vec<Clause> {
        let n=2*w;
        (0..3+(cell+trial+g+side)%7).map(|j| {
            let a=(cell+3*trial+5*g+7*side+11*j)%n;
            let b=(a+1+(j+trial+side)%(n-1))%n;
            let mut p=vec![a,b];
            if n>2 && (j+side)%2==0 {
                let mut c=(b+1)%n;
                while p.contains(&c) {c=(c+1)%n;}
                p.push(c);
            }
            p.into_iter().enumerate().map(|(k,v)|(v,(cell+trial+g+side+j+k)%2)).collect()
        }).collect()
    }

    fn global_source(widths:&[usize],cell:usize,trial:usize,side:usize)->Vec<Clause> {
        let total:usize=widths.iter().sum();
        let mut offset=0;
        let mut out=Vec::new();
        for (g,&w) in widths.iter().enumerate() {
            for c in source(cell,trial,g,side,w) {
                out.push(c.into_iter().map(|(p,b)| {
                    (if p<w {offset+p} else {total+offset+p-w},b)
                }).collect());
            }
            offset+=w;
        }
        out
    }

    // Independent literal evaluation on original global boundary assignment.
    fn global_cost(clauses:&[Clause], x:usize,y:usize)->u64 {
        let assignment=x|(y<<6);
        let mut total=0;
        for c in clauses {
            let mut sat=false;
            for &(p,b) in c {sat |= ((assignment>>p)&1)==b;}
            if !sat {total+=1;}
        }
        total
    }

    #[test]
    fn symbolic_controls() {
        // Every two-bit assignment violates exactly one original clause.
        let all:Vec<Clause>=(0..4).map(|i| vec![(0,i&1),(1,i>>1)]).collect();
        let a=table(1,&all).unwrap();
        assert_eq!(a,vec![vec![1;2];2]);
        let (c,_)=product(&a,&a).unwrap();
        assert_eq!(c,vec![vec![2;2];2]);
        assert!(check_partition(&[1,1],&[vec![(0,0),(1,1)]]).is_err());
        assert!(check_partition(&[1,1],&[vec![(0,0),(2,1)]]).is_ok());
        assert!(product(&vec![vec![u64::MAX]],&vec![vec![1]]).is_err());
        // min_z z + min_z(1-z) = 0 is not min_z(z + 1-z) = 1.
        let a=vec![vec![0,1],vec![0,1]];
        let b=vec![vec![1,1],vec![0,0]];
        assert_eq!(product(&a,&b).unwrap().0,vec![vec![1;2];2]);
        // Hamming factor is idempotent, including 40 ternary jumps.
        let h=vec![vec![0,1],vec![1,0]];
        let mut p=h.clone();
        for _ in 0..40 {
            p=product(&product(&p,&p).unwrap().0,&p).unwrap().0;
        }
        assert_eq!(p,h);
        // 4096 bits, no global matrix. Compare factor evaluation and XOR popcount.
        let mut total=0;
        let mut oracle=0;
        for i in 0..4096_usize {
            let x=(i/3)&1;
            let y=(i/5)&1;
            total+=p[x][y];
            oracle+=u64::from(x!=y);
        }
        assert_eq!(total,oracle);
    }

    #[test]
    #[ignore = "GitRAM disjoint symbolic case"]
    fn gitram_symbolic() {
        let cell:usize=std::env::var("GITRAM_CELL").expect("cell").parse().expect("number");
        assert!(cell<20);
        let patterns:[&[usize];5]=[&[1,2,3],&[2,2,2],&[3,3],&[1,1,1,1,1,1],&[1,1,2,2]];
        let widths=patterns[cell%5];
        let mut sum=0;
        let mut minsum=0;
        let mut sat=0;
        let mut slots=0;
        for trial in 0..4 {
            let ca=global_source(widths,cell,trial,0);
            let cb=global_source(widths,cell,trial,1);
            check_partition(widths,&ca).unwrap();
            check_partition(widths,&cb).unwrap();
            let a:Table=(0..64).map(|x|(0..64).map(|y|global_cost(&ca,x,y)).collect()).collect();
            let b:Table=(0..64).map(|x|(0..64).map(|y|global_cost(&cb,x,y)).collect()).collect();
            let mut factors=Vec::new();
            for (g,&w) in widths.iter().enumerate() {
                let d=1_usize<<w;
                slots+=d*d*d;
                let local_a=table(w,&source(cell,trial,g,0,w)).unwrap();
                let local_b=table(w,&source(cell,trial,g,1,w)).unwrap();
                factors.push(product(&local_a,&local_b).unwrap());
            }
            let mut minimum=u64::MAX;
            for (x,row) in a.iter().enumerate() {
                for y in 0..64 {
                    let reference=row.iter().zip(&b).map(|(&v,r)|v+r[y]).min().unwrap();
                    let mut offset=0;
                    let mut z=0;
                    let mut value=0;
                    for (&w,(f,arg)) in widths.iter().zip(&factors) {
                        let mask=(1<<w)-1;
                        let i=(x>>offset)&mask;
                        let j=(y>>offset)&mask;
                        value+=f[i][j];
                        z|=arg[i][j]<<offset;
                        offset+=w;
                    }
                    assert_eq!(reference,value);
                    assert_eq!(global_cost(&ca,x,z)+global_cost(&cb,z,y),value);
                    sum+=value;
                    minimum=minimum.min(value);
                }
            }
            minsum+=minimum;
            sat+=usize::from(minimum==0);
        }
        println!("SYMBOLIC|cell={cell:02}|cases=4|entries=16384|sum={sum}|minsum={minsum}|sat={sat}|slots={slots}");
    }
}
