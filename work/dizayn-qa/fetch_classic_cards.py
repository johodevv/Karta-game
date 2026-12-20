import concurrent.futures
import json
from pathlib import Path
import urllib.request

dest=Path('outputs/KartaXona-dizayn/assets/cards')
dest.mkdir(parents=True,exist_ok=True)
headers={'User-Agent':'KartaXona-design-prototype'}
def fetch(url):
    with urllib.request.urlopen(urllib.request.Request(url,headers=headers),timeout=25) as r:
        return r.read()
commit=json.loads(fetch('https://api.github.com/repos/notpeter/Vector-Playing-Cards/commits/master'))['sha']
base=f'https://raw.githubusercontent.com/notpeter/Vector-Playing-Cards/{commit}'
names=[r+s+'.svg' for r in ['6','7','8','9','10','J','Q','K','A'] for s in 'SHDC']
def download(name):
    data=fetch(base+'/cards-svg/'+name)
    assert b'<svg' in data and b'<script' not in data
    (dest/name).write_bytes(data)
    return len(data)
with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
    sizes=list(pool.map(download,names))
(dest/'SOURCE.md').write_text('# Classic playing cards\n\nSource https://github.com/notpeter/Vector-Playing-Cards\n\nCommit '+commit+'\n\nOriginal artwork by Byron Knoll, with contributions recorded in the upstream CONTRIBUTORS.md. Public domain, with WTFPL offered where public domain is not recognized. Source artwork is bundled unchanged as SVG.\n',encoding='utf8')
(dest/'UPSTREAM-README.md').write_bytes(fetch(base+'/README.md'))
(dest/'CONTRIBUTORS.md').write_bytes(fetch(base+'/CONTRIBUTORS.md'))
print(json.dumps({'files':len(names),'bytes':sum(sizes),'commit':commit}))
