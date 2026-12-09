"""Real-ESRGAN (RRDBNet) without torch: weights read from the .pth zip, the net built as ONNX, run by onnxruntime."""
import zipfile, pickle, numpy as np, onnx, onnxruntime as ort, re, sys
from onnx import helper, TensorProto, numpy_helper

DT = {'FloatStorage': np.float32, 'HalfStorage': np.float16}
def load_pth(path):
    z = zipfile.ZipFile(path)
    root = [n for n in z.namelist() if n.endswith('data.pkl')][0][:-len('data.pkl')]
    class U(pickle.Unpickler):
        def find_class(self, mod, name):
            if name == '_rebuild_tensor_v2':
                def rb(storage, off, size, stride, *a):
                    arr = storage
                    if len(size) == 0: return arr[off]
                    return np.lib.stride_tricks.as_strided(arr[off:], shape=size, strides=[s * arr.itemsize for s in stride]).copy()
                return rb
            if name in DT: return name
            if mod == 'collections' and name == 'OrderedDict':
                import collections; return collections.OrderedDict
            if mod.startswith('torch'):
                return lambda *a, **k: None
            return super().find_class(mod, name)
        def persistent_load(self, pid):
            _, typ, key, loc, n = pid
            return np.frombuffer(z.read(f'{root}data/{key}'), dtype=DT[typ if isinstance(typ, str) else 'FloatStorage'])
    sd = U(z.open(root + 'data.pkl')).load()
    for k in ('params_ema', 'params'):
        if k in sd: sd = sd[k]; break
    return sd

def build(sd):
    nodes, inits = [], []
    cnt = [0]
    def nm(p): cnt[0] += 1; return f'{p}_{cnt[0]}'
    def conv(x, key, lrelu=False):
        w, b = sd[key + '.weight'].astype(np.float32), sd[key + '.bias'].astype(np.float32)
        wn, bn = key + '.w', key + '.b'
        inits.append(numpy_helper.from_array(w, wn)); inits.append(numpy_helper.from_array(b, bn))
        o = nm('c'); nodes.append(helper.make_node('Conv', [x, wn, bn], [o], pads=[1, 1, 1, 1]))
        if lrelu:
            o2 = nm('l'); nodes.append(helper.make_node('LeakyRelu', [o], [o2], alpha=0.2)); o = o2
        return o
    def cat(xs): o = nm('cat'); nodes.append(helper.make_node('Concat', xs, [o], axis=1)); return o
    def scale(x, s):
        k = nm('k'); inits.append(numpy_helper.from_array(np.array(s, np.float32), k))
        o = nm('m'); nodes.append(helper.make_node('Mul', [x, k], [o])); return o
    def add(a, b): o = nm('a'); nodes.append(helper.make_node('Add', [a, b], [o])); return o
    def up(x):
        sc = nm('s'); inits.append(numpy_helper.from_array(np.array([1, 1, 2, 2], np.float32), sc))
        o = nm('u'); nodes.append(helper.make_node('Resize', [x, '', sc], [o], mode='nearest')); return o
    nb = max(int(m.group(1)) for k in sd for m in [re.match(r'body\.(\d+)\.', k)] if m) + 1
    feat = conv('x', 'conv_first')
    h = feat
    for i in range(nb):
        r = h
        for j in (1, 2, 3):
            p = f'body.{i}.rdb{j}'
            x1 = conv(r, p + '.conv1', True)
            x2 = conv(cat([r, x1]), p + '.conv2', True)
            x3 = conv(cat([r, x1, x2]), p + '.conv3', True)
            x4 = conv(cat([r, x1, x2, x3]), p + '.conv4', True)
            x5 = conv(cat([r, x1, x2, x3, x4]), p + '.conv5')
            r = add(scale(x5, 0.2), r)
        h = add(scale(r, 0.2), h)
    h = add(feat, conv(h, 'conv_body'))
    h = conv(up(h), 'conv_up1', True)
    h = conv(up(h), 'conv_up2', True)
    h = conv(h, 'conv_hr', True)
    out = conv(h, 'conv_last')
    nodes.append(helper.make_node('Identity', [out], ['y']))
    g = helper.make_graph(nodes, 'rrdb', [helper.make_tensor_value_info('x', TensorProto.FLOAT, [1, 3, None, None])],
                          [helper.make_tensor_value_info('y', TensorProto.FLOAT, [1, 3, None, None])], inits)
    m = helper.make_model(g, opset_imports=[helper.make_opsetid('', 17)]); m.ir_version = 8
    return m

def session(pth):
    m = build(load_pth(pth))
    so = ort.SessionOptions(); so.intra_op_num_threads = 2
    return ort.InferenceSession(m.SerializeToString(), so)

def run(sess, rgb):  # rgb float HxWx3 0..1 -> 4H x 4W x 3
    x = rgb.transpose(2, 0, 1)[None].astype(np.float32)
    y = sess.run(None, {'x': x})[0][0]
    return np.clip(y.transpose(1, 2, 0), 0, 1)
