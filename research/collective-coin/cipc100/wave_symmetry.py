#!/usr/bin/env python3
"""CIPC100 exact Boolean wave-symmetry discovery, exploratory only.
Integer Walsh coefficients of prime exponents characterize translation symmetries
when all weights are positive. With zeros the per-factor support screen is only
sufficient. This is a new exact wave adapter, not trained GNN inference."""
import hashlib,itertools,json,math,pathlib,sys
P=pathlib.Path
sys.path.insert(0,str(P(__file__).resolve().parent.parent/"cipc89-audit"))
from structure import parse,extract,order,exact_small
def factor(n):
    out={};p=2
    while p*p<=n:
        while n%p==0:out[p]=out.get(p,0)+1;n//=p
        p+=1
    if n>1:out[n]=out.get(n,0)+1
    return out

def walsh(values,k):
    return [sum((-1 if (i&j).bit_count()%2 else 1)*v for i,v in enumerate(values))*(1<<(2-k)) for j in range(1<<k)]

def mask(s,j):
    return sum(1<<v for i,v in enumerate(s) if j>>i&1)

def constraints(fs):
    coeff={};support=set();zeros=0
    for s,t in fs:
        k=len(s);assert k<=2 and len(t)==1<<k and all(0<=x<=256 for x in t)
        zeros+=t.count(0)
        for j,c in enumerate(walsh([int(x!=0) for x in t],k)):
            if j and c:support.add(mask(s,j))
        f=[factor(max(x,1)) for x in t]
        for p in set().union(*(set(x) for x in f)):
            for j,c in enumerate(walsh([x.get(p,0) for x in f],k)):
                if j and c:
                    key=(p,mask(s,j));coeff[key]=coeff.get(key,0)+c
    active={k:v for k,v in coeff.items() if v}
    return active,support,zeros

def kernel(n,rows):
    piv={}
    for x in sorted(set(rows)):
        while x:
            j=x.bit_length()-1
            if j in piv:x^=piv[j]
            else:piv[j]=x;break
    free=[j for j in range(n) if j not in piv];basis=[]
    for j in free:
        x=1<<j
        for k,r in sorted(piv.items()):
            if (r&x).bit_count()%2:x^=1<<k
        assert all((x&r).bit_count()%2==0 for r in rows)
        basis.append(x)
    return free,basis,len(piv)

def value(fs,x):
    return math.prod(t[sum(((x>>v)&1)<<j for j,v in enumerate(s))] for s,t in fs)

def restrict(fs,free):
    out=[]
    for s,t in fs:
        keep=tuple(v for v in s if v not in free);axes=[j for j,v in enumerate(s) if v not in free]
        out.append((keep,[t[sum(((w>>i)&1)<<j for i,j in enumerate(axes))] for w in range(1<<len(keep))]))
    return out

def discover(n,fs):
    coeff,support,zeros=constraints(fs)
    rows=sorted({m for _,m in coeff}|support)
    free,basis,rank=kernel(n,rows)
    # A nonzero phase on any active exact coefficient rejects a candidate shift.
    # Count exact reverse-gain rejection witnesses on three deterministic mask families.
    proposals=sorted(({1<<i for i in range(n)}|{(1<<n)-1}|{sum(1<<i for i in range(n) if i%3==j) for j in range(3)}|{sum(1<<i for i in range(n) if i%9==j) for j in range(9)})-{0})
    defects=[sum((m&x).bit_count()%2 for m in rows) for x in proposals]
    assert rank+len(basis)==n
    return coeff,support,zeros,free,basis,rank,proposals,defects

def controls():
    cases=[(3,[((0,1),[2,3,3,2]),((1,2),[5,7,7,5])],1),
           (2,[((0,),[2,3]),((0,),[3,2]),((1,),[5,5])],2),
           (2,[((0,1),[0,3,3,0])],1),
           (3,[((0,1),[2,3,3,2]),((1,2),[5,7,7,6])],0)]
    for n,fs,want in cases:
        _,_,_,free,basis,_,_,_=discover(n,fs);assert len(basis)==want
        for b in basis:assert all(value(fs,x)==value(fs,x^b) for x in range(1<<n))
        fixed=sum(1<<v for v in free)
        assert sum(value(fs,x) for x in range(1<<n))==(1<<len(free))*sum(value(fs,x) for x in range(1<<n) if not x&fixed)
    # Independent exhaustive characterization on positive small random factor tables.
    import random
    r=random.Random(100043046721)
    for n in range(2,8):
        for _ in range(20):
            fs=[(tuple(sorted(r.sample(range(n),2))),[r.randrange(1,9) for _ in range(4)]) for _ in range(n)]
            _,_,_,free,basis,_,_,_=discover(n,fs)
            weights=[value(fs,x) for x in range(1<<n)]
            actual=[b for b in range(1<<n) if all(weights[x]==weights[x^b] for x in range(1<<n))]
            assert len(actual)==1<<len(basis) and all(b in actual for b in basis)
    print("CIPC100_CONTROLS|positive_random=120|planted=4|status=PASS|json=0")

