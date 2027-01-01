"""Rebuild one or more HLC1 fields from recorded Timeless studio buffers."""
import argparse
import math
from pathlib import Path
import struct
import zlib

import numpy as np
from PIL import Image

guides=Path(__file__).resolve().parent
archive=guides.parents[1]/'crates/vana-client/src/render/layers.bin'


styles=[10*r+s for r in range(1,9) for s in range(1,9)]
views=[2,2.5,3,3.5,4,4.5,5,5.5]
def read(c,i,k=0):
 files=list(captures.glob(f'*/{c}/{k:02}/studio_{views[i]:05.1f}.png'))
 if len(files)!=1:raise RuntimeError(f"Expected one camera buffer for {c}, view {i}, pass {k}, got {len(files)}")
 with Image.open(files[-1])as im:
  return np.array(im.convert('RGB'))
def scale(c):return np.array([-.76 if c//10 in (5,6)else -.40,.44,.456],dtype=np.float32)*1000
def bias(c):return np.array([480 if c//10 in (5,6)else 240,-215,-228],dtype=np.float32)
def raw(c,i):
 rgb=read(c,i)
 tex=read(c,i,2)
 p=read(c,i,1)
 m=(tex[:,:,2]>=105)&(p[:,:,0]>1)
 m&=(np.max(abs(rgb.astype('i2')-p),axis=2)>10)&(np.max(abs(tex.astype('i2')-p),axis=2)>10)
 m&=np.arange(len(m))[:,None]<465
 return rgb,p.astype('f')*scale(c)/255+bias(c),tex,m
def face(c,i):
 rgb,p,tex,m=raw(c,i)
 if m.sum()<4:return rgb[:2,:2],p[:2,:2],tex[:2,:2],m[:2,:2]&False
 y,x=np.where(m)
 crop=np.s_[max(0,y.min()-8):y.max()+9,max(0,x.min()-8):x.max()+9]
 return rgb[crop],p[crop],tex[crop],m[crop]


N=80
def ramp(x,a,b):
 u=np.clip((x-a)/(b-a),0,1)
 return u*u*(3.-2.*u)
def shift(array,i,j):
 return np.roll(array,(-i,-j),axis=(0,1))
def blur(a,n=1):
 for _ in range(n):
  for axis in range(a.ndim):
   a=(np.roll(a,1,axis)+np.roll(a,-1,axis)+2*a)*.25
 return a
def norm(a):
 return np.sqrt(np.sum(a*a,axis=-1))
def pixeldata(c,i):
 rgb,p,t,m=face(c,i)
 assert m.ndim==2
 # Always pad to prevent wrapping near an image edge.
 pad=lambda a:np.pad(a,[(18,18),(18,18)]+([(0,0)]if a.ndim==3 else []))
 m=pad(m);p=pad(p);t=pad(t.astype('f'));rgb=pad(rgb.astype('f'))
 angle=i*math.pi/4
 eye=np.array([.02,-math.cos(angle),math.sin(angle)],dtype='f')
 depth=(p*eye).sum(axis=2)
 scale=1.58 if c//10 in (5,6)else 1.19 if c//10==8 else 1
 w=m.astype('f')
 # Estimate the receiving side of each change of surface. Screen position
 # identifies neighbours, head-local depth rejects unrelated silhouettes.
 shadow=np.zeros_like(w);crest=np.zeros_like(w)
 for dy,dx in [(0,1),(1,0),(1,1),(1,-1)]:
  diag=math.hypot(dx,dy)
  v=shift(p,dy,dx)-p
  dist=norm(v)/scale
  jump=(shift(depth,dy,dx)-depth)/scale
  uv=norm((shift(t,dy,dx)-t)[:,:,:2])
  support=m&shift(m,dy,dx)
  seam=ramp(uv,5,26)
  # Quantisation in the coordinate capture is ~1.7 mm per step.
  score=support*ramp(dist,6.5*diag,14.*diag)*(1-ramp(dist,38,67))*(.38+.62*seam)
  score*=ramp(abs(jump),4.,10.)
  # Never let an isolated tip or a deep space between tails make a halo.
  hit=score*(jump>0)
  opposite=score*(jump<0)
  shadow=np.maximum(shadow,np.maximum(hit,shift(opposite,-dy,-dx)))
  crest=np.maximum(crest,np.maximum(opposite,shift(hit,-dy,-dx)))
 y,x=np.nonzero(m)
 return p[y,x],t[y,x],rgb[y,x],shadow[y,x],crest[y,x],y,x,m.shape
def sample_bounds(c,points):
 q=255*(points-bias(c))/scale(c)
 lo=np.clip(np.floor(q.min(0)-6),0,255).astype(int)
 hi=np.clip(np.ceil(q.max(0)+6),0,255).astype(int)
 return lo,hi
def project(c,p,lo,hi):
 return ((p-bias(c))/scale(c)*255-lo)/(hi-lo)*N-.5
def grid(c,data):
 pts=np.concatenate([v[0]for v in data])
 lo,hi=sample_bounds(c,pts)
 xyz=project(c,pts,lo,hi)
 x,y,z=np.clip(xyz.round().astype('i'),0,N-1).T
 index=(z*N+y)*N+x
 def splat(val):return np.bincount(index,weights=val,minlength=N**3).reshape((N,)*3).astype('f')
 nr=splat(None)
 def channel(k):
  f=np.concatenate([d[k]for d in data])
  return splat(f)
 cut=channel(3);lip=channel(4)
 def scatter(vol,n):
  weight=blur(nr,n)
  return blur(vol,n)/np.maximum(weight,.55)
 soft=scatter(cut,4)
 inner=scatter(cut,1)
 upper=scatter(lip,2)
 ambient=np.clip(.72*soft*6+.28*inner*3,0,1)
 rim=np.clip(upper*5,0,1)
 return lo,hi,ambient,rim,nr


def frame(c,i):
 rgb,p,t,m=raw(c,i)
 y,x=np.where(m)
 if not m.any():return (0,0,672)
 side=max(x.ptp() if hasattr(x,'ptp') else np.ptp(x),np.ptp(y),100)*1.08
 return (int((x.max()+x.min()-side)*.5),int((y.max()+y.min()-side)*.5),int(side))


def unpackguide(c):
 for s in (guides/('guides%d.txt'%(c//10))).read_text().splitlines():
  if not s.startswith(str(c)+' '):continue
  for line in s.split('#')[0][3:].strip().split(';'):
   if not line:continue
   axis,weight,width,*pts=line.split()
   assert len(pts)>=2
   yield int(axis[0]),axis[1:],float(weight)*.01,float(width),np.array([list(map(float,k.split(',')))for k in pts],dtype='f')
def path(c,i,pixels,points):
 l,u,s=frame(c,i)
 y,x=np.where(pixels)
 xy=np.column_stack([x,y])
 prev=None
 for uv in (points*.01*s+[l,u]):
  dist=((xy-uv)**2).sum(1)
  k=np.argmin(dist)
  if dist[k]>(.072*s)**2:continue
  sel=dist<dist[k]+10.
  p=np.median(cache[i][1][pixels][sel],axis=0)
  if prev is None or norm(p-prev)>1:
   yield p
   prev=p
def paint(c,lo,hi,shade,crest):
 global cache
 cache={}
 step=(hi-lo)/255*scale(c)/N
 start=bias(c)+scale(c)*lo/255+.5*step
 unit=1.55 if c//10 in [5,6] else 1.19 if c//10==8 else 1.
 # Distance in model space, cropped to the box around each segment.
 def stroke(pts,weight,width,dir):
  r=width*unit
  segs=norm(np.diff(pts,axis=0))
  at=np.r_[0,np.cumsum(segs)]
  for n,(p,q) in enumerate(zip(pts,pts[1:])):
   if segs[n]>unit*86:continue
   v=q-p
   v2=(v*v).sum()
   if v2<1:continue
   b=np.array([(p-start)/step,(q-start)/step])
   x,y,z=[slice(int(a),int(b)) for a,b in zip(np.maximum(0,np.floor(b.min(0)-r*3/np.abs(step))),np.minimum(N,np.ceil(b.max(0)+r*3/np.abs(step)+1)))]
   if any(t.stop<=t.start for t in (x,y,z)):continue
   zz,yy,xx=np.ogrid[z,y,x]
   d=[a.astype('f')*float(k)+float(b)for a,k,b in zip((xx,yy,zz),step,start-p)]
   def calc(t):
    f=sum(k*a for k,a in zip(v,t))/v2
    f=np.clip(f,0,1)
    run=at[n]+f*segs[n]
    fade=.19+.81*ramp(np.minimum(run,at[-1]-run),0,min(1.9*r,.34*at[-1]))
    return np.exp2(-sum((a-f*k)**2 for a,k in zip(t,v))/(r*r))*fade
   idx=np.s_[z,y,x]
   shade[idx]=np.maximum(shade[idx],calc(d)*weight)
   if dir is not None:
    crest[idx]=np.maximum(crest[idx],calc([a-r*1.25*k for a,k in zip(d,dir)])*weight*1.3)
 metrics=[]
 for i,flags,w,r,points in unpackguide(c):
  if i not in cache:cache[i]=raw(c,i)
  pts=np.array(list(path(c,i,cache[i][-1],points)))
  metrics.append(len(pts))
  if len(pts)<2:continue
  direction=None if 'n' in flags else np.array([1,0,0]) if 'v' not in flags else np.array([0,-1,0])
  stroke(pts,w,r,direction)
  if 'm' in flags:stroke(pts*[1,1,-1],w,r,direction)
 return metrics
def bake(c):
 data=[pixeldata(c,i)for i in range(8)]
 if sum(len(d[0])for d in data)<50:raise ValueError('No hair coverage')
 lo,hi,b,r,nr=grid(c,data)
 g=c//10==8
 deep=blur(b,2)*(.36 if g else .54)
 lip=blur(r,2)*(.42 if g else .68)
 metrics=paint(c,lo,hi,deep,lip)
 vol=np.clip(np.round(np.stack([deep,lip],axis=-1)*255),0,255).astype('u1')
 blob=zlib.compress(vol.tobytes(),6)
 print(c,metrics,len(blob),np.round(np.percentile(deep[nr>0],[50,90,98,100]),3),flush=True)
 if not metrics or min(metrics)<2:raise ValueError('Unresolved control path')
 return struct.pack('<3I',*(lo+(hi<<8)))+blob



def main():
 global captures
 ap=argparse.ArgumentParser(description=__doc__)
 ap.add_argument('buffers',type=Path)
 ap.add_argument('--output',type=Path,help='Write a new archive. Omit to verify in memory.')
 ap.add_argument('styles',nargs='+',type=int)
 args=ap.parse_args()
 captures=args.buffers.resolve(strict=True)
 if args.output and args.output.exists():ap.error('Choose a new file. This tool never replaces the source.')
 if not set(args.styles).issubset(set(styles)-{15,28}):ap.error('Choose a mapped head, excluding 15 and 28.')
 src=archive.read_bytes()
 assert src[:4]==b'HLC1'
 head=bytearray(b'HLC1')
 body=bytearray()
 for index,c in enumerate(styles):
  if c in (15,28):
   head.extend(bytes(20))
   continue
  start,end=struct.unpack_from('<2I',src,4+20*index)
  data=src[12+20*index:24+20*index]+src[start:end]
  if c in args.styles:data=bake(c)
  if len(zlib.decompress(data[12:]))!=N**3*2:raise ValueError(c)
  start=4+20*64+len(body)
  body.extend(data[12:])
  head.extend(struct.pack('<2I',start,start+len(data)-12)+data[:12])
 if args.output:
  with args.output.open('xb')as f:f.write(head+body)
 elif src!=head+body:raise SystemExit('Archive mismatch')
 print('Byte-identical to source' if src==head+body else 'Review updated maps before replacing layers.bin')

if __name__=='__main__':main()
