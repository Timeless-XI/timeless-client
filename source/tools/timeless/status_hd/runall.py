import numpy as np, os, glob, esrgan, hdstatus, sys
from PIL import Image
model=sys.argv[1]; out=sys.argv[2]
os.makedirs(out,exist_ok=True)
s=esrgan.session(model)
ids=sorted(int(os.path.basename(p)[:-4]) for p in glob.glob('/tmp/st/*.raw') if '_' not in os.path.basename(p))
for i in ids:
    src=hdstatus.load(i)
    if src[...,3].max()==0: continue
    o=hdstatus.hd(s,src)
    Image.fromarray((np.clip(o,0,1)*255+0.5).astype(np.uint8)).save(f'{out}/{i}.png')
print(len(ids))
