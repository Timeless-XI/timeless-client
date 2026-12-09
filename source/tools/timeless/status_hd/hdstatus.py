import numpy as np, struct, cv2, sys, esrgan
from scipy import ndimage
def load(n):
    b=open(f'/tmp/st/{n}.raw','rb').read(); w,h=struct.unpack('<II',b[:8]); return np.frombuffer(b[8:],np.uint8).reshape(h,w,4).astype(np.float32)/255
P=4
def fill_rgb(rgba):
    a=rgba[...,3]; solid=a>0.02
    if not solid.any(): return rgba[...,:3]
    _,(iy,ix)=ndimage.distance_transform_edt(~solid, return_indices=True)
    return rgba[...,:3][iy,ix]
def hd(sess, rgba):
    p=np.pad(rgba,((P,P),(P,P),(0,0)))
    rgb=fill_rgb(p)
    # straight colour where alpha partial
    a=p[...,3]
    up=esrgan.run(sess, rgb)
    ua=esrgan.run(sess, np.repeat(a[...,None],3,2)).mean(-1)
    up=up[4*P:-4*P,4*P:-4*P]; ua=ua[4*P:-4*P,4*P:-4*P]
    return np.dstack([up, np.clip(ua,0,1)])
if __name__=='__main__':
    from PIL import Image
    ids=[int(x) for x in sys.argv[1].split(',')]
    sessions=[esrgan.session('/tmp/sr/anime6b.pth'), esrgan.session('/tmp/sr/x4plus.pth')]
    S=128; rows=3
    c=Image.new('RGBA',(len(ids)*(S+10)+10, rows*(S+10)+10),(14,18,28,255))
    for k,i in enumerate(ids):
        src=load(i)
        c.alpha_composite(Image.fromarray((src*255).astype(np.uint8)).resize((S,S),Image.BICUBIC),(10+k*(S+10),10))
        for r,s in enumerate(sessions):
            o=hd(s,src)
            c.alpha_composite(Image.fromarray((o*255).astype(np.uint8)),(10+k*(S+10),10+(r+1)*(S+10)))
    c.save(sys.argv[2])

def area_down(img, f=4):
    h,w=img.shape[:2]; return img.reshape(h//f,f,w//f,f,-1).mean((1,3))
def bicubic_up(img, f=4):
    import cv2
    return cv2.resize(img.astype(np.float32),(img.shape[1]*f,img.shape[0]*f),interpolation=cv2.INTER_CUBIC)
def faithful(src, hdimg, iters=3, sigma=1.0):
    """Back-projection: the HD icon corrected until, averaged back down to the source's size, it gives the source's
    own pixels: no colour or shape the original does not have."""
    pre_s=np.dstack([src[...,:3]*src[...,3:4], src[...,3:4]])
    pre=np.dstack([hdimg[...,:3]*hdimg[...,3:4], hdimg[...,3:4]])
    for _ in range(iters):
        r=pre_s-area_down(pre)
        # Only the residual's broad part: the colours and tones put back where they drifted, never the source's
        # pixel steps and dither.
        r=np.stack([ndimage.gaussian_filter(r[...,c],sigma) for c in range(4)],-1)
        pre=pre+bicubic_up(r)
        pre[...,3]=np.clip(pre[...,3],0,1)
        pre[...,:3]=np.clip(pre[...,:3],0,pre[...,3:4])
    a=pre[...,3:4]
    rgb=np.where(a>1e-4, pre[...,:3]/np.maximum(a,1e-4), 0)
    return np.dstack([np.clip(rgb,0,1),a])
