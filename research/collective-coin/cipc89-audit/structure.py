#!/usr/bin/env python3
"""Independent raw-CNF structural audit. Not the primary solver.
No planted files, bank labels, supplied cuts, or target answers in extraction.
Python arbitrary precision is used only for audit arithmetic.
"""
import hashlib,json,math,pathlib,sys

def parse(path):
    n=m=None;clauses=[];pending=[]
    for line in path.read_text().splitlines():
        s=line.strip()
        if not s or s.startswith("c"):continue
        if s.startswith("p"):
            _,typ,a,b=s.split();assert typ=="cnf" and n is None
            n,m=int(a),int(b);continue
        for word in s.split():
            l=int(word)
            if l:pending.append(l)
            else:clauses.append(tuple(pending));pending=[]
    assert n is not None and not pending and len(clauses)==m
    assert all(1<=abs(x)<=n for c in clauses for x in c)
    return n,clauses

def components(remaining,adj):
    remaining=set(remaining)
    while remaining:
        v=min(remaining);remaining.remove(v);block={v};todo=[v]
        while todo:
            u=todo.pop()
            nxt=adj[u]&remaining
            remaining-=nxt;block|=nxt;todo.extend(nxt)
        yield block

def table(clauses,inner,ends):
    vs=list(ends)+sorted(inner);where={v:i for i,v in enumerate(vs)}
    terms=[[(1<<where[abs(l)],l>0) for l in c] for c in clauses]
    counts=[0]*(1<<len(ends))
    for assignment in range(1<<len(vs)):
        if all(any(bool(assignment&bit)==pos for bit,pos in c) for c in terms):
            counts[assignment&((1<<len(ends))-1)]+=1
    assert sum(counts)<=1<<len(vs)
    return counts

def extract(n,clauses):
    adj=[set() for _ in range(n+1)]
    for c in clauses:
        ids={abs(l) for l in c}
        for v in ids:adj[v]|=ids-{v}
    boundary={v for v in range(1,n+1) if len(adj[v])>7}
    inner=set(range(1,n+1))-boundary
    blocks=list(components(inner,adj))
    mapping={v:i for i,block in enumerate(blocks) for v in block}
    assigned=[[] for _ in blocks];direct=[]
    for c in clauses:
        hits={mapping[abs(l)] for l in c if abs(l) in inner}
        if not hits:direct.append(c);continue
        assert len(hits)==1;assigned[next(iter(hits))].append(c)
    if direct:return None,"boundary_only_clauses"
    factors=[];audit=[];free=0
    for i,block in enumerate(blocks):
        ends=tuple(sorted(set().union(*(adj[v] for v in block))-block))
        if not assigned[i]:
            assert len(block)==1 and not ends
            free+=1;continue
        if len(block)>6 or len(ends)>2:return None,"unsupported_component"
        assert set(ends)<=boundary
        q=table(assigned[i],block,ends)
        factors.append((ends,q));audit.append(dict(inner=sorted(block),ends=ends,clauses=len(assigned[i]),table=q))
    assert sum(x["clauses"] for x in audit)==len(clauses)
    assert sum(len(x["inner"]) for x in audit)+free+len(boundary)==n
    return (sorted(boundary),factors,audit,free),None

