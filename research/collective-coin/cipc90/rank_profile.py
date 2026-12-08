#!/usr/bin/env python3
"""CIPC90 separate rank diagnostic, not a solver or a change to scoring.
For a pairwise factor graph, every original factor absorbed by a bucket
touches an eliminated variable. Condition all eliminated variables E:
the resulting term factors over the remaining individual variables.
Thus every bipartition of the bucket output has rank <= 2^|E|.
A modular minor of that rank proves equality over Q.
"""
import hashlib,json,math,pathlib,random,sys,time
import numpy as np
P=pathlib.Path
sys.path.insert(0,str(P(__file__).resolve().parent.parent/"cipc89-audit"))
from structure import parse,extract,order
PRIME=2147483647
def rank_mod(a):
    a=np.array(a,dtype=np.uint64,copy=True,order="C")
    r=0;p=np.uint64(PRIME)
    for j in range(a.shape[1]):
        hits=np.flatnonzero(a[r:,j])
        if not len(hits):continue
        k=r+int(hits[0])
        if k!=r:a[[r,k]]=a[[k,r]]
        a[r,j:]=a[r,j:]*np.uint64(pow(int(a[r,j]),-1,PRIME))%p
        if r+1<a.shape[0]:
            block=a[r+1:,j:]
            term=block[:,0,None]*a[r,None,j:]%p
            block[:]=(block+p-term)%p
        r+=1
        if r==a.shape[0]:break
    return r

def rank_scope(t,scope,left):
    left=tuple(sorted(left));right=tuple(v for v in scope if v not in left)
    perm=[scope.index(v) for v in left+right]
    a=t.transpose(perm).reshape(1<<len(left),1<<len(right))
    return rank_mod(a)

def profile(case):
    path=P("inputs")/(case["id"]+".cnf")
    assert hashlib.sha256(path.read_bytes()).hexdigest()==case["sha256"]
    n,clauses=parse(path);core,reason=extract(n,clauses);assert core is not None,reason
    vertices,fs,blocks,free=core
    assert all(len(s)<=2 for s,t in fs)
    seq,w,entry_work=order(vertices,fs);assert w<=20
    # Each bucket carries an explicit source-edge inventory. No supplied
    # generator decomposition or candidate count enters the factor arithmetic.
    sources=[set(s) for s,t in fs]
    factors=[(tuple(s),np.array(t,dtype=np.uint64).reshape((2,)*len(s),order="F"),frozenset(),frozenset([i])) for i,(s,t) in enumerate(fs)]
    records=[];scalar=pow(2,free,PRIME)
    rng=random.Random(int(case["sha256"][:16],16))
    for v in seq:
        hit=[f for f in factors if v in f[0]];factors=[f for f in factors if v not in f[0]]
        if not hit:scalar=scalar*2%PRIME;continue
        scope=tuple(sorted(set().union(*(set(f[0]) for f in hit))))
        eliminated=frozenset([v]).union(*(f[2] for f in hit))
        source=frozenset().union(*(f[3] for f in hit))
        assert all(sources[i]&eliminated for i in source)
        keep=tuple(x for x in scope if x!=v)
        assert not(set(keep)&eliminated)
        joint=np.ones((2,)*len(scope),dtype=np.uint64)
        for s,t,_,_ in hit:
            joint*=t.reshape(tuple(2 if u in s else 1 for u in scope))
            np.remainder(joint,PRIME,out=joint)
        axis=scope.index(v)
        t=(np.take(joint,0,axis=axis)+np.take(joint,1,axis=axis))%PRIME
        del joint
        # For all outputs, record the proven rank upper bound. For factors
        # with 8+ axes also evaluate two balanced modular matrix ranks.
        k=len(keep);upper=1<<min(k//2,len(eliminated))
        row=dict(v=v,scope=list(keep),width=k,eliminated=len(eliminated),absorbed_sources=len(source),balanced_rank_upper=upper,ranks=[])
        if k>=8:
            halves=[keep[:k//2],tuple(sorted(rng.sample(list(keep),k//2)))]
            for left in halves:
                t0=time.monotonic_ns();rank=rank_scope(t,keep,left);ns=time.monotonic_ns()-t0
                assert rank<=upper
                row["ranks"].append(dict(left=list(left),rank_mod_p=rank,upper=upper,rational_rank_exact=rank if rank==upper else None,elapsed_ns=ns))
        records.append(row)
        factors.append((keep,t,eliminated,source))
    source_ids=set()
    for s,t,e,src in factors:
        assert not s and not(source_ids&src)
        source_ids.update(src);scalar=scalar*int(t)%PRIME
    assert source_ids==set(range(len(sources)))
    assert scalar==int(case["expected"])%PRIME
    largest=max(records,key=lambda r:r["width"])
    print(f"CIPC90_RANK|id={case['id']}|width={w}|largest_eliminated={largest['eliminated']}|rank_upper={largest['balanced_rank_upper']}|ranks={[x['rank_mod_p'] for x in largest['ranks']]}|full_count_mod=EXACT",flush=True)
    return dict(id=case["id"],input_sha256=case["sha256"],prime=PRIME,order=seq,entry_work=entry_work,records=records)

def main():
    assert rank_mod(np.array([[1,2,3],[2,4,6],[1,0,1]],dtype=np.uint64))==2
    assert rank_mod(np.eye(16,dtype=np.uint64))==16
    out=[]
    for c in json.loads(P("inputs/MANIFEST.json").read_text()):
        if c["w"] in (20,28):out.append(profile(c))
    P("rank-profile.json").write_text(json.dumps(out,indent=2)+"\n")
if __name__=="__main__":main()
