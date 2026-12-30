"""Writes .nm files (neon models): 'NEO1' + zlib(u32 json length, json, padding, blob)."""
import json, struct, zlib
import numpy as np

SURFACES = ['skin', 'fur', 'eye', 'screen', 'glass', 'glow', 'tower', 'wet', 'wire', 'silk']


def oct16(n):
    """Unit vectors as two signed bytes (octahedral)."""
    n = np.asarray(n, np.float64)
    n = n / np.maximum(np.abs(n).sum(1, keepdims=True), 1e-9)
    xy = n[:, :2].copy()
    low = n[:, 2] < 0
    fold = (1 - np.abs(n[:, [1, 0]])) * np.where(n[:, :2] >= 0, 1, -1)
    xy[low] = fold[low]
    return np.clip(np.round(xy * 127), -127, 127).astype(np.int8)


def unorm16(v, lo, hi):
    return np.clip(np.round((v - lo) / np.maximum(hi - lo, 1e-9) * 65535), 0, 65535).astype(np.uint16)


def u8(v):
    return np.clip(np.round(np.asarray(v) * 255), 0, 255).astype(np.uint8)


class Blob:
    def __init__(self):
        self.parts, self.size = [], 0

    def add(self, data):
        data = data.tobytes() if isinstance(data, np.ndarray) else bytes(data)
        at = self.size
        pad = (-len(data)) % 4
        self.parts.append(data + b'\0' * pad)
        self.size += len(data) + pad
        return at


def order(indices, verts):
    """Vertices in the order in which they are used first: smaller files, faster drawing."""
    seen = np.full(verts, -1, np.int64)
    flat = indices.reshape(-1)
    uniq, first = np.unique(flat, return_index=True)
    old = uniq[np.argsort(first)]
    seen[old] = np.arange(len(old))
    return seen[flat].reshape(indices.shape), old


def write(path, meta, blob):
    head = json.dumps(meta, separators=(',', ':'), ensure_ascii=False).encode()
    head += b' ' * (-(len(head) + 4) % 4)
    raw = struct.pack('<I', len(head)) + head + b''.join(blob.parts)
    data = b'NEO1' + zlib.compress(raw, 9)
    with open(path, 'wb') as f:
        f.write(data)
    return len(raw), len(data)


def dedupe(columns):
    """columns: list of (n, k) arrays per triangle corner. Gives (first corner of every vertex, vertex of every corner)."""
    raw = np.concatenate([np.ascontiguousarray(c).view(np.uint8).reshape(len(c), -1) for c in columns], 1)
    raw = np.ascontiguousarray(raw)
    key = raw.view(np.dtype((np.void, raw.shape[1]))).reshape(-1)
    _, first, inverse = np.unique(key, return_index=True, return_inverse=True)
    return first, inverse.reshape(-1)
