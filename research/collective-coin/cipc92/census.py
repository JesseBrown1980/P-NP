#!/usr/bin/env python3
"""CIPC92 scope census; no large tables or full new-tier counts.
The input factors are the scalar-enumerated, raw-CNF extracted pairwise core.
Only scope information is used in planning. This is NOT exhaustive over all
possible tensor-network orders or all algebraic decompositions.
"""
import hashlib,itertools,json,math,pathlib,sys
from collections import defaultdict,Counter
P=pathlib.Path
sys.path.insert(0,str(P(__file__).resolve().parent.parent/"cipc89-audit"))
from structure import parse,extract,order

def pair_cost(l,r,u,b):
    # Direct multiplication and summation, with shared retained axes batched.
    outputs=1<<(l+r+b)
    direct=outputs*((1<<(u+1))-1)
    candidates=[]
    for d in range(min(l,r,u)+1):
        tiles=1<<(l+r+u+b-3*d)
        mul=tiles*7**d
        # Standard 18 additions per 2x2 Strassen recursion, plus block sums.
        add=tiles*6*(7**d-4**d)+outputs*((1<<(u-d))-1)
        candidates.append((mul+add,d,mul,add))
    best=min(candidates)
    assert candidates[0][0]==direct
    return direct,best

def scan(scopes,vertices,seq):
    active={i:frozenset(s) for i,s in enumerate(scopes)}
    next_id=len(active);records=[];pairs={};work=0
    for v in seq:
        incidence=defaultdict(list)
        for i,s in active.items():
            for x in s:incidence[x].append(i)
        # Any pair of current factors may contract all their common indices
        # that occur nowhere else. The remaining common indices are batches.
        exclusive=defaultdict(set)
        for x,ids in incidence.items():
            if len(ids)==2:exclusive[tuple(sorted(ids))].add(x)
        for (i,j),internal in exclusive.items():
            if (i,j) in pairs:continue
            f,g=active[i],active[j];shared=f&g
            l,r,u,b=len(f-g),len(g-f),len(internal),len(shared-internal)
            direct,(best,depth,mul,add)=pair_cost(l,r,u,b)
            pairs[(i,j)]=dict(step=len(records),left=i,right=j,l=l,r=r,u=u,b=b,
                              max_square_bits=min(l,r,u),direct_ops=direct,best_ops=best,depth=depth,
                              mul=mul,add=add,output_bits=l+r+b)
        hit=incidence[v];scope=frozenset().union(*(active[i] for i in hit))-{v}
        if not hit:scope=frozenset()
        d=len(scope);n=len(hit)
        # Unit-cost multiplication/addition proxy, not CIPC91's proxy.
        cost=(1<<d)*(2*max(n-1,0)+1)
        work+=cost
        row=dict(variable=v,width=d,fanin=n,work=cost)
        if n==2:
            f,g=(active[i] for i in hit)
            l,r,b=len(f-g),len(g-f),len((f&g)-{v})
            direct,(best,depth,_,_)=pair_cost(l,r,1,b)
            assert direct==cost
            row.update(left_bits=l,right_bits=r,inner_bits=1,batch_bits=b,best_strassen_ops=best,depth=depth)
        records.append(row)
        for i in hit:del active[i]
        if scope:active[next_id]=scope;next_id+=1
    assert not any(active.values())
    assert len(seq)==len(vertices)
    pair_rows=list(pairs.values())
    two=[r for r in records if r["fanin"]==2]
    large=[r for r in records if r["width"]>=max(x["width"] for x in records)-2] if records else []
    multi=[r for r in pair_rows if r["u"]>=2]
    profitable=[r for r in pair_rows if r["best_ops"]<r["direct_ops"]]
    return dict(width=max((r["width"] for r in records),default=0),bucket_work=work,
                steps=len(records),two_factor_steps=len(two),two_factor_work=sum(r["work"] for r in two),
                large_steps=len(large),large_two_factor_steps=sum(r["fanin"]==2 for r in large),
                pair_candidates=len(pair_rows),multi_inner_candidates=len(multi),
                max_inner_bits=max((r["u"] for r in pair_rows),default=0),
                max_square_bits=max((r["max_square_bits"] for r in pair_rows),default=0),
                profitable_pairs=len(profitable),max_pair_direct_ops=max((r["direct_ops"] for r in pair_rows),default=0),
                bucket_records=records,pair_records=pair_rows)

def selftest():
    assert pair_cost(1,1,1,0)==(12,(12,0,8,4))
    assert pair_cost(1,1,2,1)[0]==56
    assert pair_cost(12,12,12,0)[1][0]<pair_cost(12,12,12,0)[0]
    q=scan([(0,1),(1,2)],[0,1,2],[1,0,2])
    assert q["two_factor_steps"]==1 and q["max_inner_bits"]==1 and q["profitable_pairs"]==0
    # Grouped contraction may see several exclusively shared indices,
    # even when the next chosen step sums just one.
    q=scan([(0,1,2,3),(0,1,4,5)],[0,1,2,3,4,5],[0,1,2,3,4,5])
    assert q["max_inner_bits"]==2 and q["max_square_bits"]==2
    print("CIPC92_SELFTEST|status=PASS",flush=True)

def main():
    selftest();out=[]
    for root in (P("inputs"),P("extension")):
        for c in json.loads((root/"MANIFEST.json").read_text()):
            path=root/(c["id"]+".cnf")
            assert hashlib.sha256(path.read_bytes()).hexdigest()==c["sha256"]
            n,clauses=parse(path);assert n==c["n"] and len(clauses)==c["m"]
            core,reason=extract(n,clauses);assert core is not None,reason
            vertices,fs,audit,free=core
            seq,width,entry_work=order(vertices,fs)
            # Constants are irrelevant to scope. Keep distinct factor IDs.
            scopes=[s for s,t in fs if s]
            q=scan(scopes,vertices,seq);assert q["width"]==width
            equal=sum(len(s)==2 and t[0]>0 and t[3]>0 and t[1]==t[2]==0 for s,t in fs)
            anti=sum(len(s)==2 and t[1]>0 and t[2]>0 and t[0]==t[3]==0 for s,t in fs)
            summary={k:v for k,v in q.items() if not k.endswith("_records")}
            row=dict(id=c["id"],w=c["w"],sha256=c["sha256"],eq_support=equal,neq_support=anti,**summary)
            print("CIPC92_CENSUS|"+"|".join(f"{k}={v}" for k,v in row.items()),flush=True)
            out.append(dict(**row,order=seq,entry_work=entry_work,bucket_records=q["bucket_records"],pair_records=q["pair_records"]))
    P("census.json").write_text(json.dumps(out,indent=2)+"\n")
if __name__=="__main__":main()
