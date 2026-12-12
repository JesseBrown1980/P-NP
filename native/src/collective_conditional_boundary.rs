//! CIPC179: reusable conditional boundary query on the original inner graph.
//! Exact checked u128; supplied elimination order, bounded width, no full count claim.
use crate::collective_separable_boundary::Pair;
use std::collections::{BTreeMap,BTreeSet};

fn multiply(a:u128,b:u128,p:Option<u128>)->Option<u128> {
    match p {Some(p)=>Some((a%p)*(b%p)%p),None=>a.checked_mul(b)}
}
fn add(a:u128,b:u128,p:Option<u128>)->Option<u128> {
    match p {Some(p)=>Some((a%p+b%p)%p),None=>a.checked_add(b)}
}
fn valid_modulus(p:u128)->bool {(2..=u128::from(u32::MAX)).contains(&p)}

#[derive(Clone)]
struct Step {
    ids: Vec<usize>,
    maps: Vec<Vec<usize>>,
    axis: usize,
    width: usize,
}
impl Step {
    fn eval(&self,vals:&[Vec<u128>])->Option<Vec<u128>> {
        self.eval_arithmetic(vals,None)
    }
    fn eval_arithmetic(&self,vals:&[Vec<u128>],modulus:Option<u128>)->Option<Vec<u128>> {
        let s=self;
            let mut out=Vec::with_capacity(1<<s.width);
            let low_mask=(1usize<<s.axis)-1;
            for x in 0..1usize<<s.width {
                let base=((x&!low_mask)<<1)|(x&low_mask);
                let mut total=0u128;
                for bit in 0..2 {
                    let at=base|(bit<<s.axis);
                    let mut prod=1u128;
                    for (&i,map) in s.ids.iter().zip(&s.maps) {
                        let index=map.iter().fold(0,|a,&j|2*a+((at>>j)&1));
                        prod=multiply(prod,*vals[i].get(index)?,modulus)?;
                    }
                    total=add(total,prod,modulus)?;
                }
                out.push(total);
            }
        Some(out)
    }
}
pub struct ConditionalPlan {
    boundary: Vec<usize>,
    inside: Vec<usize>,
    pairs: Vec<Pair>,
    inner: Vec<usize>,
    cross: Vec<(usize,usize,usize,bool)>,
    steps: Vec<Step>,
    final_ids: Vec<usize>,
    width: usize,
    cells: usize,
}
impl ConditionalPlan {
    /// Order lists each eliminated interior address exactly once.
    /// Pair factors must have at least one interior endpoint.
    pub fn compile(pairs:&[Pair],order:&[usize])->Option<Self> {
        if pairs.is_empty() || pairs.len()>8192 || order.is_empty() || order.len()>48 {
            return None;
        }
        let set:BTreeSet<_>=order.iter().copied().collect();
        if set.len()!=order.len() || set.contains(&0) {return None;}
        let inside:Vec<_>=set.iter().copied().collect();
        let mut ext=BTreeSet::new();
        for p in pairs {
            let [a,b]=p.scope;
            if a==0 || a>=b || (!set.contains(&a) && !set.contains(&b)) {return None;}
            ext.extend(p.scope.into_iter().filter(|v|!set.contains(v)));
        }
        let boundary:Vec<_>=ext.into_iter().collect();
        if boundary.len()>48 {return None;}
        let mut active:BTreeMap<usize,Vec<usize>>=inside.iter().enumerate().map(|(i,&v)|(i,vec![v])).collect();
        let mut inner=Vec::new();
        let mut cross=Vec::new();
        for (i,p) in pairs.iter().enumerate() {
            let [a,b]=p.scope;
            match (inside.binary_search(&a),inside.binary_search(&b)) {
                (Ok(_),Ok(_))=>{
                    active.insert(inside.len()+inner.len(),p.scope.to_vec());
                    inner.push(i);
                }
                (Ok(j),Err(_))=>cross.push((i,j,boundary.binary_search(&b).ok()?,true)),
                (Err(_),Ok(j))=>cross.push((i,j,boundary.binary_search(&a).ok()?,false)),
                _=>return None,
            }
        }
        let mut next=active.len();
        let mut steps=Vec::new();
        let (mut width,mut cells)=(0,0usize);
        for &v in order {
            let ids:Vec<_>=active.iter().filter(|(_,s)|s.contains(&v)).map(|(&i,_)|i).collect();
            let union:BTreeSet<_>=ids.iter().flat_map(|i|active[i].iter().copied()).collect();
            let union:Vec<_>=union.into_iter().collect();
            if union.is_empty() || union.len()>19 {return None;}
            let axis=union.binary_search(&v).ok()?;
            let w=union.len()-1;
            width=width.max(w);
            cells=cells.checked_add(1usize<<w)?;
            if cells>4_194_304 {return None;}
            let maps=ids.iter().map(|i|active[i].iter().map(|q|union.len()-1-union.binary_search(q).expect("registered scope")).collect()).collect();
            for i in &ids {active.remove(i);}
            let out=union.into_iter().filter(|&q|q!=v).collect();
            active.insert(next,out);next+=1;
            steps.push(Step{ids,maps,axis:w-axis,width:w});
        }
        if active.values().any(|s|!s.is_empty()) {return None;}
        Some(Self{boundary,inside,pairs:pairs.to_vec(),inner,cross,steps,final_ids:active.keys().copied().collect(),width,cells})
    }
    pub fn boundary(&self)->&[usize] {&self.boundary}
    pub fn width(&self)->usize {self.width}
    pub fn output_cells(&self)->usize {self.cells}
    pub fn incremental(&self)->Incremental<'_> { Incremental::new(self) }
    fn initial_values(&self,a:u64)->Option<Vec<Vec<u128>>> {
        self.initial_arithmetic(a,None)
    }
    fn initial_arithmetic(&self,a:u64,modulus:Option<u128>)->Option<Vec<Vec<u128>>> {
        if a>=1u64<<self.boundary.len() {return None;}
        let mut vals=vec![vec![1u128;2];self.inside.len()];
        for &(i,j,k,first) in &self.cross {
            let bit=((a>>(self.boundary.len()-1-k))&1) as usize;
            let t=self.pairs[i].values;
            for (v,x) in vals[j].iter_mut().enumerate() {
                let index=if first {2*v+bit} else {2*bit+v};
                *x=multiply(*x,t[index],modulus)?;
            }
        }
        vals.extend(self.inner.iter().map(|&i|self.pairs[i].values.to_vec()));
        Some(vals)
    }
    /// Schedule an unchanged set of distinct observations. Preserve the first
    /// address; optimize the predicted incremental output-cell count only.
    pub fn schedule(&self,queries:&[u64])->Option<QuerySchedule> {
        if queries.is_empty() || queries.len()>243 ||
            queries.iter().any(|&a|a>=1u64<<self.boundary.len()) ||
            queries.iter().collect::<BTreeSet<_>>().len()!=queries.len() {return None;}
        let deps=self.incremental().deps;
        let n=queries.len();
        let offset=self.inside.len()+self.inner.len();
        let mut costs=vec![vec![0i64;n];n];
        for (i,&a) in queries.iter().enumerate() {
            for (j,&b) in queries.iter().enumerate().skip(i+1) {
                let cost=self.steps.iter().enumerate().filter(|(k,_)|deps[offset+k]&(a^b)!=0)
                    .map(|(_,s)|1i64<<s.width).sum::<i64>();
                costs[i][j]=cost;costs[j][i]=cost;
            }
        }
        let score=|p:&[usize]|p.windows(2).map(|w|costs[w[0]][w[1]]).sum::<i64>();
        let original:Vec<_>=(0..n).collect();
        let baseline=score(&original);
        let mut pending:BTreeSet<_>=(1..n).collect();
        let mut path=vec![0];
        while !pending.is_empty() {
            let last=*path.last()?;
            let j=*pending.iter().min_by_key(|&&j|(costs[last][j],j))?;
            pending.remove(&j);path.push(j);
        }
        if baseline<score(&path) {path=original;}
        for _ in 0..9 {
            let mut best=(0,0,0);
            for i in 1..n.saturating_sub(1) {
                for j in i+1..n {
                    let mut d=costs[path[i-1]][path[j]]-costs[path[i-1]][path[i]];
                    if j+1<n {d+=costs[path[i]][path[j+1]]-costs[path[j]][path[j+1]];}
                    if d<best.0 {best=(d,i,j);}
                }
            }
            if best.0>=0 {break;}
            path[best.1..=best.2].reverse();
        }
        Some(QuerySchedule{original_cells:baseline,scheduled_cells:score(&path),
            order:path.iter().map(|&i|queries[i]).collect()})
    }
    /// Preselect intermediate messages for a known query sequence under a
    /// scalar-slot cap. Final scalar outputs are never admitted.
    pub fn message_bank(&self,queries:&[u64],cap:usize)->Option<MessageBank<'_>> {
        if queries.is_empty() || queries.len()>485 || cap>262_144 ||
            queries.iter().any(|&a|a>=1u64<<self.boundary.len()) {return None;}
        let deps=self.incremental().deps;
        let offset=self.inside.len()+self.inner.len();
        let mut candidates=Vec::new();
        for (k,s) in self.steps.iter().enumerate() {
            let id=offset+k;
            if self.final_ids.contains(&id) {continue;}
            let mut counts=BTreeMap::<u64,usize>::new();
            for &a in queries {*counts.entry(a&deps[id]).or_default()+=1;}
            for (a,count) in counts {
                if count>1 {candidates.push((std::cmp::Reverse(count),1usize<<s.width,id,a));}
            }
        }
        candidates.sort_unstable();
        let mut remaining=cap;
        let mut admitted=BTreeSet::new();
        for (_,size,id,a) in candidates {
            if size<=remaining {admitted.insert((id,a));remaining-=size;}
        }
        Some(MessageBank{plan:self,deps,admitted,cache:BTreeMap::new(),capacity:cap-remaining})
    }
    /// The most significant assignment bit is the first sorted boundary address.
    pub fn play(&self,a:u64)->Option<u128> {
        self.play_arithmetic(a,None)
    }
    /// Exact residue in a caller-supplied bounded ring. No CRT reconstruction claim.
    pub fn play_mod(&self,a:u64,p:u128)->Option<u128> {
        if !valid_modulus(p) {return None;}
        self.play_arithmetic(a,Some(p))
    }
    fn play_arithmetic(&self,a:u64,modulus:Option<u128>)->Option<u128> {
        let mut vals=self.initial_arithmetic(a,modulus)?;
        for s in &self.steps {
            let out=s.eval_arithmetic(&vals,modulus)?;
            for &i in &s.ids {vals[i]=Vec::new();}
            vals.push(out);
        }
        self.final_ids.iter().try_fold(1u128,|a,&i|multiply(a,*vals[i].first()?,modulus))
    }
}

