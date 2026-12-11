#!/usr/bin/env python3
"""Exploratory independent w48 CRT lane. Reuse CIPC90's independently written
CNF extraction and residue contraction; never use candidate counts in workers.
Measured admission, not a guaranteed cost model."""
import hashlib,json,math,os,pathlib,sys,time
P=pathlib.Path
sys.path.insert(0,str(P(__file__).resolve().parent.parent/"cipc90"))
import crt_audit as a
CASE="net_dense_w48_unseen_r2"
SHA="7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9"
TARGET=22
BATCH=3
LIMIT=1800
MAX_JOBS=256
# 256 x 1800s is the hard worker-time cap (not including setup).
MAX_WORKER_NS=MAX_JOBS*LIMIT*10**9

def core():
    c=next(c for c in a.cases() if c["id"]==CASE)
    assert c["sha256"]==SHA and c["n"]==3480 and c["m"]==13543
    vs,fs,free,bound,blocks=a.frozen_core(c)
    assert len(vs)==48 and blocks==572
    return vs,fs,free,bound

def choose(vs,fs):
    g=a.make_graph(vs,fs);cut=[]
    width,work,order=a.best(g,cut)
    original=width
    while width>TARGET:
        assert len(cut)<24
        _,_,v,_=min((q[0],q[1],v,q[2]) for v in vs if v not in cut for q in [a.best(g,cut+[v])])
        cut.append(v);width,work,order=a.best(g,cut)
    assert set(order)==set(vs)-set(cut) and len(set(cut))==len(cut)
    return dict(cut=cut,order=order,width=width,entry_work=work,original_width=original)

def slice_eval(vs,fs,free,primes,q,i):
    fixed={v:(i>>j)&1 for j,v in enumerate(q["cut"])}
    restricted=[]
    for s,t in fs:
        keep=tuple(v for v in s if v not in fixed)
        base=sum(fixed[v]<<j for j,v in enumerate(s) if v in fixed)
        axes=[j for j,v in enumerate(s) if v not in fixed]
        restricted.append((keep,[t[base|sum(((w>>k)&1)<<j for k,j in enumerate(axes))] for w in range(1<<len(keep))]))
    return a.eval_core([v for v in vs if v not in fixed],restricted,free,primes,[],q["order"])

