"""signs.json (drawings of bent glass) -> signs.nm for the app."""
import json, sys, struct
import numpy as np
import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nm
src, out = sys.argv[1:3]
S = json.load(open(src)); info, data = [], []
for name, s in S.items():
    w, h = s['size']; one = s['poses'][0]['tubes']
    info.append({'name': name, 'size': [w, h], 'poses': len(s['poses']), 'tubes': [{'color': [round(int(t['color'][i:i + 2], 16) / 255, 3) for i in (1, 3, 5)], 'width': t['width'], 'len': len(t['points'])} for t in one]})
    for p in s['poses']:
        assert [len(t['points']) for t in p['tubes']] == [len(t['points']) for t in one], name
        for t in p['tubes']: data.append(np.clip(np.round((np.array(t['points']) / max(w, h) + .25) / 1.5 * 65535), 0, 65535).astype('<u2'))
b = nm.Blob(); b.add(np.concatenate(data)); print(len(info), 'signs', nm.write(out, {'signs': info}, b))