/// Exact cutset conditioning: retain all assignments of the cut variables.
/// The caller supplies an order for the remaining interior vertices.
/// Width, cut length and total output-cell work are explicitly capped.
const DEFAULT_CUTSET_CELL_CAP:usize=16_000_000;
const MAX_STREAMED_CUTSET_CELL_CAP:usize=1_000_000_000;
const MAX_BRANCH_LEDGER_BRANCHES:usize=4096;
const BRANCH_LEDGER_MAGIC:&[u8]=b"CIPC203-CUTSET-LEDGER-V1\\0";

fn digest32(data:&[u8])->[u8;32] {
    let hex=crate::sha256::hash_bytes(data);
    std::array::from_fn(|i|u8::from_str_radix(&hex[2*i..2*i+2],16).expect("SHA-256 hex"))
}

fn cutset_fingerprint(pairs:&[Pair],order:&[usize],cut:&[usize])->[u8;32] {
    let mut bytes=Vec::new();
    bytes.extend_from_slice(b"CIPC203-CUTSET-PLAN-V1\\0");
    bytes.extend_from_slice(&(pairs.len() as u64).to_le_bytes());
    for pair in pairs {
        for address in pair.scope {bytes.extend_from_slice(&(address as u64).to_le_bytes());}
        for value in pair.values {bytes.extend_from_slice(&value.to_le_bytes());}
    }
    for addresses in [order,cut] {
        bytes.extend_from_slice(&(addresses.len() as u64).to_le_bytes());
        for &address in addresses {bytes.extend_from_slice(&(address as u64).to_le_bytes());}
    }
    digest32(&bytes)
}

