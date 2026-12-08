#!/usr/bin/env python3
"""Freeze new dense w48/w56 instances, no outcomes used in generation.
The original 111-instance benchmark and scoring remain unchanged.
"""
import hashlib,json,math,pathlib,sys
P=pathlib.Path
base=P(__file__).resolve().parent.parent
sys.path.insert(0,str(base/"cipc87"));sys.path.insert(0,str(base/"cipc89-audit"))
from fixtures import generate,bank_load
from structure import parse,extract,order
def main():
    out=P("extension");out.mkdir(exist_ok=True)
    bank=bank_load(base/"cipc82/representatives.hex")
    rows=[]
    for w in (48,56):
        for source,rep in (("bank",0),("unseen",1),("unseen",2)):
            domain=f"CIPC90-dense-extension-v1/{w}/{source}/{rep}"
            seed=int.from_bytes(hashlib.sha256(domain.encode()).digest()[:8],"big")
            iid=f"net_dense_w{w}_{source}_r{rep}"
            n,m,data=generate(w,source,seed,bank)
            path=out/(iid+".cnf");path.write_bytes(data)
            sha=hashlib.sha256(data).hexdigest()
            row=dict(id=iid,w=w,n=n,m=m,source=source,rep=rep,seed=seed,seed_domain=domain,sha256=sha,expected=None)
            nn,cs=parse(path);assert (nn,len(cs))==(n,m)
            core,reason=extract(n,cs)
            if core is not None:
                vs,fs,audit,free=core
                seq,width,work=order(vs,fs)
                bound=min(1<<n,(1<<(len(vs)+free))*math.prod(max(t) for _,t in fs))
                row.update(discovered_boundary=len(vs),local_blocks=len(audit),induced_width_upper=width,entry_work=work,bound_bits=bound.bit_length())
            else:row.update(structural_audit="HOLD",reason=reason)
            rows.append(row)
            print("CIPC90_EXTENSION|"+ "|".join(f"{k}={v}" for k,v in row.items()),flush=True)
    (out/"MANIFEST.json").write_text(json.dumps(rows,indent=2)+"\n")
if __name__=="__main__":main()
