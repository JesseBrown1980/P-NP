#!/usr/bin/env python3
"""CIPC103: small source valuation messages certify divisors of exact bucket sums.
Research adapter, Python integers; not native acceptance. See protocol.
"""
import argparse,hashlib,itertools,json,math,pathlib,random,resource,subprocess,sys,time,zipfile
import numpy as np
P=pathlib.Path

def load_source(path,case):
    with zipfile.ZipFile(path) as z:
        c=next(r for r in json.loads(z.read('inputs/MANIFEST.json')) if r['id']==case)
        data=z.read('inputs/'+case+'.cnf')
    assert hashlib.sha256(data).hexdigest()==c['sha256']
    cls=[];pending=[]
    for line in data.decode().splitlines():
        t=line.split()
        if not t or t[0]=='c':continue
        if t[0]=='p':n,m=map(int,t[2:]);continue
        for l in map(int,t):
            if l:pending.append(l)
            else:cls.append(tuple(pending));pending=[]
    assert (n,m)==(c['n'],c['m']) and len(cls)==m and not pending
    adj=[set() for _ in range(n+1)]
    for cl in cls:
        vs=set(map(abs,cl))
        for v in vs:adj[v]|=vs-{v}
    boundary={v for v in range(1,n+1) if len(adj[v])>7};remaining=set(range(1,n+1))-boundary
    blocks=[];owner={}
    while remaining:
        block={min(remaining)};remaining-=block;todo=list(block)
        while todo:
            nb=adj[todo.pop()]&remaining;remaining-=nb;block|=nb;todo.extend(nb)
        for v in block:owner[v]=len(blocks)
        blocks.append(block)
    groups=[[] for _ in blocks]
    for cl in cls:
        hits={owner[abs(l)] for l in cl if abs(l) in owner};assert len(hits)==1
        groups[hits.pop()].append(cl)
    fs=[];free=0
    for block,cl in zip(blocks,groups):
        if not cl:assert len(block)==1;free+=1;continue
        ends=sorted(set().union(*(adj[v] for v in block))-block);assert len(ends)<=2 and len(block)<=6 and set(ends)<=boundary
        vs=ends+sorted(block);idx={v:i for i,v in enumerate(vs)};tab=[0]*(1<<len(ends))
        for x in range(1<<len(vs)):
            if all(any(bool(x&(1<<idx[abs(l)]))==(l>0) for l in cl0) for cl0 in cl):tab[x&((1<<len(ends))-1)]+=1
        fs.append((tuple(ends),tab))
    assert len(boundary)==c['w'];return c,sorted(boundary),fs,free

def factor(n):
    d={};p=2
    while p*p<=n:
        while n%p==0:n//=p;d[p]=d.get(p,0)+1
        p+=1
    if n>1:d[n]=d.get(n,0)+1
    return d

def gcd_array(a,stats):
    g=0
    for x in a.flat:
        stats['gcd_calls']+=1;g=math.gcd(g,int(x))
        if g==1:break
    return g

def initial_cert(s,a):
    vals=[factor(max(1,int(x))) for x in a.flat]
    return {p:[(s,np.array([d.get(p,0) for d in vals],dtype=np.int64).reshape(a.shape))] for p in sorted(set().union(*(set(d) for d in vals)))}

def derive(hit,v,cap,stats):
    """Pointwise lower bound on prime valuations. Small scopes only."""
    primes=sorted(set().union(*(set(c) for _,_,c in hit)));out={};divisor=1;exponents={}
    for p in primes:
        tables=[(s,a) for _,_,c in hit for s,a in c.get(p,[])]
        carry=[(s,a) for s,a in tables if v not in s];groups=[]
        for s,a in sorted(((s,a) for s,a in tables if v in s),key=lambda t:(-len(t[0]),t[0])):
            choices=[(len(S|set(s)),i) for i,(S,_) in enumerate(groups) if len(S|set(s))<=cap]
            if choices:
                _,i=min(choices);S,G=groups[i];S.update(s);G.append((s,a))
            else:groups.append((set(s),[(s,a)]))
        for S,G in groups:
            sc=tuple(sorted(S));assert len(sc)<=cap and v in sc
            a=np.zeros((2,)*len(sc),dtype=np.int64)
            for s,b in G:a+=b.reshape(tuple(2 if u in s else 1 for u in sc))
            stats['certificate_entries']+=int(a.size)
            carry.append((tuple(u for u in sc if u!=v),np.asarray(a.min(axis=sc.index(v)))))
        lower=0;new=[]
        for s,a in carry:
            m=int(a.min());assert m>=0;lower+=m;b=a-m
            if b.any():new.append((s,b))
        if new:out[p]=new
        if lower:divisor*=p**lower;exponents[p]=lower
    return divisor,out,exponents

