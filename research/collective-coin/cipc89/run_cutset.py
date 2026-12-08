#!/usr/bin/env python3
"""Frozen CIPC89 pilot, sharded execution and exact receipt reconciliation."""
import hashlib,json,math,os,pathlib,re,signal,subprocess,sys,time
P=pathlib.Path
SHARDS=16
LIMIT=900
TARGET=22
def fields(line):
    return dict(x.split("=",1) for x in line.strip().split("|")[1:])
def parse_log(path):
    plan=None; slices={}; result=None
    for line in path.read_text().splitlines():
        if line.startswith("CIPC89_PLAN|"):
            assert plan is None;plan=fields(line)
        elif line.startswith("CIPC89_SLICE|"):
            d=fields(line);i=int(d["id"]);assert i not in slices;slices[i]=d
        elif line.startswith("CIPC89_SHARD|"):
            assert result is None;result=fields(line)
    return plan,slices,result
def execute(binary,case,shard,shards,target,limit,out):
    inp=P("inputs")/(case["id"]+".cnf")
    assert hashlib.sha256(inp.read_bytes()).hexdigest()==case["sha256"]
    out.mkdir(parents=True,exist_ok=True)
    log=out/"solver.log";tim=out/"time.txt";core=min(os.sched_getaffinity(0))
    cmd=["taskset","-c",str(core),"/usr/bin/time","-o",str(tim),"-f","%M","prlimit","--as=6291456000","--",str(binary.resolve()),str(inp),str(shard),str(shards),str(target)]
    start=time.monotonic_ns();timed=False
    with log.open("wb") as f:
        p=subprocess.Popen(cmd,stdout=f,stderr=subprocess.STDOUT,start_new_session=True)
        try:p.wait(timeout=limit)
        except subprocess.TimeoutExpired:
            timed=True
            try:os.killpg(p.pid,signal.SIGKILL)
            except ProcessLookupError:pass
            p.wait()
    elapsed=time.monotonic_ns()-start
    plan,slices,result=parse_log(log)
    status="TIMEOUT" if timed else "OK" if p.returncode==0 and result else "HOLD" if "c s REFUSED" in log.read_text() else "ERROR"
    record=dict(id=case["id"],input_sha256=case["sha256"],binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),status=status,shard=shard,shards=shards,target=target,limit=limit,elapsed_ns=elapsed,plan=plan,slices=list(slices.values()),result=result,rss_kb=tim.read_text().strip() if tim.exists() else None)
    (out/"receipt.json").write_text(json.dumps(record,indent=2)+"\n")
    if status=="OK":
        expected=set(range(shard,int(plan["assignments"]),shards))
        assert set(slices)==expected
        assert int(result["completed"])==len(expected)
        assert sum(int(d["count"]) for d in slices.values())==int(result["count"])
    print("CIPC89_EXEC|"+ "|".join(f"{k}={v}" for k,v in dict(id=case["id"],shard=shard,shards=shards,status=status,elapsed_ns=elapsed,assignments=plan["assignments"] if plan else "UNKNOWN",completed=len(slices),slice_width=plan["slice_width"] if plan else "UNKNOWN",rss=record["rss_kb"]).items()),flush=True)
    return record
def load_cases():
    return json.loads(P("inputs/MANIFEST.json").read_text())
def pilot():
    cases=load_cases();out=P("pilot");binary=P("root/cutset")
    for c in cases:
        if c["w"]!=28:continue
        r=execute(binary,c,0,1,16,180,out/c["id"])
        assert r["status"]=="OK" and r["result"]["count"]==c["expected"],r
        print(f"CIPC89_CALIBRATION|id={c['id']}|status=EXACT|cut={r['plan']['cut']}|assignments={r['plan']['assignments']}",flush=True)
    admitted=[]
    for c in cases:
        if c["w"]!=40:continue
        r=execute(binary,c,0,4096,TARGET,180,out/c["id"])
        if r["status"]=="OK" and len(r["slices"])==1:
            ns=int(r["slices"][0]["elapsed_ns"])
            a=int(r["plan"]["assignments"])
            # Predeclared conservative twofold margin, no extrapolation claim.
            estimate=2*math.ceil(a/SHARDS)*ns//1_000_000_000
            if estimate<=LIMIT-60:
                admitted.append(c["id"])
                print(f"CIPC89_ADMIT|id={c['id']}|assignments={a}|estimated_shard_s={estimate}|status=ADMIT",flush=True)
                continue
        print(f"CIPC89_ADMIT|id={c['id']}|status=HOLD",flush=True)
    matrix={"include":[{"case":case,"shard":i} for case in admitted for i in range(SHARDS)]}
    (out/"matrix.json").write_text(json.dumps(matrix)+"\n")
    with open(os.environ["GITHUB_OUTPUT"],"a") as f:
        f.write("matrix="+json.dumps(matrix,separators=(",",":"))+"\n")
        f.write("run="+("true" if admitted else "false")+"\n")
def shard():
    case=next(c for c in load_cases() if c["id"]==sys.argv[2]);i=int(sys.argv[3]);assert 0<=i<SHARDS
    execute(P("root/cutset"),case,i,SHARDS,TARGET,LIMIT,P("shard-result"))
def aggregate():
    cases=load_cases();m=json.loads(P("pilot/matrix.json").read_text())
    expected={d["case"] for d in m["include"]}
    base_hash=hashlib.sha256(P("root/cutset").read_bytes()).hexdigest()
    report={}
    for c in cases:
        if c["w"]!=40:continue
        cid=c["id"];summary=dict(id=cid,status="HOLD",count=None)
        if cid not in expected:report[cid]=summary;continue
        rows=[]
        for i in range(SHARDS):
            path=P("shards")/f"cutset-{cid}-{i}"/"receipt.json"
            if path.exists():rows.append(json.loads(path.read_text()))
        slices={};common=None;complete=True
        for r in rows:
            assert r["id"]==cid and r["input_sha256"]==c["sha256"] and r["binary_sha256"]==base_hash
            assert r["shards"]==SHARDS and r["target"]==TARGET
            p=r["plan"]
            if p is None:complete=False;continue
            key={k:p[k] for k in ("n","prefix","core","factors","original_width","slice_width","cut","assignments","cut_ids","order")}
            if common is None:common=key
            assert key==common,"plan mismatch"
            ids=set()
            for d in r["slices"]:
                i=int(d["id"]);assert i%SHARDS==r["shard"] and i not in slices and 0<=i<int(p["assignments"])
                slices[i]=int(d["count"]);ids.add(i)
            if r["status"]!="OK":complete=False;continue
            assert ids==set(range(r["shard"],int(p["assignments"]),SHARDS))
            assert sum(slices[i] for i in ids)==int(r["result"]["count"])
        summary.update(shards_received=len(rows),completed_slices=len(slices),plan=common,elapsed_ns=sum(r["elapsed_ns"] for r in rows))
        if len(rows)==SHARDS and complete and common and set(slices)==set(range(int(common["assignments"]))):
            summary.update(status="PROVISIONAL_EXACT_SUM",count=str(sum(slices.values())))
        report[cid]=summary
        print("CIPC89_TOTAL|"+ "|".join(f"{k}={v}" for k,v in summary.items() if k!="plan"),flush=True)
    P("aggregate.json").write_text(json.dumps(report,indent=2)+"\n")
if __name__=="__main__":
    {"pilot":pilot,"shard":shard,"aggregate":aggregate}[sys.argv[1]]()