def run():
    controls();out=P("discovery");out.mkdir(exist_ok=True);rows=[]
    widths={r["id"]:r for r in json.loads(P("research/collective-coin/cipc94/ACCEPTED-WIDTHS.json").read_text())["cases"]}
    for folder in ("inputs","extension"):
        for c in json.loads(P(folder,"MANIFEST.json").read_text()):
            if not c["id"].startswith("net_dense_w"):continue
            path=P(folder,c["id"]+".cnf");assert hashlib.sha256(path.read_bytes()).hexdigest()==c["sha256"]
            n,cls=parse(path);assert n==c["n"] and len(cls)==c["m"]
            core,why=extract(n,cls);assert core is not None,why
            vs,fs,_,isolated=core;idx={v:i for i,v in enumerate(vs)}
            fs=[(tuple(idx[v] for v in s),t) for s,t in fs];w=len(vs);assert w==c["w"]
            coeff,support,zeros,free,basis,rank,proposals,defects=discover(w,fs)
            rest=[v for v in range(w) if v not in free];reduced=restrict(fs,set(free))
            a=widths[c["id"]];edges=sorted({tuple(v+1 for v in s) for s,t in fs if len(s)==2})
            g=f"p tw {w} {len(edges)}\n"+"".join(f"{i} {j}\n" for i,j in edges)
            assert hashlib.sha256(g.encode()).hexdigest()==a["graph_sha256"]
            _,width,work=order(list(range(w)),fs);seq,width2,work2=order(rest,reduced)
            count="NOT_RUN"
            if w==14:
                z=exact_small(rest,reduced,1<<(isolated+len(free)),seq)
                assert str(z)==str(c["expected"]);count="EXACT_MATCH"
            # For frontier cases a certified symmetry is a theorem about the weights,
            # not a newly computed count. Treewidth comparison uses a fixed published exact width.
            data=[f"LIGHT_BANK|id={c['id']}|source_sha256={c['sha256']}|method=PRIME_EXPONENT_WALSH|software=ACCEPTANCE_PENDING|json=0"]
            data += [f"WAVE|prime={p}|mask={m:x}|coefficient={v}|json=0" for (p,m),v in sorted(coeff.items())]
            data += [f"SUPPORT|mask={m:x}|json=0" for m in sorted(support)]
            data += [f"SHIFT|mask={b:x}|status=CERTIFIED|json=0" for b in basis]
            data += [f"PROPOSAL|mask={b:x}|nonzero_residuals={d}|status={'REJECTED' if d else 'CERTIFIED'}|json=0" for b,d in zip(proposals,defects)]
            p=out/(c["id"]+".hbp");p.write_text("\n".join(data)+"\n")
            row=f"CIPC100|id={c['id']}|w={w}|zeros={zeros}|rank={rank}|symmetry_dimension={len(basis)}|scope={'EXACT' if not zeros else 'SUFFICIENT_ONLY'}|certified_tw={a['tw']}|certified_order_work={a['entry_work']}|heuristic_width_before={width}|heuristic_width_after={width2}|heuristic_work_before={work}|heuristic_work_after={work2}|proposal_rejections={sum(d!=0 for d in defects)}|count={count}|bank_sha256={hashlib.sha256(p.read_bytes()).hexdigest()}|json=0"
            rows.append(row);print(row,flush=True)
    assert len(rows)==18
    (out/"SUMMARY.hbp").write_text("\n".join(rows)+"\n")
    print("CIPC100_ACCEPT|cases=18|small_exact_counts=3|status=PASS|complexity_improvement=NOT_CLAIMED|json=0")
if __name__=="__main__":run()
