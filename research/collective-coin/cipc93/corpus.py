#!/usr/bin/env python3
"""Full public Formal Papers intake, source-linked graph exposures.
Static source only. No upstream scripts executed. Weak labels are reported
witness/repair markers, never truth labels. No private Drive content exported.
"""
import collections,hashlib,json,pathlib,re,sys,tarfile
P=pathlib.Path
DECL=re.compile(r"^\s*(?:(?:private|protected|noncomputable)\s+)*(?:theorem|lemma|def|axiom)\s+([A-Za-z0-9_'.]+)",re.M)
WIT=re.compile(r"counterexample|disproof|refut|witness",re.I)
REP=re.compile(r"repair|amend|correct|hypothes|non.?vacu|assumption",re.I)
WORDS=re.compile(r"[A-Za-z][A-Za-z0-9_]{1,63}")
def paper_key(path):
    p=path.split("/")
    for i,x in enumerate(p[:-2]):
        if x in ("arxiv","journals","books","other"):return "/".join(p[:i+2])
    return None
def sha(b):return hashlib.sha256(b).hexdigest()
def fold(k):return "holdout" if int(sha(k.encode())[:8],16)%5==0 else "train"
def scan(repo,rev,archive,out):
    papers={};files=0;size=0;skipped=0;library=0;manifest=[]
    with tarfile.open(archive,"r|gz") as tar:
        for m in tar:
            if not m.isfile():continue
            path=m.name.partition("/")[2]
            f=tar.extractfile(m);assert f is not None
            h=hashlib.sha256();buf=bytearray()
            want=path.endswith((".lean","README.md","formalization.yaml"))
            if want and m.size>16*1024*1024:want=False;skipped+=1
            for chunk in iter(lambda:f.read(1024*1024),b""):
                h.update(chunk);size+=len(chunk)
                if want:buf.extend(chunk)
            files+=1;dig=h.hexdigest()
            manifest.append([path,dig,m.size])
            k=paper_key(path)
            if k is None:
                library+=int(path.endswith(".lean"));continue
            r=papers.setdefault(k,dict(repo=repo,rev=rev,path=k,split=fold(k),declarations=0,witnesses=[],repairs=[],terms={},metadata=None,readme=None))
            if not want:continue
            s=buf.decode("utf-8",errors="replace")
            if path==k+"/README.md":
                r["readme"]=dig
                r["terms"]=dict(collections.Counter(WORDS.findall(s.lower())).most_common(128))
            elif path==k+"/formalization.yaml":
                r["metadata"]=dict(sha256=dig,text=s)
            elif path.endswith(".lean"):
                names=DECL.findall(s);r["declarations"]+=len(names)
                r["witnesses"].extend([path,n] for n in names if WIT.search(n))
                r["repairs"].extend([path,n] for n in names if REP.search(n))
    out.mkdir(parents=True,exist_ok=True)
    (out/"files.jsonl").write_text("".join(json.dumps(x,separators=(",",":"))+"\n" for x in sorted(manifest)))
    (out/"papers.jsonl").write_text("".join(json.dumps(papers[k],sort_keys=True,separators=(",",":"))+"\n" for k in sorted(papers)))
    s=dict(repo=repo,rev=rev,files=files,bytes=size,papers=len(papers),lean_declarations=sum(r["declarations"] for r in papers.values()),reported_witness_names=sum(len(r["witnesses"]) for r in papers.values()),reported_repair_names=sum(len(r["repairs"]) for r in papers.values()),library_lean_files=library,oversize_text_skipped=skipped)
    (out/"summary.json").write_text(json.dumps(s)+"\n")
    print("CIPC93_SCAN|"+"|".join(f"{k}={v}" for k,v in s.items()),flush=True)
def merge(plan,root,out):
    pins=json.loads(plan.read_text());stats=collections.Counter();train=collections.Counter();reverse=collections.Counter();hold=collections.Counter();seen=set();counts=collections.Counter();missing=[]
    with (out/"paper-index.jsonl").open("w") as idx:
        for item in pins:
            d=root/item["repo"]
            if not (d/"summary.json").exists():missing.append(item["repo"]);continue
            s=json.loads((d/"summary.json").read_text());assert s["rev"]==item["rev"] and s["repo"]==item["repo"]
            stats.update({k:v for k,v in s.items() if isinstance(v,int)})
            for line in (d/"papers.jsonl").open():
                r=json.loads(line);k=r["path"];assert (r["repo"],k) not in seen;seen.add((r["repo"],k))
                idx.write(line);counts[r["split"]]+=1
                # Weakly supervised document co-occurrence, not proof of a
                # witness/repair relationship. Split by work identifier.
                if r["split"]=="holdout":
                    hold["papers"]+=1;hold["witness_marked"]+=bool(r["witnesses"]);continue
                for t in r["terms"]:
                    train[t]+=1
                    if r["witnesses"]:reverse[t]+=1
    bank=dict(schema="integer-document-edge-bank-v1",scope="reported witness retrieval only; no theorem truth inference",forward=dict(sorted(train.items())),reverse=dict(sorted(reverse.items())),train_papers=counts["train"])
    (out/"edge-bank.json").write_text(json.dumps(bank,separators=(",",":"),sort_keys=True)+"\n")
    # Freeze bank before replay. A simple integer score for finding papers
    # with a named witness, not detecting a mathematical mistake.
    labels=collections.Counter()
    for line in (out/"paper-index.jsonl").open():
        r=json.loads(line)
        if r["split"]!="holdout":continue
        # Ignore direct label tokens. Document lexical similarity only.
        ts=[t for t in r["terms"] if not WIT.search(t) and not REP.search(t) and train[t]>=5]
        num=sum(reverse[t]*10000//train[t] for t in ts)
        pred=bool(ts and num>=5000*len(ts))
        truth=bool(r["witnesses"])
        labels[("TP" if truth else "FP") if pred else ("FN" if truth else "TN")]+=1
    summary=dict(expected_repos=len(pins),complete_repos=len(pins)-len(missing),missing=missing,stats=dict(stats),split=dict(counts),holdout_marker_confusion=dict(labels),status="COMPLETE_INVENTORY" if not missing and not stats["oversize_text_skipped"] else "HOLD_PARTIAL",trained_gnn="NOT_RUN",lean_replay="NOT_RUN")
    (out/"summary.json").write_text(json.dumps(summary,indent=2)+"\n")
    print("CIPC93_COLLECTIVE|"+json.dumps(summary,separators=(",",":")),flush=True)
if __name__=="__main__":
    if sys.argv[1]=="scan":scan(sys.argv[2],sys.argv[3],P(sys.argv[4]),P(sys.argv[5]))
    elif sys.argv[1]=="merge":merge(P(sys.argv[2]),P(sys.argv[3]),P(sys.argv[4]))