def prepare():
    a.selftest()
    # Source-extracted calibration using all three known w28 counts.
    for c in a.cases():
        if c["w"]!=28:continue
        vs,fs,free,_,_=a.frozen_core(c);q=choose(vs,fs)
        primes=[2147483647,2147483629,2147483587]
        residues=[0]*len(primes)
        for i in range(1<<len(q["cut"])):
            residues=[(x+y)%p for x,y,p in zip(residues,slice_eval(vs,fs,free,primes,q,i),primes)]
        assert residues==[int(c["expected"])%p for p in primes]
        print("CIPC99_CALIBRATE|id="+c["id"]+"|status=EXACT_MODULAR|json=0",flush=True)
    vs,fs,free,bound=core();q=choose(vs,fs)
    primes,product=a.primes_over(bound)
    n=1<<len(q["cut"]);batches=(len(primes)+BATCH-1)//BATCH
    probes=[]
    for i in sorted({0,n//3,n-1}):
        t=time.monotonic_ns();r=slice_eval(vs,fs,free,primes[:BATCH],q,i)
        probes.append(dict(slice=i,residues=r,elapsed_ns=time.monotonic_ns()-t))
    # Charge twice the measured worst slice, 120 seconds of worker overhead.
    worst=max(x["elapsed_ns"] for x in probes)
    groups=max(1,(2*worst*n+(LIMIT-120)*10**9-1)//((LIMIT-120)*10**9))
    estimated_shard_ns=2*worst*((n+groups-1)//groups)+120*10**9
    jobs=groups*batches
    admit=jobs<=MAX_JOBS and estimated_shard_ns<=LIMIT*10**9 and jobs*LIMIT*10**9<=MAX_WORKER_NS
    q.update(id=CASE,input_sha256=SHA,bound=str(bound),bound_bits=bound.bit_length(),primes=primes,product=str(product),
             product_bits=product.bit_length(),slices=n,groups=groups,batches=batches,jobs=jobs,probes=probes,
             estimated_shard_ns=estimated_shard_ns,estimated_worker_ns=estimated_shard_ns*jobs,
             status="ADMIT" if admit else "HOLD_BUDGET")
    P("crt-plan").mkdir(exist_ok=True)
    p=P("crt-plan/plan.json");p.write_text(json.dumps(q,indent=2)+"\n")
    P("crt-plan/SHA256SUMS").write_text(hashlib.sha256(p.read_bytes()).hexdigest()+"  plan.json\n")
    matrix={"include":[dict(batch=b,group=g) for b in range(batches) for g in range(groups)] if admit else [dict(batch=0,group=0)]}
    print("CIPC99_PLAN|"+json.dumps(q,separators=(",",":")),flush=True)
    with open(os.environ["GITHUB_OUTPUT"],"a") as h:
        h.write("admit="+str(admit).lower()+"\nmatrix="+json.dumps(matrix,separators=(",",":"))+"\n")

def get_plan():
    p=P("crt-plan/plan.json");raw=p.read_bytes()
    assert P("crt-plan/SHA256SUMS").read_text()==hashlib.sha256(raw).hexdigest()+"  plan.json\n"
    q=json.loads(raw);assert q["id"]==CASE and q["input_sha256"]==SHA
    return q,hashlib.sha256(raw).hexdigest()

def worker():
    b,g=map(int,sys.argv[2:]);q,seal=get_plan();assert q["status"]=="ADMIT"
    vs,fs,free,bound=core()
    assert str(bound)==q["bound"]
    assert choose(vs,fs)=={k:q[k] for k in ("cut","order","width","entry_work","original_width")}
    assert 0<=b<q["batches"] and 0<=g<q["groups"]
    primes=q["primes"][b*BATCH:(b+1)*BATCH];assert primes
    rows=[];t=time.monotonic_ns()
    for i in range(g,q["slices"],q["groups"]):
        r=slice_eval(vs,fs,free,primes,q,i)
        if b==0:
            for probe in q["probes"]:
                if i==probe["slice"]:assert r==probe["residues"]
        rows.append([i,r])
    out=P("crt-receipt");out.mkdir(exist_ok=True)
    p=out/"residues.json";p.write_text(json.dumps(dict(id=CASE,input_sha256=SHA,plan_sha256=seal,batch=b,group=g,primes=primes,rows=rows,elapsed_ns=time.monotonic_ns()-t),separators=(",",":"))+"\n")
    (out/"SHA256SUMS").write_text(hashlib.sha256(p.read_bytes()).hexdigest()+"  residues.json\n")
    print(f"CIPC99_WORKER|batch={b}|group={g}|slices={len(rows)}|status=PASS|json=0",flush=True)

def reconcile():
    q,seal=get_plan();assert q["status"]=="ADMIT"
    _,_,_,bound=core();primes,product=a.primes_over(bound)
    assert q["primes"]==primes and q["bound"]==str(bound) and q["product"]==str(product)
    totals={};work=0
    for b in range(q["batches"]):
        p=primes[b*BATCH:(b+1)*BATCH];acc=[0]*len(p);seen=set()
        for g in range(q["groups"]):
            path=P("crt-workers")/f"crt-w48-{b}-{g}"/"residues.json"
            raw=path.read_bytes();assert (path.parent/"SHA256SUMS").read_text()==hashlib.sha256(raw).hexdigest()+"  residues.json\n"
            r=json.loads(raw)
            assert (r["id"],r["input_sha256"],r["plan_sha256"],r["batch"],r["group"],r["primes"])==(CASE,SHA,seal,b,g,p)
            ids=set()
            for i,values in r["rows"]:
                assert i not in seen and i%q["groups"]==g and 0<=i<q["slices"]
                assert len(values)==len(p) and all(0<=x<prime for x,prime in zip(values,p))
                ids.add(i);seen.add(i);acc=[(x+y)%prime for x,y,prime in zip(acc,values,p)]
            assert ids==set(range(g,q["slices"],q["groups"]))
            work+=r["elapsed_ns"]
        assert seen==set(range(q["slices"]))
        for prime,res in zip(p,acc):
            assert prime not in totals;totals[prime]=res
    assert set(totals)==set(primes)
    z=0;m=1
    for p in primes:
        z+=m*((totals[p]-z)*pow(m,-1,p)%p);m*=p
    assert m==product and 0<=z<=bound<m and all(z%p==totals[p] for p in primes)
    # Only the final reconciliation reads the primary answer.
    candidate=json.loads(P("candidate/aggregate.json").read_text())
    assert candidate["case"]==CASE and candidate["sha256"]==SHA and candidate["status"]=="PROVISIONAL_EXACT_SUM"
    assert candidate["completed_slices"]==8192 and candidate["shards"]==128
    status="INDEPENDENT_EXACT_MATCH" if z==int(candidate["count"]) else "DISAGREEMENT"
    out=dict(id=CASE,input_sha256=SHA,status=status,count=str(z),candidate=candidate["count"],bound=str(bound),product=str(m),primes=primes,residues=totals,worker_ns=work)
    P("CRT-RESULTS.json").write_text(json.dumps(out,indent=2)+"\n")
    print(f"CIPC99_CRT|status={status}|primes={len(primes)}|bound_bits={bound.bit_length()}|product_bits={m.bit_length()}|json=0",flush=True)
    assert status=="INDEPENDENT_EXACT_MATCH"

if __name__=="__main__":{"prepare":prepare,"worker":worker,"reconcile":reconcile}[sys.argv[1]]()
