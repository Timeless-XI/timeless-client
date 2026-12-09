import numpy as np, glob, os, json, struct, hdstatus
from PIL import Image
ids=sorted(int(os.path.basename(p)[:-4]) for p in glob.glob('/tmp/sr/a6/*.png'))
def fnv(b):
    h=0xcbf29ce484222325
    for x in b: h=((h^x)*0x100000001b3)&0xFFFFFFFFFFFFFFFF
    return h
S=128; COLS=16
os.makedirs('/tmp/sr/out',exist_ok=True)
tiles=[]; index=[]
for i in ids:
    raw=open(f'/tmp/st/{i}.raw','rb').read()
    src=hdstatus.load(i); hd=np.asarray(Image.open(f'/tmp/sr/a6/{i}.png')).astype(np.float32)/255
    f=hdstatus.faithful(src,hd)
    tiles.append(Image.fromarray((np.clip(f,0,1)*255+.5).astype(np.uint8)))
    index.append((i, fnv(raw[8:])))
PER=256  # tiles per page (16 x 16 = 2048 px square)
pages=[]
for p in range(0,len(tiles),PER):
    chunk=tiles[p:p+PER]; rows=(len(chunk)+COLS-1)//COLS
    im=Image.new('RGBA',(COLS*S,rows*S),(0,0,0,0))
    for k,t in enumerate(chunk): im.paste(t,((k%COLS)*S,(k//COLS)*S))
    name=f'status_{p//PER}.png'; im.save(f'/tmp/sr/out/{name}',optimize=True); pages.append(name)
with open('/tmp/sr/out/status.tsv','w') as fo:
    fo.write('# Timeless XI: HD status icons (large set, file 87): id, FNV-1a 64 of the source icon (statusinfo::icon RGBA), page, cell\n')
    for k,(i,h) in enumerate(index): fo.write(f'{i}\t{h:016x}\t{k//PER}\t{k%PER}\n')
print(len(index), pages)
