"""Integer-only bridge probe: CIPC59 SAT descriptors -> CIPC125 C3 triple addresses.
Index adapter only; the authenticated CIPC59 bank remains the payload store.
"""
import json, hashlib, math, sys, zipfile
from pathlib import Path
from collections import Counter, defaultdict

P=Path(__file__).resolve().parent
archive=Path(sys.argv[1]) if len(sys.argv)>1 else P/'cipc59_stateful_addresses.zip'
raw_archive=archive.read_bytes()
assert hashlib.sha256(raw_archive).hexdigest() == '3fce58ac77ce019f764d11a435b6e345fa272ebb8bdb8b7eff27cefd95bd7ff6'
with zipfile.ZipFile(archive) as z:
    assert z.testzip() is None
    bank_raw=z.read('bank.json')
bank=json.loads(bank_raw)

def prime(n):
    return n >= 2 and all(n % d for d in range(2, math.isqrt(n) + 1))

def channels(k):
    N=3**k
    out=[]
    m=1
    while len(out)<3:
        p=m*N+1
        if prime(p):
            h=2
            while pow(pow(h,m,p),N//3,p)==1:
                h+=1
            g=pow(h,m,p)
            assert pow(g,N,p)==1 and pow(g,N//3,p)!=1
            out.append((p,g))
        m+=1
    return out

def decode(y,p,g,k):
    N=3**k
    if not 0<y<p or pow(y,N,p)!=1:
        raise ValueError('not subgroup')
    root=pow(g,N//3,p)
    digits={pow(root,i,p):i for i in range(3)}
    x=0
    step=1
    for _ in range(k):
        u=pow(y*pow(g,-x,p)%p,N//(3*step),p)
        x+=digits[u]*step
        step*=3
    assert pow(g,x,p)==y
    return x

def rank(x):
    a,b,c=x
    n=sum(x)
    return a*(n+1)-a*(a-1)//2+b

def unrank(n,i):
    if not 0<=i<(n+1)*(n+2)//2:
        raise ValueError('rank')
    lo,hi=0,n+1
    while lo+1<hi:
        a=(lo+hi)//2
        if a*(n+1)-a*(a-1)//2<=i:
            lo=a
        else:
            hi=a
    a=lo
    b=i-a*(n+1)+a*(a-1)//2
    return (a,b,n-a-b)

def rot(x):
    return (x[2],x[0],x[1])

def orbit(x):
    return (x,rot(x),rot(rot(x)))

def perm(i,s):
    return 3+(i-3+s)%3 if 3<=i<=5 else i

def image(cs,s):
    transformed={
        tuple(sorted(((1 if l>0 else -1)*perm(abs(l),s) for l in c),key=abs))
        for c in cs
    }
    return [list(c) for c in sorted(transformed)]

def degree(cs):
    return tuple(sum(abs(l)==v for c in cs for l in c) for v in (3,4,5))

def canon(cs):
    return json.dumps(cs,separators=(',',':'),sort_keys=True).encode()

rows=[]
for bank_slot,(key,record) in enumerate(sorted(bank.items())):
    assert hashlib.sha256(canon(record['clauses'])).hexdigest()==key
    for orientation in range(3):
        clauses=image(record['clauses'],orientation)
        if orientation==0:
            assert hashlib.sha256(canon(clauses)).hexdigest()==key
        point=degree(clauses)
        n=sum(point)
        k=1
        while 3**k < (n+1)*(n+2)//2:
            k+=1
        ch=channels(k)
        views=orbit(point)
        residues=[pow(g,rank(views[i]),p) for i,(p,g) in enumerate(ch)]
        recovered=[]
        for i,((p,g),y) in enumerate(zip(ch,residues)):
            view=unrank(n,decode(y,p,g,k))
            recovered.append(orbit(view)[(-i)%3])
        assert recovered==[point]*3
        digest=hashlib.sha256(canon(clauses)).hexdigest()
        rows.append(dict(bank_slot=bank_slot,orientation=orientation,point=point,n=n,k=k,
                         channels=ch,residues=residues,descriptor_sha256=digest))

assert len(rows)==27
assert len({r['descriptor_sha256'] for r in rows})==27
point_counts=Counter(tuple(r['point']) for r in rows)
by_orbit=defaultdict(list)
for r in rows:
    by_orbit[min(orbit(tuple(r['point'])))].append(r)
assert sum(point_counts.values())==27
assert len(point_counts)==24
assert len(by_orbit)==8

# Packet fields: n, k, three 16-bit residues, bank slot, orientation.
# Channel prime/generator tables are deterministically regenerated from k.
encoded=[]
for r in rows:
    b=bytearray([r['n'],r['k']])
    for y in r['residues']:
        b.extend(y.to_bytes(2,'big'))
    b.extend([r['bank_slot'],r['orientation']])
    encoded.append(bytes(b))
assert all(len(x)==10 for x in encoded)

packet_hashes=[hashlib.sha256(b).hexdigest() for b in encoded]
for r,b in zip(rows,encoded):
    n,k=b[0],b[1]
    ys=[int.from_bytes(b[2+i*2:4+i*2],'big') for i in range(3)]
    ch=channels(k)
    roots=[]
    for i,((p,g),y) in enumerate(zip(ch,ys)):
        roots.append(orbit(unrank(n,decode(y,p,g,k)))[(-i)%3])
    assert roots==[tuple(r['point'])]*3
    slot,ori=b[-2:]
    key,rec=sorted(bank.items())[slot]
    rebuilt=image(rec['clauses'],ori)
    assert hashlib.sha256(canon(rebuilt)).hexdigest()==r['descriptor_sha256']
    assert degree(rebuilt)==tuple(r['point'])

tamper_rejections=0
for packet,expected in zip(encoded,packet_hashes):
    for byte_index in range(len(packet)):
        mutant=bytearray(packet)
        mutant[byte_index]^=1
        if hashlib.sha256(mutant).hexdigest()!=expected:
            tamper_rejections+=1
        else:
            raise AssertionError('tamper digest collision')
assert tamper_rejections==len(encoded)*10
assert len(set(encoded))==27

out={
 'schema':'CIPC204-CIPC59-CIPC125-BROWN-TRIPLE-ADDRESS-PROBE-V1',
 'source_archive_sha256':hashlib.sha256(raw_archive).hexdigest(),
 'source_bank_sha256':hashlib.sha256(bank_raw).hexdigest(),
 'records':len(rows),
 'unique_descriptor_digests':len({r['descriptor_sha256'] for r in rows}),
 'unique_degree_points':len(point_counts),
 'unique_c3_orbits':len(by_orbit),
 'degree_point_collisions':{str(k):v for k,v in point_counts.items() if v>1},
 'orbit_collision_sizes':{str(k):len(v) for k,v in by_orbit.items() if len(v)>3},
 'all_three_channel_roundtrips':len(rows)*3,
 'exact_descriptor_rebinds':len(rows),
 'unique_address_packets':len(set(encoded)),
 'byte_mutation_rejections':tamper_rejections,
 'trusted_packet_digest_checks':len(rows),
 'address_packet_bytes_each':10,
 'address_packet_total_bytes':sum(map(len,encoded)),
 'original_bank_bytes':len(bank_raw),
 'interpretation':'Index only. Brown triple residues recover the degree point; bank_slot+orientation selects the authenticated SAT descriptor. Degree/orbit alone is not injective.'
}
(P/'brown_sphere_sat_adapter_probe.json').write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps(out,indent=2))