/// A compiled cutset plan. Streamed plans never allocate all branch outputs.
pub struct CutsetPlan {
    boundary:Vec<usize>,
    cut:Vec<usize>,
    inner:ConditionalPlan,
    fixed:Vec<Pair>,
    cells:usize,
    fingerprint:[u8;32],
}
impl CutsetPlan {
    /// Compatibility path: retain the original 16-million-cell aggregate cap.
    pub fn compile(pairs:&[Pair],order:&[usize],cut:&[usize])->Option<Self> {
        Self::compile_with_limits(pairs,order,cut,4_194_304,DEFAULT_CUTSET_CELL_CAP)
    }

    /// Compile a plan whose branches will be executed and checkpointed separately.
    /// The inner elimination width remains at most 16. max_branch_cells limits
    /// each PLAY; max_total_cells limits branch work without allocating that total.
    pub fn compile_streamed(
        pairs:&[Pair],order:&[usize],cut:&[usize],
        max_branch_cells:usize,max_total_cells:usize
    )->Option<Self> {
        if max_branch_cells==0 || max_branch_cells>4_194_304 ||
            max_total_cells==0 || max_total_cells>MAX_STREAMED_CUTSET_CELL_CAP {
            return None;
        }
        Self::compile_with_limits(pairs,order,cut,max_branch_cells,max_total_cells)
    }

