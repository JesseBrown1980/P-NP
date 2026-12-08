#!/usr/bin/env python3
"""CIPC90 independent CRT audit. No CIPC89 Rust source or counts in evaluation.
Uses independent scalar clause reconstruction from authenticated raw CNF, then
numpy uint64 residue contraction. The primary Rust solver remains unchanged.
"""
import hashlib,itertools,json,math,os,pathlib,sys,time
import numpy as np
P=pathlib.Path
sys.path.insert(0,str(P(__file__).resolve().parent.parent/"cipc89-audit"))
from structure import parse,extract
TARGET=23
BATCH=3

def primes_over(bound):
    # Deterministic proof of primality by trial division up to exact integer sqrt.
    product=1;out=[];p=(1<<31)-1
    while product<=bound:
        if all(p%d for d in range(3,math.isqrt(p)+1,2)):
            out.append(p);product*=p
        p-=2
    assert len(set(out))==len(out) and product>bound
    return out,product

def make_graph(vertices,fs):
    graph={v:set() for v in vertices}
    for s,_ in fs:
        for v in s:graph[v].update(set(s)-{v})
    return graph

def plan(graph,cut,style):
    cut=set(cut);a={v:ns-cut for v,ns in graph.items() if v not in cut}
    order=[];width=0;work=0
    while a:
        def key(v):
            ns=sorted(a[v]);d=len(ns)
            fill=sum(y not in a[x] for i,x in enumerate(ns) for y in ns[i+1:])
            if style==0:return d,fill,-v
            if style==1:return fill,d,-v
            return fill,d,v
        v=min(a,key=key);ns=a.pop(v);d=len(ns)
        order.append(v);width=max(width,d);work+=1<<d
        for u in ns:a[u].discard(v);a[u].update(ns-{u})
    return width,work,order

def best(graph,cut):
    return min((plan(graph,cut,s) for s in range(3)),key=lambda q:(q[0],q[1],q[2]))

def choose(vertices,fs,target):
    g=make_graph(vertices,fs);cut=[];width,work,order=best(g,cut)
    before=width
    while width>target:
        if len(cut)>=12:raise RuntimeError("cutset cap")
        _,_,v,order=min((q[0],q[1],v,q[2]) for v in vertices if v not in cut for q in [best(g,cut+[v])])
        cut.append(v);width,work,order=best(g,cut)
    return dict(cut=cut,order=order,width=width,entry_work=work,original_width=before)

def frozen_core(case):
    p=P("inputs")/(case["id"]+".cnf")
    assert hashlib.sha256(p.read_bytes()).hexdigest()==case["sha256"]
    n,cls=parse(p);assert n==case["n"] and len(cls)==case["m"]
    core,reason=extract(n,cls);assert core is not None,reason
    vs,fs,audit,free=core
    # Each factor is a nonnegative exact count, enumerated from its clauses.
    # Bound includes every residual assignment and all isolated variables.
    bound=(1<<(len(vs)+free))*math.prod(max(t) for _,t in fs)
    bound=min(bound,1<<n)
    return vs,fs,free,bound,len(audit)

def eval_core(vertices,fs,free,p,cut,order):
    # Last axis carries independent moduli. All operands are <2^31, so
    # every product <2^62 and every sum <2^32: uint64 cannot overflow.
    primes=np.array(p,dtype=np.uint64)
    assert all(2<=int(x)<1<<31 for x in p)
    raw=[(tuple(s),np.remainder(np.array(t,dtype=np.uint64)[:,None],primes).reshape((2,)*len(s)+(len(p),),order="F")) for s,t in fs]
    acc=np.zeros(len(p),dtype=np.uint64)
    for bits in itertools.product((0,1),repeat=len(cut)):
        fixed=dict(zip(cut,bits));factors=[]
        for s,a in raw:
            index=tuple(fixed.get(v,slice(None)) for v in s)+(slice(None),)
            keep=tuple(v for v in s if v not in fixed)
            factors.append((keep,a[index]))
        scalar=np.array([pow(2,free,q) for q in p],dtype=np.uint64)
        for v in order:
            hit=[(s,a) for s,a in factors if v in s]
            factors=[(s,a) for s,a in factors if v not in s]
            if not hit:
                np.remainder(scalar*2,primes,out=scalar);continue
            scope=tuple(sorted(set().union(*(set(s) for s,_ in hit))))
            assert len(scope)-1<=TARGET
            shape=(2,)*len(scope)+(len(p),)
            product=np.ones(shape,dtype=np.uint64)
            for s,a in hit:
                # All scopes sorted. Insert singleton axes to broadcast.
                view=a.reshape(tuple(2 if u in s else 1 for u in scope)+(len(p),))
                np.multiply(product,view,out=product)
                np.remainder(product,primes,out=product)
            axis=scope.index(v)
            res=np.take(product,0,axis=axis)+np.take(product,1,axis=axis)
            np.remainder(res,primes,out=res)
            keep=tuple(u for u in scope if u!=v)
            factors.append((keep,res))
        for s,a in factors:
            assert not s
            np.multiply(scalar,a,out=scalar);np.remainder(scalar,primes,out=scalar)
        np.add(acc,scalar,out=acc);np.remainder(acc,primes,out=acc)
    return [int(x) for x in acc]

def cases():return json.loads(P("inputs/MANIFEST.json").read_text())
def selftest():
    import random
    r=random.Random(900043046721);checks=0
    for n in range(1,10):
        for _ in range(15):
            vs=list(range(n));fs=[]
            for _ in range(8):
                s=tuple(sorted(r.sample(vs,r.randrange(0,min(n,3)+1))))
                fs.append((s,[r.randrange(7) for _ in range(1<<len(s))]))
            exact=sum(math.prod(t[sum(((w>>v)&1)<<i for i,v in enumerate(s))] for s,t in fs) for w in range(1<<n))
            q=choose(vs,fs,2)
            p=[2147483647,2147483629,2147483587]
            assert eval_core(vs,fs,0,p,q["cut"],q["order"])==[exact%x for x in p]
            checks+=1
    print(f"CIPC90_SELFTEST|random_exact={checks}|status=PASS",flush=True)

