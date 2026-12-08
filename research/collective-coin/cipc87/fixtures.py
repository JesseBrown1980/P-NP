#!/usr/bin/env python3
"""Reproduce frozen dense calibration cases; counts are external test oracles."""
import hashlib,json,pathlib,random,sys
sys.path.insert(0,str(pathlib.Path(__file__).resolve().parent.parent/'cipc86'))
from long_dense_inputs import bank_load,table,canon,fresh_module,orient,CASES,dense
CAL=[
(14,"bank",0,139793804961169,326,1144,"3dccd4960655e4d2f381ceccd2cae3bf3edd8ae5143b249215d8982f8d730d56","1200071917154253802810034562416640000"),
(14,"unseen",1,112895594864759,332,1273,"1393b3fb0e9d195c0f3a32ce71ee4796ea784c1f6ef25740f8c62ed053f5e72f","540149594667136011229986816000"),
(14,"unseen",2,163472077376951,314,1186,"a7c8742ae65669c021b037e8343e1f1a1fa8bdc6d0e417b789fbe1cea32764de","4539890520044504066654208"),
(20,"bank",0,126409661956088,536,1892,"ff3b3da65d2213ae35cf80d06dce6d521bb2ad7a653d078ffa428dc7ca0c1945","2002221667427985200886445515562866758188892160000000000"),
(20,"unseen",1,179840197276499,662,2435,"e46620556abff62031b2991361f81b5cd424fc6e1e5ce8e27ae5d955183b832d","107137200699185274325492719211283342800621797387448772198400"),
(20,"unseen",2,135181335599328,728,2838,"bb3c9b4ed1be4aef14a03a79ddb1760c8ef43c0f6c8dfba3e2ec7e8614e1fe9b","2443758565166686258704486990858576367900852304842145409269760000000000"),
(28,"bank",0,36236246046421,1216,4356,"82a0e1ae8a00ef5c4c4edeb83291fe7386d2fd9877adcc83cb8da69003527f89","53358304249619017364226482624589921704825668220842388391224327999480385103192010629665107001502721039872819200000000000000000"),
(28,"unseen",1,123982989685795,1252,4789,"71e9763fc234d221e771f0127e40c8f800775ef8af93416006a9d855e2e60d1e","43490810686860752354843810495481453735101650062180672155748815770934089039298315396339385357041664000"),
(28,"unseen",2,119961668712145,1258,4776,"0552a26b43b19577cbe1e2bdedaf66c06ef7d206199c10957770754caf67f0de","89140564815516854279137761738669410896256712762036734850030799076493727565319159048403156992000000"),
]
def generate(w,source,seed,bank):
    rng=random.Random(seed)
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
    def emit(iid,w,n,m,sha,data,count):
        assert hashlib.sha256(data).hexdigest()==sha,iid
        (out/(iid+".cnf")).write_bytes(data)
        entries.append(dict(id=iid,w=w,n=n,m=m,sha256=sha,expected=count))
    for w,source,r,seed,n,m,sha,count in CAL:
        iid=f"net_dense_w{w:02d}_{source}_r{r}"
        a,b,data=generate(w,source,seed,bank);assert (a,b)==(n,m)
        emit(iid,w,n,m,sha,data,count)
    for iid,source,seed,n,m,sha in CASES:
        a,b,data=dense(source,seed,bank);assert(a,b)==(n,m)
        emit(iid,40,n,m,sha,data,None)
    (out/"MANIFEST.json").write_text(json.dumps(entries,indent=2)+"\n")
    print("CIPC87_FIXTURES|cases=12|reference_known=9|reference_unknown=3|sha256=EXACT")
if __name__=="__main__":main()