def contract(vs,fs,seq,free,mode,cap=8,audit=False):
    assert mode in ('baseline','gcd','source') and cap>=2
    pos={v:i for i,v in enumerate(seq)};assert set(pos)==set(vs)
    buckets={v:[] for v in vs};scale=1<<free
    stats=dict(entries=0,retained_bits=0,max_retained_entry_bits=0,gcd_calls=0,output_gcd_calls=0,normalizations=0,certificate_entries=0,certificate_ns=0,derived_divisions=0,divisor_bits=0,source_divisors=[])
    def put(s,a,c,measure=False):
        nonlocal scale
        if s:
            if measure:
                bits=[int(x).bit_length() for x in a.flat];stats['retained_bits']+=sum(bits);stats['max_retained_entry_bits']=max(stats['max_retained_entry_bits'],max(bits))
            buckets[min(s,key=pos.get)].append((s,a,c))
        else:scale*=int(a.item())
    for s,t in fs:
        a=np.array(t,dtype=object).reshape((2,)*len(s),order='F')
        if mode!='baseline':
            g=gcd_array(a,stats)
            if g>1:scale*=g;a=np.asarray(a//g,dtype=object);stats['normalizations']+=1
        c=initial_cert(s,a) if mode=='source' else {}
        put(s,a,c)
    for v in seq:
        hit=buckets[v];buckets[v]=[]
        if not hit:scale*=2;continue
        sc=tuple(sorted(set().union(*(set(s) for s,a,c in hit))))
        c={};g=1;exp={}
        if mode=='source':
            t=time.monotonic_ns();g,c,exp=derive(hit,v,cap,stats);stats['certificate_ns']+=time.monotonic_ns()-t
        # Same full-table contraction in every arm. No topology or entry change.
        a=np.ones((2,)*len(sc),dtype=object)
        for s,b,_ in hit:a*=b.reshape(tuple(2 if u in s else 1 for u in sc))
        res=np.asarray(a.sum(axis=sc.index(v)),dtype=object);del a
        stats['entries']+=res.size
        if mode=='gcd':
            before=stats['gcd_calls'];g=gcd_array(res,stats);stats['output_gcd_calls']+=stats['gcd_calls']-before
        if mode=='source' and audit:
            assert all(int(x)%g==0 for x in res.flat),('bad divisor',v,g)
        if g>1:
            scale*=g;res=np.asarray(res//g,dtype=object);stats['normalizations']+=1
            if mode=='source':
                stats['derived_divisions']+=int(res.size);stats['divisor_bits']+=g.bit_length();stats['source_divisors'].append(dict(v=v,exponents=exp,entries=int(res.size)))
        outscope=tuple(u for u in sc if u!=v)
        assert all(set(s)<=set(outscope) for tables in c.values() for s,_ in tables)
        put(outscope,res,c,True)
    assert all(not b for b in buckets.values());stats['scalar_bits']=scale.bit_length();return scale,stats

def controls():
    r=random.Random(103)
    for n in range(2,9):
        for _ in range(12):
            vs=list(range(n));fs=[(tuple(sorted(r.sample(vs,2))),[r.randrange(0,17) for _ in range(4)]) for _ in range(2*n)];seq=vs[:];r.shuffle(seq)
            exact=sum(math.prod(t[sum(((x>>v)&1)<<j for j,v in enumerate(s))] for s,t in fs) for x in range(1<<n))
            for mode in ('baseline','gcd','source'):
                assert contract(vs,fs,seq,0,mode,3,True)[0]==exact
    # Planted correlated valuations: neither primitive factor divisible by 2;
    # their product is uniformly divisible by 2, even before summing.
    fs=[((0,1),[2,1,2,1]),((0,1),[1,2,1,2])]
    z,s=contract([0,1],fs,[0,1],0,'source',3,True);assert z==8 and s['source_divisors'][0]['exponents'][2]==1
    print('CIPC103_CONTROLS|random=84|planted=1|status=PASS',flush=True)

def run_case(args):
    c,vs,fs,free=load_source(args.zip,args.case)
    records=json.loads(P(args.orders).read_text())['rows'];by={x['id']:x for x in records}
    if c['w']==28:
        row=by[c['id']];assert row['source_sha256']==c['sha256'];seq=row['order'];work=row['baseline']['entries'];expected=c['expected']
    else:
        assert c['id']=='net_dense_w48_unseen_r2' and c['sha256']=='7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9'
        cut=[45,25,41,5,4,32,47,7,28,44,2,17,6];oi=[43,8,13,42,23,9,0,1,34,3,19,37,10,11,12,14,15,16,18,20,21,22,24,26,27,29,30,31,33,35,36,38,39,40,46]
        seq=[vs[i] for i in oi];fixed={vs[i]:(args.slice>>j)&1 for j,i in enumerate(cut)};assert set(seq)==set(vs)-set(fixed)
        restricted=[]
        for s,t in fs:
            keep=tuple(v for v in s if v not in fixed);base=sum(fixed[v]<<j for j,v in enumerate(s) if v in fixed);axes=[j for j,v in enumerate(s) if v not in fixed]
            restricted.append((keep,[t[base|sum(((w>>i)&1)<<j for i,j in enumerate(axes))] for w in range(1<<len(keep))]))
        fs=restricted;vs=sorted(seq);work=17504319;expected=None
    t=time.monotonic_ns();z,stats=contract(vs,fs,seq,free,args.mode,args.cap);ns=time.monotonic_ns()-t
    assert stats['entries']==work
    if expected is not None:assert str(z)==str(expected)
    print(json.dumps(dict(id=c['id'],sha256=c['sha256'],slice=args.slice if c['w']==48 else None,mode=args.mode,cap=args.cap,elapsed_ns=ns,peak_rss_kib=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,count=str(z),count_sha256=hashlib.sha256(str(z).encode()).hexdigest(),**stats)),flush=True)

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('--controls',action='store_true');p.add_argument('--zip');p.add_argument('--orders');p.add_argument('--case');p.add_argument('--mode',default='source');p.add_argument('--cap',type=int,default=8);p.add_argument('--slice',type=int,default=0);a=p.parse_args()
    if a.controls:controls()
    else:run_case(a)