def prepare():
    selftest();out=P("plan");out.mkdir(exist_ok=True);manifest=[];matrix=[]
    for c in cases():
        vs,fs,free,bound,blocks=frozen_core(c)
        if c["w"]!=40:
            p=[2147483647,2147483629,2147483587]
            q=choose(vs,fs,TARGET);r=eval_core(vs,fs,free,p,q["cut"],q["order"])
            assert r==[int(c["expected"])%x for x in p],(c["id"],r)
            print(f"CIPC90_CALIBRATE|id={c['id']}|status=EXACT_MODULAR",flush=True)
            continue
        q=choose(vs,fs,TARGET);primes,product=primes_over(bound)
        record=dict(id=c["id"],input_sha256=c["sha256"],n=c["n"],blocks=blocks,bound=str(bound),bound_bits=bound.bit_length(),primes=primes,product=str(product),product_bits=product.bit_length(),**q)
        manifest.append(record)
        for i in range(0,len(primes),BATCH):matrix.append(dict(case=c["id"],batch=i//BATCH))
        print(f"CIPC90_PLAN|id={c['id']}|bound_bits={bound.bit_length()}|primes={len(primes)}|product_bits={product.bit_length()}|width={q['width']}|slices={1<<len(q['cut'])}|entry_work={q['entry_work']}",flush=True)
    (out/"plan.json").write_text(json.dumps(manifest,indent=2)+"\n")
    with open(os.environ["GITHUB_OUTPUT"],"a") as f:f.write("matrix="+json.dumps(dict(include=matrix),separators=(",",":"))+"\n")

def batch():
    cid=sys.argv[2];i=int(sys.argv[3]);c=next(c for c in cases() if c["id"]==cid)
    q=next(q for q in json.loads(P("plan/plan.json").read_text()) if q["id"]==cid)
    vs,fs,free,bound,blocks=frozen_core(c)
    assert str(bound)==q["bound"] and c["sha256"]==q["input_sha256"]
    assert choose(vs,fs,TARGET)=={k:q[k] for k in ("cut","order","width","entry_work","original_width")}
    p=q["primes"][i*BATCH:(i+1)*BATCH];assert p
    t=time.monotonic_ns();r=eval_core(vs,fs,free,p,q["cut"],q["order"])
    ns=time.monotonic_ns()-t
    out=P("receipt");out.mkdir(exist_ok=True)
    d=dict(id=cid,input_sha256=c["sha256"],batch=i,primes=p,residues=r,elapsed_ns=ns)
    (out/"residues.json").write_text(json.dumps(d,indent=2)+"\n")
    print(f"CIPC90_BATCH|id={cid}|batch={i}|primes={p}|residues={r}|elapsed_ns={ns}",flush=True)

def reconcile():
    # Only this stage reads the hosted candidate counts.
    target=json.loads(P("research/collective-coin/cipc89/RECONCILIATION-MODULAR-CROSSCHECK.json").read_text())
    plans=json.loads(P("plan/plan.json").read_text());summary=[]
    for q in plans:
        cid=q["id"];rs={};elapsed=0
        for i in range((len(q["primes"])+BATCH-1)//BATCH):
            path=P("batches")/f"crt-{cid}-{i}"/"residues.json"
            if not path.exists():continue
            d=json.loads(path.read_text());p=q["primes"][i*BATCH:(i+1)*BATCH]
            assert d["id"]==cid and d["input_sha256"]==q["input_sha256"] and d["batch"]==i
            assert d["primes"]==p and len(d["residues"])==len(p)
            for prime,r in zip(p,d["residues"]):
                assert prime not in rs and 0<=r<prime;rs[prime]=r
            elapsed+=d["elapsed_ns"]
        c=next(c for c in cases() if c["id"]==cid)
        _,_,_,bound,_=frozen_core(c);primes,product=primes_over(bound)
        assert str(bound)==q["bound"] and primes==q["primes"] and str(product)==q["product"]
        candidate=int(next(x["count"] for x in target["results"] if x["id"]==cid))
        assert 0<=candidate<=bound<product
        # Independent CRT reconstruction, not just comparison to candidate residues.
        a=0;m=1
        for p,r in sorted(rs.items(),reverse=True):
            a+=m*((r-a)*pow(m,-1,p)%p);m*=p
        complete=set(rs)==set(primes) and m>bound
        if complete:
            assert a<=bound and all(a%p==r for p,r in rs.items())
            status="INDEPENDENT_EXACT_MATCH" if a==candidate else "DISAGREEMENT"
        else:status="HOLD_INCOMPLETE"
        row=dict(id=cid,status=status,prime_count=len(rs),required_primes=len(primes),bound=str(bound),modulus_product=str(m),reconstructed=str(a) if complete else None,elapsed_ns=elapsed,residues=rs)
        summary.append(row);print(f"CIPC90_CRT|id={cid}|status={status}|primes={len(rs)}/{len(primes)}|product_bits={m.bit_length()}|bound_bits={bound.bit_length()}|elapsed_ns={elapsed}",flush=True)
    P("CRT-RESULTS.json").write_text(json.dumps(summary,indent=2)+"\n")
    assert all(r["status"]!="DISAGREEMENT" for r in summary)

if __name__=="__main__":{"prepare":prepare,"batch":batch,"reconcile":reconcile}[sys.argv[1]]()