    fn compile_with_limits(
        pairs:&[Pair],order:&[usize],cut:&[usize],
        max_branch_cells:usize,max_total_cells:usize
    )->Option<Self> {
        if pairs.is_empty() || pairs.len()>8192 || order.is_empty() ||
            cut.len()>12 || order.len().checked_add(cut.len())?>48 {return None;}
        let interior:BTreeSet<_>=order.iter().chain(cut).copied().collect();
        if interior.len()!=order.len()+cut.len() || interior.contains(&0) {return None;}
        let remaining:BTreeSet<_>=order.iter().copied().collect();
        let mut boundary=BTreeSet::new();
        let mut active=Vec::new();
        let mut fixed=Vec::new();
        for pair in pairs {
            let [a,b]=pair.scope;
            if a==0 || a>=b || (!interior.contains(&a)&&!interior.contains(&b)) {return None;}
            boundary.extend(pair.scope.into_iter().filter(|v|!interior.contains(v)));
            if pair.scope.iter().any(|v|remaining.contains(v)) {active.push(*pair);}
            else {fixed.push(*pair);}
        }
        if boundary.len()>48 {return None;}
        let inner=ConditionalPlan::compile(&active,order)?;
        let branch_cells=inner.output_cells();
        let cells=branch_cells.checked_mul(1usize<<cut.len())?;
        if inner.width()>16 || branch_cells>max_branch_cells || cells>max_total_cells {return None;}
        let fingerprint=cutset_fingerprint(pairs,order,cut);
        Some(Self{boundary:boundary.into_iter().collect(),cut:cut.to_vec(),inner,fixed,cells,fingerprint})
    }

    pub fn boundary(&self)->&[usize] {&self.boundary}
    pub fn width(&self)->usize {self.inner.width()}
    pub fn output_cells(&self)->usize {self.cells}
    pub fn branch_output_cells(&self)->usize {self.inner.output_cells()}
    pub fn branches(&self)->usize {1usize<<self.cut.len()}
    pub fn play(&self,a:u64)->Option<u128> {self.play_arithmetic(a,None)}
    pub fn play_mod(&self,a:u64,p:u128)->Option<u128> {
        if !valid_modulus(p) {return None;}
        self.play_arithmetic(a,Some(p))
    }
    /// Evaluate exactly one cut assignment. Branch IDs follow the supplied cut order,
    /// with the first cut variable as the most significant branch bit.
    pub fn play_branch(&self,a:u64,branch:usize)->Option<u128> {
        self.play_branch_arithmetic(a,branch,None)
    }
    /// Evaluate one branch in a bounded modular ring.
    pub fn play_mod_branch(&self,a:u64,branch:usize,p:u128)->Option<u128> {
        if !valid_modulus(p) {return None;}
        self.play_branch_arithmetic(a,branch,Some(p))
    }
    fn play_branch_arithmetic(&self,a:u64,branch:usize,p:Option<u128>)->Option<u128> {
        if a>=1u64<<self.boundary.len() || branch>=self.branches() {return None;}
        let bit=|v:usize|->Option<usize>{
            if let Ok(j)=self.boundary.binary_search(&v) {
                Some(((a>>(self.boundary.len()-1-j))&1) as usize)
            } else {
                let j=self.cut.iter().position(|&q|q==v)?;
                Some((branch>>(self.cut.len()-1-j))&1)
            }
        };
        let mut weight=1;
        for f in &self.fixed {
            weight=multiply(weight,f.values[2*bit(f.scope[0])?+bit(f.scope[1])?],p)?;
        }
        if weight==0 {return Some(0);}
        let inner_a=self.inner.boundary().iter().try_fold(
            0u64,|x,&v|Some(2*x+bit(v)? as u64)
        )?;
        let y=self.inner.play_arithmetic(inner_a,p)?;
        multiply(weight,y,p)
    }
    fn play_arithmetic(&self,a:u64,p:Option<u128>)->Option<u128> {
        if self.cells>DEFAULT_CUTSET_CELL_CAP || a>=1u64<<self.boundary.len() {return None;}
        let mut total=0;
        for branch in 0..self.branches() {
            total=add(total,self.play_branch_arithmetic(a,branch,p)?,p)?;
        }
        Some(total)
    }
    /// Compute the next missing branch and store its exact result in the ledger.
    pub fn run_next_branch(&self,ledger:&mut BranchLedger)->Option<usize> {
        if ledger.fingerprint!=self.fingerprint ||
            ledger.values.len()!=self.branches() ||
            ledger.assignment>=1u64<<self.boundary.len() {
            return None;
        }
        let branch=ledger.next_pending()?;
        let value=match ledger.modulus {
            Some(p)=>self.play_mod_branch(ledger.assignment,branch,u128::from(p))?,
            None=>self.play_branch(ledger.assignment,branch)?,
        };
        ledger.record(branch,value)?;
        Some(branch)
    }
}


