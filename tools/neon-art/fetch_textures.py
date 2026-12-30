import json, sys, urllib.request, concurrent.futures as cf, os
UA={'User-Agent':'asset-fetch/1.0'}
def get(url):
    return urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=60).read()
def one(n):
    try:
        f=json.loads(get(f'https://api.polyhaven.com/files/{n}'))
        got=[]
        for key,out in (('Diffuse','diff'),('Rough','rough'),('nor_gl','nor'),('AO','ao'),('Displacement','disp')):
            if key in f and '1k' in f[key] and 'jpg' in f[key]['1k']:
                p=f'{n}-{out}.jpg'
                if not os.path.exists(p):
                    open(p,'wb').write(get(f[key]['1k']['jpg']['url']))
                got.append(out)
        return n,got
    except Exception as e:
        return n,repr(e)
with cf.ThreadPoolExecutor(8) as ex:
    for r in ex.map(one, sys.argv[1:]): print(*r)
