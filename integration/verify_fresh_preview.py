"""Exercise actual author process, genuine preview images, exact tag caching and invalid revisions."""
import argparse
import base64
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
from PIL import Image

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('binary',type=Path)
p.add_argument('out',type=Path)
a=p.parse_args()
exe=a.binary.resolve();out=a.out.resolve();out.mkdir(parents=True,exist_ok=False)
req=0; log=[]
with (out/'phase.ndjson').open('w') as metrics, subprocess.Popen(
        [exe,'author','cli'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,
        stderr=metrics,env={**os.environ,'AERO_EDIT_PHASES':'1'},
) as child:
    def ask(verb, good=True, **values):
        global req
        req += 1
        request={'v':1,'id':req,'op':{'verb':verb,**values}}
        child.stdin.write((json.dumps(request)+'\n').encode())
        child.stdin.flush()
        raw=child.stdout.readline(500000)
        assert raw, ('missing reply', request)
        r=json.loads(raw)
        assert r['id']==req and (r['status']=='ok')==good, (request,r)
        record=r['result'] if good else {k:v for k,v in r.items() if k!='id'}
        log.append([verb, {k:v for k,v in record.items() if k != 'data'}])
        return record
    def edit(change,good=True,**values):
        return ask('edit',good,change={'verb':change,**values})
    def photo(generation,tick):
        r=ask('observe')
        assert r['camera']=='player' and r['proof']=='completed-frame' and not r['truncated']
        assert int(r['generation'])==generation and int(r['tick'])==tick
        i=Image.open(io.BytesIO(base64.b64decode(r['data'],validate=True)))
        assert i.format=='PNG' and i.size==(240,136)
        i.load()
        return i.tobytes(),r['context']
    try:
        # First commit starts cold, without any observed parent capture.
        x=edit('stage',base=1,fog_milli=70)
        assert edit('apply',base=1,transaction=x['transaction'])['pixel_effect']
        warm,_=photo(2,0)
        edit('revert',base=2,transaction=x['transaction'])
        baseline,b=photo(3,0)
        assert baseline!=warm
        for n,den in enumerate((90,70,90,70)):
            g=3+2*n
            x=edit('stage',base=g,fog_milli=den)
            bad=edit('stage',False,base=g,fog_milli=1001)
            assert int(bad['retained_generation'])==g
            same,b2=photo(g,0)
            assert same==baseline and b2==b
            edit('apply',base=g,transaction=x['transaction'])
            new,b3=photo(g+1,0)
            assert new!=baseline and b3['content']!=b2['content']
            assert b3['session']==b2['session'] and b3['build']==b2['build'] and b3['shader']==b2['shader']
            r=edit('apply',False,base=g,transaction=x['transaction'])
            assert int(r['retained_generation'])==g+1
            edit('revert',base=g+1,transaction=x['transaction'])
            b0,b=photo(g+2,0)
            assert b0==baseline
        # Rule-only publication changes identity, not the picture.
        x=edit('stage',base=11,sword_start=6)
        r=edit('apply',base=11,transaction=x['transaction'])
        assert not r['pixel_effect'] and not r['new_hit']
        rule,b2=photo(12,0)
        assert rule==baseline and b2['rule']!=b['rule']
        ask('hold',key='right',down=True)
        ask('step',ticks=10,pulse=None)
        ask('release')
        moved,b3=photo(12,10)
        assert moved!=rule and b3==b2
        edit('revert',base=12,transaction=x['transaction'])
        latest,b4=photo(13,10)
        assert latest==moved and b4['content']!=b3['content']
    finally:
        child.stdin.close()
        assert child.wait(timeout=10)==0
ls=[json.loads(x) for x in (out/'phase.ndjson').read_text().splitlines() if x.startswith('{')]
ob=[x for x in ls if x.get('operation')=='observe']
assert ob[-2]['tick']==10 and ob[-2]['timings_us']['same_immutable_frame'] is False
assert ob[-1]['timings_us']['same_immutable_frame'] is True
result={'binary':hashlib.sha256(exe.read_bytes()).hexdigest(),'real_png_capture_count':len(ob),
        'render_evidence':'cold apply; rejected incomplete edit; correct generation and restore 4x; rule-only retags same pixels; tick advance forces real capture; active commit result reused only on its exact tag',
        'operations':len(log)}
(out/'result.json').write_text(json.dumps(result,indent=2)+'\n');(out/'requests-sanitized.json').write_text(json.dumps(log,indent=2)+'\n')
print(result)
