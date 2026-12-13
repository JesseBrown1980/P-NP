"""Independent integer audit of OG-G5 / L_lib_3121.
No dependencies; no native production or Lean acceptance claim.
Run: python3 OG-G5-RANK-AUDIT.py
"""
from itertools import product
from math import prod
from hashlib import sha256
import json

def path_labels(p):
    return tuple((p[j],p[j+1]) if p[j+1] else None for j in range(len(p)-1))
def valid(p):
    return all(not p[j] or p[j+1] for j in range(len(p)-1))
def maps(a,b): return list(product(range(b),repeat=a))
def spike(a,u,v): return tuple(v if i==u else 0 for i in range(a))
def local(label,f):
    if label is None:return 1
    u,v=label
    return int(f[u]==v)-(int(f[0]==v) if u else 0)
def dual(a,label):
    z=(0,)*a
    if label is None:return {z:1}
    u,v=label
    if u:return {spike(a,u,v):1,z:-1}
    return {**{spike(a,i,v):1 for i in range(a)},z:-a}
def mass(u,z):return int(u==0 or u==z)
def massdual(u):return {0:1} if u==0 else {u:1,0:-1}
def final(u,h):return h[0] if u==0 else h[u]-h[0]
def finaldual(w,u):return {(1,)*w:1} if u==0 else {spike(w,u,1):1}
def tensor_duals(ds):
    return [(tuple(k for k,v in items),prod(v for k,v in items)) for items in product(*(d.items() for d in ds))]
def rank_mod(mat,p):
    a=[list(x%p for x in row) for row in mat]; r=0
    for c in range(len(a[0])):
        i=next((i for i in range(r,len(a)) if a[i][c]),None)
        if i is None:continue
        a[r],a[i]=a[i],a[r]; t=pow(a[r][c],-1,p)
        a[r]=[(x*t)%p for x in a[r]]
        for i in range(r+1,len(a)):
            t=a[i][c]
            if t:a[i]=[(x-t*y)%p for x,y in zip(a[i],a[r])]
        r+=1
        if r==len(a):break
    return r
def audit(w):
    k=len(w); even=range(0,k-1,2); odd=range(1,k-1,2)
    paths=[p for p in product(*(range(x) for x in w)) if valid(p)]; labels=[path_labels(p) for p in paths]
    expected=sum(prod(v-1 for v in w[t:]) for t in range(k+1)); assert len(paths)==expected
    rows=list(product(*(maps(w[j],w[j+1]) for j in even)))
    cols=list(product(range(w[0]),*(maps(w[j],w[j+1]) for j in odd),list(product(range(2),repeat=w[-1]))))
    ri={x:i for i,x in enumerate(rows)}; ci={x:i for i,x in enumerate(cols)}
    U=[[prod(local(l[j],f) for j,f in zip(even,x)) for l in labels] for x in rows]
    V=[[mass(p[0],y[0])*prod(local(l[j],f) for j,f in zip(odd,y[1:-1]))*final(p[-1],y[-1]) for p,l in zip(paths,labels)] for y in cols]
    L=[[(ri[x],c) for x,c in tensor_duals([dual(w[j],l[j]) for j in even])] for l in labels]
    R=[[(ci[y],c) for y,c in tensor_duals([massdual(p[0]),*(dual(w[j],l[j]) for j in odd),finaldual(w[-1],p[-1])])] for p,l in zip(paths,labels)]
    for i in range(expected):
        for j in range(expected):
            assert sum(c*U[x][j] for x,c in L[i])==int(i==j)
            assert sum(c*V[y][j] for y,c in R[i])==int(i==j)
    M=[]
    for i,x in enumerate(rows):
        row=[]
        for j,y in enumerate(cols):
            state=y[0]
            for t in range(k-1):state=(x[t//2] if t%2==0 else y[1+t//2])[state]
            val=y[-1][state]
            assert val==sum(a*b for a,b in zip(U[i],V[j]))
            row.append(val)
        M.append(row)
    LM=[[sum(c*M[x][y] for x,c in l) for y in range(len(cols))] for l in L]
    for i in range(expected):
        for j in range(expected):assert sum(c*LM[i][y] for y,c in R[j])==int(i==j)
    ranks=[rank_mod(M,p) for p in [2,3,5,11,65521]]; assert ranks==[expected]*5
    return {'widths':w,'rows':len(rows),'cols':len(cols),'paths':expected,'cells':len(rows)*len(cols),'dual_checks':2*expected**2,'split_checks':expected**2,'field_ranks':ranks,'matrix_sha256':sha256(bytes(x for row in M for x in row)).hexdigest()}
configs=[*product([1,2,3],repeat=2),*product([1,2],repeat=4),(3,2,2,3),(2,3,3,2),(3,3,2,2),(2,2,3,3),(2,2,2,2,2,2)]
results=[audit(w) for w in configs]
receipt=''.join(json.dumps(r,separators=(',',':'),sort_keys=True)+'\n' for r in results)
digest=sha256(receipt.encode()).hexdigest()
assert digest=="7e7992a5f138e47d0306f16e5d821e8bfaa50be29605895749adb736437f355b"
print(json.dumps({'configs':len(results),'cells':sum(r['cells'] for r in results),'dual_checks':sum(r['dual_checks'] for r in results),'split_checks':sum(r['split_checks'] for r in results),'field_rank_checks':len(results)*5,'sha256':digest,'results':results},indent=2))
