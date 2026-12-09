import io, glob, os
from PIL import Image
S=128
lines=[l.split('\t') for l in open('/tmp/sr/out/status.tsv') if not l.startswith('#')]
pages={}
blob=bytearray(); rows=[]
seen={}
for i,h,p,cell in lines:
    p=int(p); cell=int(cell)
    if p not in pages: pages[p]=Image.open(f'/tmp/sr/out/status_{p}.png').convert('RGBA')
    t=pages[p].crop(((cell%16)*S,(cell//16)*S,(cell%16)*S+S,(cell//16)*S+S))
    if h in seen: continue   # the same source icon (many ids share one picture)
    b=io.BytesIO(); t.save(b,'PNG',optimize=True); b=b.getvalue()
    seen[h]=(len(blob),len(b)); rows.append((h,len(blob),len(b))); blob+=b
os.makedirs('/tmp/sr/pack',exist_ok=True)
open('/tmp/sr/pack/status_hd.bin','wb').write(blob)
with open('/tmp/sr/pack/status_hd.tsv','w') as f:
    f.write('# Timeless XI: HD status icons (client/timeless/hdicon.rs `status_hd`): FNV-1a 64 of the source icon (32 x 32 RGBA as dat::statusinfo::icon gives it), offset and length of its 128 x 128 PNG in status_hd.bin\n')
    for h,o,l in rows: f.write(f'{h}\t{o}\t{l}\n')
print(len(rows), len(blob))