/// Restartable, branch-addressed results for one immutable cutset query.
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct BranchLedger {
    fingerprint:[u8;32],
    assignment:u64,
    modulus:Option<u32>,
    values:Vec<Option<u128>>,
}
impl BranchLedger {
    pub fn new(plan:&CutsetPlan,assignment:u64,modulus:Option<u32>)->Option<Self> {
        if assignment>=1u64<<plan.boundary.len() ||
            modulus.is_some_and(|p|!valid_modulus(u128::from(p))) {
            return None;
        }
        Some(Self{
            fingerprint:plan.fingerprint,
            assignment,
            modulus,
            values:vec![None;plan.branches()],
        })
    }
    pub fn branch_count(&self)->usize {self.values.len()}
    pub fn completed(&self)->usize {self.values.iter().filter(|v|v.is_some()).count()}
    pub fn next_pending(&self)->Option<usize> {self.values.iter().position(Option::is_none)}
    pub fn record(&mut self,branch:usize,value:u128)->Option<()> {
        let slot=self.values.get_mut(branch)?;
        if slot.is_some() || self.modulus.is_some_and(|p|value>=u128::from(p)) {return None;}
        *slot=Some(value);
        Some(())
    }
    /// Returns a total only after every branch has been recorded exactly once.
    pub fn total(&self)->Option<u128> {
        let mut total=0u128;
        for value in &self.values {
            let value=(*value)?;
            total=if let Some(p)=self.modulus {
                (total+value)%u128::from(p)
            } else {
                total.checked_add(value)?
            };
        }
        Some(total)
    }
    /// Binary checkpoint with a trailing SHA-256 digest; no JSON or float encoding.
    pub fn checkpoint_bytes(&self)->Vec<u8> {
        let mut out=Vec::new();
        out.extend_from_slice(BRANCH_LEDGER_MAGIC);
        out.extend_from_slice(&self.fingerprint);
        out.extend_from_slice(&self.assignment.to_le_bytes());
        out.extend_from_slice(&self.modulus.unwrap_or(0).to_le_bytes());
        let count=u32::try_from(self.values.len()).expect("bounded branch count");
        out.extend_from_slice(&count.to_le_bytes());
        for value in &self.values {
            match value {
                Some(value)=>{
                    out.push(1);
                    out.extend_from_slice(&value.to_le_bytes());
                }
                None=>{
                    out.push(0);
                    out.extend_from_slice(&0u128.to_le_bytes());
                }
            }
        }
        let digest=crate::sha256::hash_bytes(&out);
        out.extend_from_slice(digest.as_bytes());
        out
    }
    /// Restore only if the payload digest, plan fingerprint, and branch shape match.
    pub fn restore(plan:&CutsetPlan,bytes:&[u8])->Option<Self> {
        const DIGEST_LEN:usize=64;
        if bytes.len()<BRANCH_LEDGER_MAGIC.len()+32+8+4+4+DIGEST_LEN {return None;}
        let payload_len=bytes.len().checked_sub(DIGEST_LEN)?;
        let (payload,digest)=bytes.split_at(payload_len);
        if crate::sha256::hash_bytes(payload).as_bytes()!=digest {return None;}
        if !payload.starts_with(BRANCH_LEDGER_MAGIC) {return None;}
        let mut at=BRANCH_LEDGER_MAGIC.len();
        let fingerprint:[u8;32]=payload.get(at..at+32)?.try_into().ok()?;
        at+=32;
        let assignment=u64::from_le_bytes(payload.get(at..at+8)?.try_into().ok()?);
        at+=8;
        let raw_modulus=u32::from_le_bytes(payload.get(at..at+4)?.try_into().ok()?);
        at+=4;
        let modulus=if raw_modulus==0 {None} else {
            if !valid_modulus(u128::from(raw_modulus)) {return None;}
            Some(raw_modulus)
        };
        let raw_count=u32::from_le_bytes(payload.get(at..at+4)?.try_into().ok()?);
        at+=4;
        let count=usize::try_from(raw_count).ok()?;
        if count==0 || count>MAX_BRANCH_LEDGER_BRANCHES || count.count_ones()!=1 ||
            count!=plan.branches() || fingerprint!=plan.fingerprint ||
            assignment>=1u64<<plan.boundary.len() {
            return None;
        }
        if payload.len()!=at.checked_add(count.checked_mul(17)?)? {return None;}
        let mut values=Vec::with_capacity(count);
        for _ in 0..count {
            let state=*payload.get(at)?;
            let value=u128::from_le_bytes(payload.get(at+1..at+17)?.try_into().ok()?);
            at+=17;
            match state {
                0 if value==0=>values.push(None),
                1 if modulus.map_or(true,|p|value<u128::from(p))=>values.push(Some(value)),
                _=>return None,
            }
        }
        Some(Self{fingerprint,assignment,modulus,values})
    }
}