def reduce_rank1(factors):
    out=[];constant=1;removed=0
    for vs,t in factors:
        if len(vs)==0:constant*=t[0];continue
        if len(vs)==2 and t[0]*t[3]==t[1]*t[2]:
            # Rows index bit 0, columns bit 1; exact nonnegative integer factors.
            g0=math.gcd(t[0],t[2]);g1=math.gcd(t[1],t[3])
            if g0==g1==0:constant=0;removed+=1;continue
            j=0 if g0 else 1;g=[g0,g1];h=[t[j]//g[j],t[j+2]//g[j]]
            assert [g[x&1]*h[x>>1] for x in range(4)]==t
            out.extend([((vs[0],),g),((vs[1],),h)]);removed+=1
        else:out.append((vs,t))
    merged={}
    for vs,t in out:
        old=merged.setdefault(vs,[1]*len(t))
        merged[vs]=[a*b for a,b in zip(old,t)]
    return sorted(merged.items()),constant,removed

def order(vertices,factors):
    adj={v:set() for v in vertices}
    for scope,_ in factors:
        for v in scope:adj[v].update(set(scope)-{v})
    width=0;work=0;seq=[]
    while adj:
        def key(v):
            a=sorted(adj[v]);fill=sum(b not in adj[u] for i,u in enumerate(a) for b in a[i+1:])
            return fill,len(a),v
        v=min(adj,key=key);nb=adj.pop(v);d=len(nb);width=max(width,d);work+=1<<d;seq.append(v)
        for u in nb:adj[u].discard(v);adj[u].update(nb-{u})
    return seq,width,work

def exact_small(vertices,factors,constant,seq,cap=16):
    # Independent table elimination, Python arbitrary integers; only audit cases.
    fs=list(factors);z=constant
    for v in seq:
        hit=[(s,t) for s,t in fs if v in s];fs=[(s,t) for s,t in fs if v not in s]
        if not hit:z*=2;continue
        scope=tuple(sorted(set().union(*(set(s) for s,t in hit))-{v}))
        if len(scope)>cap:return None
        projections=[]
        for s,t in hit:
            axes=[(scope.index(u),j) for j,u in enumerate(s) if u!=v];bit=1<<s.index(v)
            projections.append((axes,bit,t))
        r=[]
        for y in range(1<<len(scope)):
            lo=hi=1
            for axes,bit,t in projections:
                k=sum(((y>>i)&1)<<j for i,j in axes)
                lo*=t[k];hi*=t[k|bit]
            r.append(lo+hi)
        if scope:fs.append((scope,r))
        else:z*=r[0]
    assert not fs
    return z

def selftest():
    n=8;c=[(1,3,4),(-2,5,6),(3,-7,8)]
    q=table(c,set(range(3,9)),(1,2))
    assert sum(q)==sum(all(any(bool(w&(1<<(abs(l)-1)))==(l>0) for l in r) for r in c) for w in range(256))
    f=[((1,2),[6,10,9,15]),((2,3),[0,1,0,1]),((3,),[3,7])]
    reduced,k,r=reduce_rank1(f);assert r==2
    def val(fs,w):
        return math.prod(t[sum(((w>>(v-1))&1)<<i for i,v in enumerate(s))] for s,t in fs)
    for w in range(8):
        assert val(f,w)==k*val(reduced,w)
    seq,_,_=order([1,2,3],reduced)
    assert exact_small([1,2,3],reduced,k,seq)==sum(val(f,w) for w in range(8))
    print("CIPC89_STRUCTURE_SELFTEST|status=PASS")

def main():
    selftest();root=pathlib.Path(sys.argv[1]);out=pathlib.Path(sys.argv[2]);out.mkdir(exist_ok=True)
    report=[]
    for case in json.loads((root/"MANIFEST.json").read_text()):
        path=root/(case["id"]+".cnf")
        assert hashlib.sha256(path.read_bytes()).hexdigest()==case["sha256"]
        n,clauses=parse(path);assert n==case["n"] and len(clauses)==case["m"]
        result,error=extract(n,clauses)
        if result is None:
            row=dict(id=case["id"],status="HOLD",reason=error)
        else:
            vs,fs,audit,free=result
            reduced,k,removed=reduce_rank1(fs)
            _,w0,work0=order(vs,fs);seq,w1,work1=order(vs,reduced)
            count=exact_small(vs,reduced,k*(1<<free),seq)
            expected=case["expected"]
            if count is not None and expected is not None:assert str(count)==expected
            row=dict(id=case["id"],status="STRUCTURE_EXACT",boundary=len(vs),blocks=len(audit),clauses=sum(a["clauses"] for a in audit),
                     scalar_assignments=sum(1<<(len(a["inner"])+len(a["ends"])) for a in audit),free=free,rank1_edges=removed,
                     width_before=w0,width_after=w1,entry_work_before=work0,entry_work_after=work1,
                     count=str(count) if count is not None else None,oracle="MATCH" if count is not None and expected is not None else "NOT_CHECKED")
            packet=dict(id=case["id"],input_sha256=case["sha256"],vertices=vs,free=free,blocks=audit,rank1_constant=str(k),
                        reduced_factors=reduced,order=seq)
            (out/(case["id"]+".json")).write_text(json.dumps(packet,separators=(",",":"))+"\n")
        report.append(row);print("CIPC89_STRUCTURE|"+ "|".join(f"{k}={v}" for k,v in row.items()),flush=True)
    (out/"report.json").write_text(json.dumps(report,indent=2)+"\n")
if __name__=="__main__":main()
