#!/usr/bin/env python3
"""CIPC95: bounded exact rank minors from latent sums, no full larger solves.
All numerical calculations are integer residues. A nonsingular minor modulo p
certifies the same lower bound over Q. A cap-limited sample is not a rank upper
bound and a deficient sample is not proof of a compressible tensor.
"""
import hashlib,json,math,pathlib,random,sys
import numpy as np
P=pathlib.Path
sys.path.insert(0,str(P(__file__).resolve().parent.parent/"cipc89-audit"))
from structure import parse,extract,order
PRIME=65521
CAP=256
LATENT_CAP=14

def rank_mod(a):
    a=np.array(a,dtype=np.uint64,copy=True);r=0;p=np.uint64(PRIME)
    for j in range(a.shape[1]):
        hits=np.flatnonzero(a[r:,j])
        if not len(hits):continue
        q=r+int(hits[0])
        if q!=r:a[[q,r]]=a[[r,q]]
        a[r,j:]=a[r,j:]*np.uint64(pow(int(a[r,j]),-1,PRIME))%p
        if r+1<a.shape[0]:
            block=a[r+1:,j:]
            block[:]=(block+p-block[:,0,None]*a[r,None,j:]%p)%p
        r+=1
        if r==a.shape[0]:break
    return r

def matching(side,latent,fs):
    # Maximum bipartite matching; Konig's theorem gives a vertex cover of
    # this cardinality. Conditioning the cover factors the side matrix.
    adj={a:sorted({b for s,t in fs if a in s for b in s if b in latent}) for a in side}
    owner={}
    def augment(a,seen):
        for b in adj[a]:
            if b in seen:continue
            seen.add(b)
            if b not in owner or augment(owner[b],seen):
                owner[b]=a;return True
        return False
    return sum(augment(a,set()) for a in side)

def factor_sources(fs,seq):
    active=[(frozenset(s),frozenset(),frozenset([i])) for i,(s,t) in enumerate(fs) if s]
    for v in seq:
        hit=[f for f in active if v in f[0]]
        active=[f for f in active if v not in f[0]]
        if not hit:continue
        e=frozenset([v]).union(*(f[1] for f in hit))
        s=frozenset().union(*(f[0] for f in hit))-{v}
        source=frozenset().union(*(f[2] for f in hit))
        assert not e&s
        assert all(set(fs[i][0])<=e|s and set(fs[i][0])&e for i in source)
        yield v,tuple(sorted(s)),tuple(sorted(e)),[fs[i] for i in sorted(source)]
        if s:active.append((s,e,source))

def samples(n,cap,rng):
    return np.array(sorted(rng.sample(range(1<<n),min(1<<n,cap))),dtype=np.uint64)

def factors_parts(latent,left,right,fs,aa,bb):
    # L <= 2^14. Every source factor meets E and has arity <= 2.
    # Thus each factor is internal to E, or connects E to one retained side.
    z=np.arange(1<<len(latent),dtype=np.uint64)
    epos={v:i for i,v in enumerate(latent)}
    d=np.ones(len(z),dtype=np.uint64);support=np.ones(len(z),dtype=bool)
    unary={x:np.ones((2,len(z)),dtype=np.uint64) for x in left+right}
    for s,t in fs:
        vals=np.array([int(x)%PRIME for x in t],dtype=np.uint64)
        if all(x in epos for x in s):
            idx=sum(((z>>epos[x])&1)<<j for j,x in enumerate(s))
            support&=np.array([x!=0 for x in t],dtype=bool)[idx]
            d=d*vals[idx]%PRIME
        else:
            ext=[x for x in s if x not in epos]
            assert len(ext)==1 and len(s)==2
            x=ext[0];y=next(y for y in s if y!=x)
            idx=((z>>epos[y])&1)<<s.index(y)
            for b in (0,1):
                unary[x][b]=unary[x][b]*vals[idx|(b<<s.index(x))]%PRIME
    def side_matrix(side,rows):
        target=np.ones((len(rows),len(z)),dtype=np.uint64)
        for j,x in enumerate(side):
            np.multiply(target,unary[x][(rows>>j)&1],out=target)
            np.remainder(target,PRIME,out=target)
        return target
    u=side_matrix(left,aa);v=side_matrix(right,bb)
    return d,support,u,v

def minor(latent,left,right,fs,aa,bb):
    d,support,u,v=factors_parts(latent,left,right,fs,aa,bb)
    # Each summand < 2^32, at most 2^14 summands: uint64 matmul is exact.
    a=((u*d)%PRIME)@v.T%PRIME
    return a,int(support.sum())

def measure(scope,latent,fs,left,rng):
    right=tuple(v for v in scope if v not in left)
    natural=1<<min(len(latent),len(left),len(right))
    ma=matching(left,set(latent),fs);mb=matching(right,set(latent),fs)
    structural=1<<min(ma,mb)
    row=dict(left=list(left),right=list(right),natural_upper=natural,matching_upper=structural,
             matching_left=ma,matching_right=mb,lower=None,upper=min(natural,structural),exact_rank=None)
    if len(latent)>LATENT_CAP:
        row["status"]="HOLD_LATENT_CAP";return row
    n=min(CAP,2*row["upper"])
    aa=samples(len(left),n,rng);bb=samples(len(right),n,rng)
    a,support=minor(latent,left,right,fs,aa,bb)
    rank=rank_mod(a);upper=min(row["upper"],support)
    assert rank<=upper
    row.update(rows=[int(x) for x in aa],cols=[int(x) for x in bb],internal_nonzero_assignments=support,
               lower=rank,upper=upper,exact_rank=rank if rank==upper else None,
               status="EXACT_RANK" if rank==upper else "LOWER_BOUND_ONLY",
               minor_sha256=hashlib.sha256(a.astype("<u8").tobytes()).hexdigest())
    return row

