#!/usr/bin/env python3
"""Dense-only reproduction of the supplied CIPC86 benchmark.
No output is accepted unless its full SHA256 matches the frozen manifest.
Adapted from user-supplied gen/generate.py, no change to dense RNG sequence.
"""
import hashlib, json, pathlib, random, sys

CASES = [
 ("net_dense_w40_bank_r0", "bank", 128313567392663, 2548, 9196, "340837cf9f49e408b39893ad3186981d14811779711450189b19b60610d0d6d8"),
 ("net_dense_w40_unseen_r1", "unseen", 99375952260539, 2500, 9420, "99ad6132a91277515fb9cbb47fd968f22c07063f5c852adac18c16fab93dd841"),
 ("net_dense_w40_unseen_r2", "unseen", 50394673618193, 2458, 9508, "42cf83bf0246c7b095bbc9bad3e58e6a9c849a4376d15f0af454c8f9fceeddd0"),
]
def bank_load(path):
    b = bytes.fromhex(path.read_text())
    assert len(b) == 399 and b[:9] == b"PNQ81001\x09"
    assert hashlib.sha256(b).hexdigest() == "18258fafd743da98515b3622653dba752d93b3e47a70d4fba6b16495396f5531"
    p, mods = 9, []
    for _ in range(9):
        k = b[p]; p += 1
        n = (3*k+1)//2; raw=b[p:p+n]; p+=n
        cls=[]
        for c in range(k):
            lits=[]
            for j in range(3):
                x=3*c+j; t=(raw[x//2]>>(4*(x%2)))&15
                v=(t&7)+1; lits.append(-v if t&8 else v)
            cls.append(lits)
        p+=8; mods.append(cls)
    assert p==len(b)
    return mods

def table(cls):
    t=[[0,0],[0,0]]
    for w in range(256):
        if all(any(((w>>(abs(l)-1))&1)==(l>0) for l in c) for c in cls):
            t[w&1][(w>>1)&1]+=1
    return t

def canon(t):
    out=[]
    for swap in (0,1):
        for f1 in (0,1):
            for f2 in (0,1):
                u=[[0,0],[0,0]]
                for a in (0,1):
                    for b in (0,1):
                        x,y=(b,a) if swap else (a,b)
                        u[a][b]=t[x^f1][y^f2]
                out.append(tuple(u[0]+u[1]))
    return min(out)

def fresh_module(rng,forbidden):
    while True:
        k=rng.randint(22,26); cls,seen=[],set()
        while len(cls)<k:
            vs=rng.sample(range(1,9),3)
            if all(v<=2 for v in vs): continue
            c=tuple(sorted((v if rng.random()<0.5 else -v for v in vs),key=abs))
            if c in seen: continue
            seen.add(c);cls.append(list(c))
        if {abs(l) for c in cls for l in c}!=set(range(1,9)): continue
        adj={v:set() for v in range(3,9)}
        for c in cls:
            iv=[abs(l) for l in c if abs(l)>=3]
            for a in iv: adj[a].update(iv)
        comp,todo=set(),[3]
        while todo:
            v=todo.pop()
            if v not in comp: comp.add(v);todo.extend(adj[v]-comp)
        if comp!=set(range(3,9)): continue
        t=table(cls);flat=t[0]+t[1]
        if min(flat)<1 or len(set(flat))==1: continue
        key=canon(t)
        if key in forbidden: continue
        forbidden.add(key);return cls

def orient(cls,rng):
    swap,f1,f2=rng.random()<0.5,rng.random()<0.5,rng.random()<0.5
    perm=list(range(3,9));rng.shuffle(perm);out=[]
    for c in cls:
        nc=[]
        for l in c:
            v,neg=abs(l),l<0
            if v==1: neg^=f1;v=2 if swap else 1
            elif v==2: neg^=f2;v=1 if swap else 2
            else: v=perm[v-3]
            nc.append(-v if neg else v)
        out.append(nc)
    return out

def dense(source,seed,bank):
    w=40;rng=random.Random(seed)
    order=list(range(w));rng.shuffle(order)
    edges={tuple(sorted((order[i],order[rng.randrange(i)]))) for i in range(1,w)}
    for a in range(w):
        for b in range(a+1,w):
            if rng.random()<0.5:edges.add((a,b))
    if source=="bank":pool=[bank[i] for i in (0,4,7)]
    else:
        forbidden={canon(table(m)) for m in bank}
        pool=[fresh_module(rng,forbidden) for _ in range(9)]
    clauses=[]
    for j,(a,b) in enumerate(sorted(edges)):
        mi=rng.randrange(len(pool));local=orient(pool[mi],rng);base=w+6*j
        def gv(v):return a+1 if v==1 else b+1 if v==2 else base+(v-2)
        for c in local:clauses.append([gv(abs(l)) if l>0 else -gv(abs(l)) for l in c])
    n=w+6*len(edges)
    perm=list(range(1,n+1));rng.shuffle(perm);out=[]
    for c in clauses:
        nc=[perm[abs(l)-1] if l>0 else -perm[abs(l)-1] for l in c]
        rng.shuffle(nc);out.append(nc)
    rng.shuffle(out)
    body="".join(" ".join(map(str,c))+" 0\n" for c in out)
    return n,len(out),f"p cnf {n} {len(out)}\n{body}".encode()

def main():
    bank=bank_load(pathlib.Path(sys.argv[1]));out=pathlib.Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
    entries=[]
    for iid,source,seed,n,m,sha in CASES:
        a,b,data=dense(source,seed,bank)
        assert (a,b)==(n,m),(iid,a,b)
        actual=hashlib.sha256(data).hexdigest()
        assert actual==sha,(iid,actual,sha)
        (out/(iid+".cnf")).write_bytes(data)
        entries.append(dict(id=iid,n=n,m=m,sha256=sha,seed=seed))
        print(f"DENSE86_INPUT|id={iid}|n={n}|m={m}|sha256={sha}|status=EXACT")
    (out/"MANIFEST.json").write_text(json.dumps(entries,indent=2)+"\n")
if __name__=="__main__":main()
