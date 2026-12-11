#!/usr/bin/env python3
"""One preregistered w48 case. Bounded pilot; full run authorized by explicit launch receipt or dispatch."""
import hashlib,json,os,pathlib,sys
P=pathlib.Path
sys.path.insert(0,str(P(__file__).resolve().parent.parent/"cipc89"))
from run_cutset import execute
CASE="net_dense_w48_unseen_r2"
SHA="7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9"
SHARDS=128
TARGET=22
LIMIT=1200
PILOT_LIMIT=180
PROBE_SHARDS=1<<24

def load():
    rows=json.loads(P("inputs/MANIFEST.json").read_text())
    r=next(r for r in rows if r["id"]==CASE)
    assert r["sha256"]==SHA and int(r["n"])==3480 and int(r["m"])==13543
    assert hashlib.sha256((P("inputs")/(CASE+".cnf")).read_bytes()).hexdigest()==SHA
    return r

def plan_key(r):
    p=r["plan"]
    return {k:p[k] for k in ("n","prefix","core","factors","original_width","slice_width","cut","assignments","cut_ids","order","work_per_slice")}

def pilot():
    c=load();binary=P("root/cutset")
    rows=json.loads(P("inputs/MANIFEST.json").read_text())
    for r in rows:
        if int(r["w"])!=28:continue
        x=execute(binary,r,0,1,16,PILOT_LIMIT,P("pilot/calibration")/r["id"])
        assert x["status"]=="OK" and x["result"]["count"]==str(r["expected"])
    first=execute(binary,c,0,PROBE_SHARDS,TARGET,PILOT_LIMIT,P("pilot/probe-0"))
    probes=[first];admit=False;summary=dict(case=CASE,sha256=SHA,status="HOLD_PILOT",probes=[])
    if first["status"]=="OK" and len(first["slices"])==1:
        n=int(first["plan"]["assignments"])
        assert n==8192 and int(first["plan"]["cut"])==13 and int(first["plan"]["slice_width"])==22
        for i in sorted({n//3,n-1}-{0}):
            probes.append(execute(binary,c,i,PROBE_SHARDS,TARGET,PILOT_LIMIT,P("pilot")/f"probe-{i}"))
        if all(x["status"]=="OK" and len(x["slices"])==1 and plan_key(x)==plan_key(first) for x in probes):
            worst=max(int(x["slices"][0]["elapsed_ns"]) for x in probes)
            prefix=max(int(x["plan"]["plan_ns"]) for x in probes)
            # Conservative engineering admission estimate, not a proven runtime bound.
            shard_ns=prefix+2*((n+SHARDS-1)//SHARDS)*worst
            admit=shard_ns<=(LIMIT-120)*10**9
            summary.update(status="ADMIT" if admit else "HOLD_BUDGET",plan=plan_key(first),
                           projected_shard_ns=str(shard_ns),projected_all_worker_ns=str(shard_ns*SHARDS))
    summary["probes"]=[dict(status=x["status"],shard=x["shard"],slices=x["slices"],elapsed_ns=x["elapsed_ns"]) for x in probes]
    P("pilot/admission.json").write_text(json.dumps(summary,indent=2)+"\n")
    print("CIPC98_ADMISSION|"+json.dumps({k:v for k,v in summary.items() if k!="probes"},separators=(",",":")),flush=True)
    with open(os.environ["GITHUB_OUTPUT"],"a") as h:h.write("admit="+str(admit).lower()+"\n")

def shard():
    c=load();i=int(sys.argv[2]);assert 0<=i<SHARDS
    x=execute(P("root/cutset"),c,i,SHARDS,TARGET,LIMIT,P("receipt"))
    assert x["status"]=="OK",x["status"]
    p=P("receipt/receipt.json");P("receipt/SHA256SUMS").write_text(hashlib.sha256(p.read_bytes()).hexdigest()+"  receipt.json\n")

def aggregate():
    c=load();pilot=json.loads(P("pilot/admission.json").read_text());common=pilot.get("plan")
    slices={};rows=[];complete=True
    binary_hash=hashlib.sha256(P("root/cutset").read_bytes()).hexdigest()
    for i in range(SHARDS):
        p=P("shards")/f"frontier-{i}"/"receipt.json"
        if not p.exists():complete=False;continue
        raw=p.read_bytes();assert (p.parent/"SHA256SUMS").read_text()==hashlib.sha256(raw).hexdigest()+"  receipt.json\n"
        r=json.loads(raw);rows.append(r)
        assert r["input_sha256"]==SHA and r["id"]==CASE and r["binary_sha256"]==binary_hash
        assert r["shard"]==i and r["shards"]==SHARDS and r["target"]==TARGET
        if r["status"]!="OK":complete=False
        if r["plan"] is None:complete=False;continue
        assert plan_key(r)==common
        seen=set()
        for d in r["slices"]:
            j=int(d["id"]);assert 0<=j<int(common["assignments"]) and j%SHARDS==i and j not in slices
            slices[j]=int(d["count"]);seen.add(j)
        if r["status"]=="OK":
            assert seen==set(range(i,int(common["assignments"]),SHARDS))
            assert sum(slices[j] for j in seen)==int(r["result"]["count"])
    exact=bool(complete and len(rows)==SHARDS and common and set(slices)==set(range(int(common["assignments"]))))
    result=dict(case=CASE,sha256=SHA,plan=common,shards=len(rows),completed_slices=len(slices),aggregate_worker_wall_ns=str(sum(r["elapsed_ns"] for r in rows)),
                status="PROVISIONAL_EXACT_SUM" if exact else "HOLD_INCOMPLETE",count=str(sum(slices.values())) if exact else None,
                independent_full_integer_check="NOT_RUN")
    if exact:
        assert int(result["count"])<=1<<int(c["n"])
        for probe in pilot["probes"]:
            for d in probe["slices"]:assert slices[int(d["id"])]==int(d["count"])
    P("aggregate.json").write_text(json.dumps(result,indent=2)+"\n");print("CIPC98_TOTAL|"+json.dumps(result,separators=(",",":")),flush=True)
    assert exact

if __name__=="__main__":{"pilot":pilot,"shard":shard,"aggregate":aggregate}[sys.argv[1]]()
