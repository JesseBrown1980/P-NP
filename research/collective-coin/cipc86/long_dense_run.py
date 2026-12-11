#!/usr/bin/env python3
"""Extended, separate verification; no changes to the CIPC86 baseline."""
import csv,hashlib,json,os,pathlib,re,signal,subprocess,sys,tempfile,time
root=pathlib.Path(sys.argv[1]).resolve()
build=pathlib.Path(sys.argv[2]).resolve()
out=pathlib.Path(sys.argv[3]).resolve()
out.mkdir(parents=True,exist_ok=True)
limit=1800
mem=6000
core=min(os.sched_getaffinity(0))
cases=json.loads((root/"MANIFEST.json").read_text())
solvers=[
 ("d4",build/"d4/d4",None,["-mc"]),
 ("sharpsat_td",build/"sharpsat-td/bin/sharpSAT",build/"sharpsat-td/bin",["-decot","60","-decow","100","-tmpdir","{tmp}","-cs","2500"]),
 ("ganak",build/"ganak/build/ganak",None,["--mode","0","--prob","0","--appmct","-1","--threads","1"]),
]
fields=["instance","solver","status","count","wall_s","rss_kb","returncode","timeout_s","mem_mb","core","binary_sha256","input_sha256"]
counts={}
with (out/"runs.csv").open("w",newline="") as f:
 w=csv.DictWriter(f,fieldnames=fields);w.writeheader()
 for c in cases:
  path=root/(c["id"]+".cnf")
  sha=hashlib.sha256(path.read_bytes()).hexdigest()
  assert sha==c["sha256"]
  for name,binary,cwd,args in solvers:
   row=dict(instance=c["id"],solver=name,timeout_s=limit,mem_mb=mem,core=core,input_sha256=sha)
   if not binary.is_file():
    row["status"]="BUILD_UNAVAILABLE";w.writerow(row);f.flush()
    print("DENSE86_RESULT|"+ "|".join(f"{k}={v}" for k,v in row.items()),flush=True)
    continue
   row["binary_sha256"]=hashlib.sha256(binary.read_bytes()).hexdigest()
   print(f"DENSE86_START|instance={c['id']}|solver={name}|timeout_s={limit}|mem_mb={mem}|core={core}",flush=True)
   with tempfile.TemporaryDirectory(prefix="cipc86long_") as tmp:
    tf=pathlib.Path(tmp)/"time.txt"
    cmd=["taskset","-c",str(core),"/usr/bin/time","-o",str(tf),"-f","%e %M %x","prlimit",f"--as={mem*1024*1024}","--",str(binary)]+[a.format(tmp=tmp) for a in args]+[str(path)]
    log=out/(c["id"]+"_"+name+".log")
    start=time.monotonic();timed=False
    with log.open("wb") as stream:
     p=subprocess.Popen(cmd,cwd=cwd or tmp,stdout=stream,stderr=subprocess.STDOUT,start_new_session=True)
     try:p.wait(timeout=limit)
     except subprocess.TimeoutExpired:
      timed=True
      try:os.killpg(p.pid,signal.SIGKILL)
      except ProcessLookupError:pass
      p.wait()
    row["wall_s"]=round(time.monotonic()-start,4);row["returncode"]=p.returncode
    if tf.exists():
     try:row["rss_kb"]=int(tf.read_text().strip().split()[-2])
     except (ValueError,IndexError):pass
    # Keep full output on disk; only parse complete exact-count lines.
    hits=[]
    oom=False
    with log.open(errors="replace") as s:
     for line in s:
      match=re.fullmatch(r"c s exact arb int (\d+)\s*",line) or re.fullmatch(r"s (\d+)\s*",line)
      if match:hits.append(match.group(1))
      if re.search(r"bad_alloc|out of memory|Cannot allocate|MemoryError",line,re.I):oom=True
    if timed:row["status"]="TIMEOUT"
    elif hits and len(set(hits))==1 and p.returncode in (0,10,20):
     row["status"]="OK";row["count"]=hits[-1];counts.setdefault(c["id"],{})[name]=hits[-1]
    elif oom or p.returncode in (137,-9):row["status"]="MEMOUT"
    else:row["status"]="ERROR"
   w.writerow(row);f.flush()
   print("DENSE86_RESULT|"+ "|".join(f"{k}={v}" for k,v in row.items()),flush=True)
report={}
for c in cases:
 r=counts.get(c["id"],{})
 report[c["id"]]={"counts":r,"verification":"UNSOLVED" if not r else "DISAGREEMENT" if len(set(r.values()))!=1 else "CROSS_CHECKED" if len(r)>=2 else "SINGLE_SOLVER"}
 print("DENSE86_VERIFY|instance="+c["id"]+"|status="+report[c["id"]]["verification"],flush=True)
(out/"verification.json").write_text(json.dumps(report,indent=2)+"\n")
assert all(r["verification"]!="DISAGREEMENT" for r in report.values())