def selftest():
    assert all(PRIME%d for d in range(2,math.isqrt(PRIME)+1))
    rng=random.Random(950043046721);checks=0
    for k in range(1,5):
        for _ in range(12):
            latent=tuple(range(k));left=(k,k+1);right=(k+2,k+3);vs=latent+left+right
            fs=[((i,),[rng.randrange(7) for _ in range(2)]) for i in latent]
            fs += [(s,[rng.randrange(7) for _ in range(4)]) for i in latent for j in vs if j>i and rng.randrange(2) for s in [(i,j)]]
            aa=bb=np.arange(4,dtype=np.uint64)
            mat,_=minor(latent,left,right,fs,aa,bb)
            brute=np.zeros((4,4),dtype=np.uint64)
            for a in range(4):
                for b in range(4):
                    brute[a,b]=sum(math.prod(t[sum(((w>>x)&1)<<i for i,x in enumerate(s))] for s,t in fs)
                                  for z in range(1<<k) for w in [z|(a<<k)|(b<<(k+2))])%PRIME
            assert np.array_equal(mat,brute)
            assert rank_mod(mat)<=1<<min(matching(left,set(latent),fs),matching(right,set(latent),fs))
            checks+=1
    assert rank_mod(np.eye(8,dtype=np.uint64))==8
    print(f"CIPC95_SELFTEST|brute_matrices={checks}|status=PASS",flush=True)

def profile(c,root,accepted,mode):
    path=root/(c["id"]+".cnf");assert hashlib.sha256(path.read_bytes()).hexdigest()==c["sha256"]
    n,cls=parse(path);assert(n,len(cls))==(c["n"],c["m"])
    core,reason=extract(n,cls);assert core is not None,reason
    vertices,fs,audit,free=core;assert all(len(s)<=2 for s,t in fs)
    idx={v:i+1 for i,v in enumerate(vertices)}
    edges=sorted({tuple(sorted((idx[s[0]],idx[s[1]]))) for s,t in fs if len(s)==2})
    graph=f"p tw {len(vertices)} {len(edges)}\n"+"".join(f"{u} {v}\n" for u,v in edges)
    assert hashlib.sha256(graph.encode()).hexdigest()==accepted["graph_sha256"]
    if mode=="optimal":seq=[vertices[i-1] for i in accepted["order"]];w=accepted["tw"]
    else:seq,w,_=order(vertices,fs)
    histories=list(factor_sources(fs,seq))
    assert max(len(s) for _,s,_,_ in histories)==w
    rows=[];seed=int(c["sha256"][:16],16)
    # Inspect every output of width >=8, but never form a full large table.
    for step,(v,s,e,source) in enumerate(histories):
        if len(s)<8:continue
        rng=random.Random(seed^step)
        lefts=[s[:len(s)//2],tuple(sorted(rng.sample(s,len(s)//2)))]
        splits=[measure(s,e,source,left,rng) for left in dict.fromkeys(lefts)]
        row=dict(step=step,variable=v,scope=list(s),latent=list(e),width=len(s),k=len(e),sources=len(source),splits=splits)
        rows.append(row)
        print(f"CIPC95_RANK|id={c['id']}|mode={mode}|step={step}|width={len(s)}|latent={len(e)}|ranks="+",".join(f"{r['lower']}/{r['upper']}/{r['natural_upper']}" for r in splits),flush=True)
    checked=[r for q in rows for r in q["splits"] if r["lower"] is not None]
    exact=[r for r in checked if r["exact_rank"] is not None]
    largest=max(rows,key=lambda x:x["width"],default=None)
    summary=dict(id=c["id"],mode=mode,tw=accepted["tw"],order_width=w,checked=len(checked),exact=len(exact),
                 natural_saturated=sum(r["lower"]==r["natural_upper"] for r in checked),
                 structural_reduction=sum(r["upper"]<r["natural_upper"] for q in rows for r in q["splits"]),
                 capped=sum(r["lower"] is None for q in rows for r in q["splits"]),
                 largest_width=largest["width"] if largest else None,largest_latent=largest["k"] if largest else None,
                 largest_bounds=[[r["lower"],r["upper"],r["natural_upper"]] for r in largest["splits"]] if largest else [])
    print("CIPC95_SUMMARY|"+json.dumps(summary,separators=(",",":")),flush=True)
    return dict(summary=summary,sha256=c["sha256"],prime=PRIME,seq=seq,records=rows)

def main():
    selftest()
    accepted=json.loads(P("research/collective-coin/cipc94/ACCEPTED-WIDTHS.json").read_text())["cases"]
    cid=sys.argv[1];a=next(a for a in accepted if a["id"]==cid)
    root=P("inputs" if a["w"]<=40 else "extension")
    c=next(c for c in json.loads((root/"MANIFEST.json").read_text()) if c["id"]==cid)
    out=[profile(c,root,a,mode) for mode in ("minfill","optimal")]
    P("rank-minors.json").write_text(json.dumps(out,separators=(",",":"))+"\n")
if __name__=="__main__":main()