/// Stateful cache of exact intermediate functions, tied to one immutable plan.
/// A failed arithmetic operation invalidates the whole state before another PLAY.
pub struct Incremental<'a> {
    plan:&'a ConditionalPlan,
    deps:Vec<u64>,
    vals:Vec<Vec<u128>>,
    last:Option<u64>,
}
#[derive(Debug,Default,Eq,PartialEq)]
pub struct QueryWork {
    pub leaf_updates:usize,
    pub step_updates:usize,
    pub output_cells:usize,
}
impl<'a> Incremental<'a> {
    fn new(plan:&'a ConditionalPlan)->Self {
        let leaves=plan.inside.len()+plan.inner.len();
        let mut deps=vec![0u64;leaves];
        for &(_,j,k,_) in &plan.cross {
            deps[j]|=1u64<<(plan.boundary.len()-1-k);
        }
        for step in &plan.steps {
            deps.push(step.ids.iter().fold(0,|a,&i|a|deps[i]));
        }
        let vals=vec![Vec::new();deps.len()];
        Self{plan,deps,vals,last:None}
    }
    pub fn cached_slots(&self)->usize {self.vals.iter().map(Vec::len).sum()}
    pub fn play(&mut self,a:u64)->Option<(u128,QueryWork)> {
        // Clear the validity flag before doing any checked work.
        let old=self.last.take();
        let g=self.plan;
        if a>=1u64<<g.boundary.len() {return None;}
        let cold=old.is_none();
        let delta=old.map_or(0,|v|v^a);
        let dirty=|i:usize|cold || self.deps[i]&delta!=0;
        let mut work=QueryWork::default();
        for j in 0..g.inside.len() {
            if dirty(j) {
                self.vals[j]=vec![1,1];
                work.leaf_updates+=1;
            }
        }
        for &(i,j,k,first) in &g.cross {
            if !dirty(j) {continue;}
            let bit=((a>>(g.boundary.len()-1-k))&1) as usize;
            for (v,x) in self.vals[j].iter_mut().enumerate() {
                let index=if first {2*v+bit} else {2*bit+v};
                *x=x.checked_mul(g.pairs[i].values[index])?;
            }
        }
        let offset=g.inside.len();
        if cold {
            for (j,&i) in g.inner.iter().enumerate() {
                self.vals[offset+j]=g.pairs[i].values.to_vec();
            }
        }
        let offset=offset+g.inner.len();
        for (j,s) in g.steps.iter().enumerate() {
            if dirty(offset+j) {
                self.vals[offset+j]=s.eval(&self.vals)?;
                work.step_updates+=1;
                work.output_cells+=1usize<<s.width;
            }
        }
        let result=g.final_ids.iter().try_fold(1u128,|v,&i|v.checked_mul(*self.vals[i].first()?))?;
        self.last=Some(a);
        Some((result,work))
    }
}

