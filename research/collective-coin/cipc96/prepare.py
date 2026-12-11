#!/usr/bin/env python3
"""Independent exact Python reference; existing JSON manifests are offline inputs.
Native matrix descriptors, room queries and receipts contain no JSON.
"""
import hashlib,itertools,math,pathlib,random,sys,json
P=pathlib.Path
base=P(__file__).resolve().parent.parent
sys.path.insert(0,str(base/"cipc89-audit"))
from structure import parse,extract
def sha(b):return hashlib.sha256(b).hexdigest()
def history(fs,seq):
    active=[(frozenset(s),frozenset(),frozenset([i])) for i,(s,t) in enumerate(fs) if s]
    out=[]
    for v in seq:
        hit=[x for x in active if v in x[0]];active=[x for x in active if v not in x[0]]
        if not hit:continue
        e=frozenset([v]).union(*(x[1] for x in hit))
        s=frozenset().union(*(x[0] for x in hit))-{v}
        ids=frozenset().union(*(x[2] for x in hit))
        assert not e&s
        row=(tuple(sorted(e)),tuple(sorted(s)),[fs[i] for i in sorted(ids)])
        out.append(row)
        if s:active.append((s,e,ids))
    return out

def reference(e,s,fs,indices):
    # Separate evaluator: factor each latent assignment into its internal
    # weight and one unary weight pair per retained variable. Python exact ints.
    epos={v:i for i,v in enumerate(e)}
    spos={v:i for i,v in enumerate(s)}
    out={a:0 for a in indices}
    for z in range(1<<len(e)):
        internal=1;weights=[[1,1] for _ in s]
        for vs,t in fs:
            idx=sum(((z>>epos[v])&1)<<i for i,v in enumerate(vs) if v in epos)
            external=[(i,v) for i,v in enumerate(vs) if v not in epos]
            if not external:internal*=t[idx]
            else:
                assert len(external)==1
                i,v=external[0];p=spos[v]
                weights[p][0]*=t[idx];weights[p][1]*=t[idx|(1<<i)]
            if not internal:break
        if internal:
            for a in indices:
                out[a]+=internal*math.prod(w[(a>>i)&1] for i,w in enumerate(weights))
    return out

def emit(cid,source,e,s,fs,expected=None):
    root=P("packets")/cid;root.mkdir(parents=True,exist_ok=True)
    assert len(e)<=14 and len(e)+len(s)<=56
    where={v:i for i,v in enumerate(e+s)}
    lines=[f"HEBCVM1 {source} {len(e)} {len(s)} {len(fs)}"]
    for vs,t in fs:
        assert set(vs)<=set(where) and (not vs or set(vs)&set(e))
        lines.append(" ".join(map(str,[len(vs),*[where[v] for v in vs],*t])))
    raw=("\n".join(lines)+"\n").encode();(root/"matrix.hbi").write_bytes(raw)
    extent=1<<len(s);rooms=(extent+26)//27
    rng=random.Random(int(source[:16],16))
    selected=sorted({0,rooms//2,rooms-1,rng.randrange(rooms)})
    indices=[a for r in selected for a in range(r*27,min((r+1)*27,extent))]
    ref=reference(e,s,fs,indices)
    if expected is not None:assert ref=={0:int(expected)},cid
    queries=[]
    for r in selected:
        body="".join(f"CELL|index={a}|value={ref[a]:x}|json=0\n" for a in range(r*27,min((r+1)*27,extent))).encode()
        queries.append(f"{r} {sha(body)}")
    (root/"queries.hbp").write_text("\n".join(queries)+"\n")
    (root/"mapping.hbp").write_text(f"MAPPING|source_sha={source}|descriptor_sha={sha(raw)}|latent={','.join(map(str,e))}|retained={','.join(map(str,s))}|json=0\n")
    print(f"CIPC96_PLAN|id={cid}|source_sha={source}|descriptor_sha={sha(raw)}|extent={extent}|descriptor_bytes={len(raw)}|queries={len(selected)}|probes={len(indices)}|root_count_verified={int(expected is not None)}|json=0",flush=True)

def main():
    accepted=json.loads((base/"cipc94/ACCEPTED-WIDTHS.json").read_text())["cases"]
    frozen={r["id"]:r["sha256"] for r in json.loads((base/"cipc90/SCALING-PRE-SOLVE.json").read_text())["cases"]}
    for dirname in ("inputs","extension"):
        root=P(dirname)
        for c in json.loads((root/"MANIFEST.json").read_text()):
            path=root/(c["id"]+".cnf");source=sha(path.read_bytes());assert source==c["sha256"]
            if dirname=="extension":assert source==frozen[c["id"]]
            n,cls=parse(path);assert (n,len(cls))==(c["n"],c["m"])
            core,reason=extract(n,cls);assert core is not None,reason
            vs,fs,audit,free=core;assert free==0
            a=next(a for a in accepted if a["id"]==c["id"])
            ix={v:i+1 for i,v in enumerate(vs)}
            edges=sorted({tuple(sorted((ix[s[0]],ix[s[1]]))) for s,t in fs if len(s)==2})
            gr=f"p tw {len(vs)} {len(edges)}\n"+"".join(f"{u} {v}\n" for u,v in edges)
            assert sha(gr.encode())==a["graph_sha256"]
            seq=[vs[i-1] for i in a["order"]]
            e,s,source_fs=max(history(fs,seq),key=lambda row:len(row[1]))
            assert len(s)==a["tw"]
            emit(c["id"],source,e,s,source_fs)
            if c["w"]==14:
                emit(c["id"]+"_full_count",source,tuple(vs),(),fs,c["expected"])
if __name__=="__main__":main()