/// Predicted cell costs exclude the cold first query and the reverse journey.
#[derive(Debug,Eq,PartialEq)]
pub struct QuerySchedule {
    pub order:Vec<u64>,
    pub original_cells:i64,
    pub scheduled_cells:i64,
}
/// Bound to one immutable plan. Keys use only the bits on which a message
/// depends; successful messages are valid independently of query order.
pub struct MessageBank<'a> {
    plan:&'a ConditionalPlan,
    deps:Vec<u64>,
    admitted:BTreeSet<(usize,u64)>,
    cache:BTreeMap<(usize,u64),Vec<u128>>,
    capacity:usize,
}
#[derive(Debug,Default,Eq,PartialEq)]
pub struct MessageWork {
    pub hits:usize,
    pub computed_steps:usize,
    pub output_cells:usize,
}
impl MessageBank<'_> {
    pub fn reserved_slots(&self)->usize {self.capacity}
    pub fn cached_slots(&self)->usize {self.cache.values().map(Vec::len).sum()}
    pub fn play(&mut self,a:u64)->Option<(u128,MessageWork)> {
        let g=self.plan;
        let mut vals=g.initial_values(a)?;
        let mut work=MessageWork::default();
        for s in &g.steps {
            let key=(vals.len(),a&self.deps[vals.len()]);
            let out=if let Some(v)=self.cache.get(&key) {
                work.hits+=1;v.clone()
            } else {
                let v=s.eval(&vals)?;
                work.computed_steps+=1;work.output_cells+=v.len();
                if self.admitted.contains(&key) {self.cache.insert(key,v.clone());}
                v
            };
            for &i in &s.ids {vals[i]=Vec::new();}
            vals.push(out);
        }
        let result=g.final_ids.iter().try_fold(1u128,|v,&i|v.checked_mul(*vals[i].first()?))?;
        Some((result,work))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn incremental_forward_reverse_and_failure_reset() {
        let pairs=[
            Pair{scope:[1,2],values:[2,3,5,7]},
            Pair{scope:[1,3],values:[1,4,2,3]},
            Pair{scope:[2,4],values:[3,2,1,5]},
            Pair{scope:[2,5],values:[2,1,5,4]},
        ];
        let g=ConditionalPlan::compile(&pairs,&[1,2]).unwrap();
        let mut cache=g.incremental();
        let mut saved=0;
        for a in [0,1,3,2,6,7,5,4,5,7,6,2,3,1,0] {
            let (v,w)=cache.play(a).unwrap();
            assert_eq!(Some(v),g.play(a));
            saved+=g.output_cells()-w.output_cells;
        }
        assert!(saved>0);
        assert_eq!(cache.play(0),Some((g.play(0).unwrap(),QueryWork::default())));
        assert!(cache.play(8).is_none());
        let (_,w)=cache.play(0).unwrap();
        assert_eq!(w.output_cells,g.output_cells());
        let overflow=[Pair{scope:[1,2],values:[1,u128::MAX,1,u128::MAX]}];
        let p=ConditionalPlan::compile(&overflow,&[1]).unwrap();
        let mut c=p.incremental();
        assert_eq!(c.play(0).unwrap().0,2);
        assert!(c.play(1).is_none());
        assert_eq!(c.play(0).unwrap().0,2);
    }

    #[test]
    fn scheduled_projected_messages_and_caps() {
        let pairs=[
            Pair{scope:[1,2],values:[2,3,5,7]},
            Pair{scope:[1,3],values:[1,4,2,3]},
            Pair{scope:[2,4],values:[3,2,1,5]},
            Pair{scope:[2,5],values:[2,1,5,4]},
        ];
        let g=ConditionalPlan::compile(&pairs,&[1,2]).unwrap();
        let q=[0,1,3,2,6,7,5,4];
        let p=g.schedule(&q).unwrap();
        assert_eq!(p.order[0],q[0]);
        assert_eq!(p.order.iter().copied().collect::<BTreeSet<_>>(),q.into_iter().collect());
        assert!(p.scheduled_cells<=p.original_cells);
        let mut seq=p.order.clone();
        seq.extend(p.order[..p.order.len()-1].iter().rev());
        let mut inc=g.incremental();
        let mut count=0i64;
        for &a in &seq {let (v,w)=inc.play(a).unwrap();assert_eq!(Some(v),g.play(a));count+=w.output_cells as i64;}
        assert_eq!(count,g.output_cells() as i64+2*p.scheduled_cells);
        for cap in [0,2,16,262144] {
            let mut bank=g.message_bank(&seq,cap).unwrap();
            let mut hits=0;
            for &a in &seq {
                let (v,w)=bank.play(a).unwrap();
                assert_eq!(Some(v),g.play(a));
                assert!(w.computed_steps>0);
                hits+=w.hits;
                assert!(bank.cached_slots()<=bank.reserved_slots());
                assert!(bank.reserved_slots()<=cap);
            }
            assert_eq!(hits>0,cap>0);
            assert!(bank.play(8).is_none());
        }
        assert!(g.schedule(&[0,0]).is_none());
        assert!(g.schedule(&[8]).is_none());
        assert!(g.message_bank(&q,262145).is_none());
    }

    #[test]
    fn cutset_exact_modular_and_refusals() {
        let pairs=[
            Pair{scope:[1,2],values:[2,3,5,7]},
            Pair{scope:[1,3],values:[1,4,2,3]},
            Pair{scope:[2,4],values:[3,2,1,5]},
            Pair{scope:[2,5],values:[2,1,5,4]},
        ];
        let direct=ConditionalPlan::compile(&pairs,&[1,2]).unwrap();
        let cut=CutsetPlan::compile(&pairs,&[1],&[2]).unwrap();
        assert_eq!(cut.boundary(),direct.boundary());
        assert_eq!(cut.branches(),2);
        for a in 0..8 {
            let expected=direct.play(a).unwrap();
            assert_eq!(cut.play(a),Some(expected));
            let mut exact=BranchLedger::new(&cut,a,None).unwrap();
            while cut.run_next_branch(&mut exact).is_some() {}
            assert_eq!(exact.total(),Some(expected));
            for p in [2u32,3,65_521,4_294_967_291] {
                assert_eq!(cut.play_mod(a,u128::from(p)),Some(expected%u128::from(p)));
                assert_eq!(direct.play_mod(a,u128::from(p)),Some(expected%u128::from(p)));
                let mut modular=BranchLedger::new(&cut,a,Some(p)).unwrap();
                while cut.run_next_branch(&mut modular).is_some() {}
                assert_eq!(modular.total(),Some(expected%u128::from(p)));
            }
        }
        assert!(cut.play(8).is_none());
        assert!(cut.play_mod(0,1).is_none());
        assert!(cut.play_mod(0,u128::MAX).is_none());
        assert!(CutsetPlan::compile(&pairs,&[1],&[1]).is_none());
        let large=[Pair{scope:[1,2],values:[u128::MAX;4]},
                   Pair{scope:[1,3],values:[2;4]}];
        let c=CutsetPlan::compile(&large,&[1],&[2]).unwrap();
        assert!(c.play(0).is_none());
        for p in [2,3,65_521,4_294_967_291] {
            assert_eq!(c.play_mod(0,p),Some(8*(u128::MAX%p)%p));
        }
    }

    #[test]
    fn streamed_256_branch_cutset_is_resumable_and_source_bound() {
        let mut pairs=Vec::new();
        for base in [1usize,18] {
            for a in base..base+17 {
                for b in a+1..base+17 {
                    pairs.push(Pair{scope:[a,b],values:[1;4]});
                }
            }
        }
        // Eight cut variables meet the first clique only at its final vertex.
        for cut in 35..=42 {
            pairs.push(Pair{scope:[17,cut],values:[1;4]});
        }
        let order:Vec<_>=(1..=34).collect();
        let cut:Vec<_>=(35..=42).collect();
        assert!(CutsetPlan::compile(&pairs,&order,&cut).is_none());
        let plan=CutsetPlan::compile_streamed(
            &pairs,&order,&cut,300_000,70_000_000
        ).unwrap();
        assert_eq!(plan.branches(),256);
        assert_eq!(plan.width(),16);
        assert!(plan.branch_output_cells()<=300_000);
        assert!(plan.output_cells()>DEFAULT_CUTSET_CELL_CAP);
        assert!(plan.play(0).is_none());
        assert_eq!(plan.play_branch(0,0),Some(1u128<<34));
        assert_eq!(plan.play_branch(0,255),Some(1u128<<34));
        assert!(plan.play_branch(0,256).is_none());

        let mut ledger=BranchLedger::new(&plan,0,None).unwrap();
        assert_eq!(ledger.branch_count(),256);
        assert_eq!(plan.run_next_branch(&mut ledger),Some(0));
        assert_eq!(ledger.completed(),1);
        assert_eq!(ledger.total(),None);
        let checkpoint=ledger.checkpoint_bytes();
        let mut resumed=BranchLedger::restore(&plan,&checkpoint).unwrap();
        assert_eq!(resumed.completed(),1);
        assert_eq!(plan.run_next_branch(&mut resumed),Some(1));
        assert_eq!(resumed.completed(),2);
        assert_eq!(resumed.total(),None);
        let mut corrupted=checkpoint.clone();
        let changed=corrupted.len()/2;
        corrupted[changed]^=1;
        assert!(BranchLedger::restore(&plan,&corrupted).is_none());

        let mut altered=pairs.clone();
        altered[0].values=[1,2,1,2];
        let other=CutsetPlan::compile_streamed(
            &altered,&order,&cut,300_000,70_000_000
        ).unwrap();
        assert!(BranchLedger::restore(&other,&checkpoint).is_none());
        assert_eq!(plan.run_next_branch(&mut resumed),Some(2));
    }

    #[test]
    fn conditional_chain_and_refusals() {
        let pairs:Vec<_>=(1..=16).map(|i|Pair{scope:[i,i+1],values:[2,3,5,7]}).collect();
        let order:Vec<_>=(1..=16).collect();
        let g=ConditionalPlan::compile(&pairs,&order).unwrap();
        assert_eq!(g.boundary(),&[17]);
        assert_eq!((g.width(),g.output_cells()),(1,31));
        let mut expect=[1u128;2];
        for _ in 0..16 {expect=[2*expect[0]+5*expect[1],3*expect[0]+7*expect[1]];}
        assert_eq!([g.play(0).unwrap(),g.play(1).unwrap()],expect);
        assert!(g.play(2).is_none());
        assert!(ConditionalPlan::compile(&pairs,&[1,1]).is_none());
        assert!(ConditionalPlan::compile(&pairs,&[17]).is_none());
        let p=Pair{scope:[1,2],values:[u128::MAX;4]};
        let q=Pair{scope:[1,3],values:[2;4]};
        assert!(ConditionalPlan::compile(&[p,q],&[1]).unwrap().play(0).is_none());
    }
}
