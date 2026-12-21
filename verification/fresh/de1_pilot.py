#!/usr/bin/env python3
"""Private ordinary-control adjudicator for the narrow DE1 launch pilot."""
import argparse, csv, hashlib, json, os, shutil, subprocess, sys, time
from pathlib import Path

ARMS = ('G', 'G+', 'R')
KEY = 'use_radius_mm'
PIN = '20292a96711f312773356d724b56fa08774083e5'
CONTROLS = ((600, True), (900, True), (1400, True), (900, False))
CHECKED = ('fixtures/gameplay/adventure/rooms.csv', 'rules/adventure.v1.json',
           'baselines/godot-adventure/world.gd', 'baselines/godot-adventure/world.tscn',
           'baselines/godot-adventure/project.godot', 'baselines/tooling/godot_adventure.py',
           'baselines/tooling/campaign_plus.gd')


def ensure(ok, reason):
    if not ok: raise ValueError(reason)


def sha(path):
    with path.open('rb') as fh: return hashlib.file_digest(fh, 'sha256').hexdigest()


def read_candidate(raw, base):
    def flat_pairs(pairs):
        out = {}
        for k, v in pairs:
            ensure(k not in out, 'duplicate edit key')
            out[k] = v
        return out
    c = json.loads(raw, object_pairs_hook=flat_pairs)
    ensure(type(c) is dict and set(c) == {KEY}, 'wrong or extra rule keys')
    value = c[KEY]
    ensure(type(value) is int and 100 <= value <= 1400, 'invalid radius integer')
    ensure(value == base + 500, 'required edit was not carried out')
    return value


def tape(path, distance, interact):
    # Hidden ordinary movement; not the route in the authored public dry-run.
    steps = [(1,0,0,'-')]*20 + [(0,1,0,'-')]*((2000-distance)//100)
    steps += [(0,0,0,'interact' if interact else '-')]
    with path.open('x') as f:
        w=csv.writer(f,lineterminator='\n'); w.writerow(('tick','side','forward','turn','action'))
        w.writerows((i,*line) for i,line in enumerate(steps,1))
    return len(steps)


def playback(source,binary,out,arm,distance,interact,radius,base):
    out.mkdir(); trace=out/'control.csv'; ticks=tape(trace,distance,interact)
    edit={} if radius==base else {KEY:radius}; path=out/'rules-edit.json'; dest=out/'game-run'
    if arm=='R':
        args=[binary,'adventure-demo','--input',trace,'--out',dest]
        if edit:
            rules=json.loads((source/'rules/adventure.v1.json').read_text()); rules.update(edit)
            path.write_text(json.dumps([dict(before_tick=1,expected_revision=1,rules=rules)])); args+=['--edits',path]
        eventfile=dest/'events.json'
    else:
        args=[sys.executable,source/'baselines/tooling/godot_adventure.py','--input',trace,'--out',dest]
        if arm=='G+':
            path.write_text(json.dumps([dict(before_tick=1,expected_revision=1,edit=edit)] if edit else [])); args+=['--author-edits',path]
        else:
            path.write_text(json.dumps(edit)); args+=['--authored-rules',path]
        eventfile=dest/'events.ndjson'
    start=time.monotonic()
    with (out/'execution.log').open('x') as log:
        p=subprocess.run(args,cwd=source,env=dict(os.environ,SDL_AUDIODRIVER='dummy'),stdout=log,stderr=subprocess.STDOUT,timeout=12)
    ensure(p.returncode==0,f'actual game refused with {p.returncode}: {out}')
    ev=json.loads(eventfile.read_text()) if arm=='R' else [json.loads(v) for v in eventfile.read_text().splitlines()]
    values=lambda k:[(e['tick'],e['value']) for e in ev if e['kind']==k]
    inside=distance<=radius
    want_valve,want_refuse=([(ticks,1)] if interact and inside else []),([(ticks,0)] if interact and not inside else [])
    ensure(values('valve')==want_valve and values('out-of-range')==want_refuse and not values('unlock'),f'ordinary control score mismatch: {out}, {ev}')
    return dict(arm=arm,radius=radius,distance=distance,interact=interact,valve=want_valve,refused=want_refuse,ticks=ticks,
                route_sha256=sha(trace),events_sha256=sha(eventfile),elapsed_seconds=time.monotonic()-start),ev


def verify(source,binary,out,candidates,dry):
    pin=subprocess.check_output(['git','-C',source,'rev-parse','HEAD'],text=True).strip()
    ensure(pin==PIN,f'wrong sealed source pin: {pin}')
    for name in CHECKED:
        want=subprocess.check_output(['git','-C',source,'show',f'{PIN}:{name}'])
        ensure((source/name).read_bytes()==want,f'changed sealed arm source: {name}')
    ensure(shutil.which('godot') and binary.is_file(),'actual Godot and Rust developer build are required')
    base=json.loads((source/'rules/adventure.v1.json').read_text())[KEY]; ensure(base==700,'wrong starting radius')
    out.mkdir(parents=True,exist_ok=False); rows,streams=[],{}
    for arm,candidate in candidates.items():
        for version,radius in [('before',base),('after',read_candidate(candidate,base))]:
            for d,pressed in CONTROLS:
                row,ev=playback(source,binary,out/f'{arm}-{version}-{d}-{int(pressed)}',arm,d,pressed,radius,base)
                rows.append(dict(version=version,**row)); k=(version,d,pressed)
                if k in streams: ensure(ev==streams[k],f'non-equivalent ordinary events: {k}')
                streams[k]=ev
    record=dict(scope='scripted evaluator qualification; no provider trial' if dry else 'exploratory DE1: ordinary gameplay, not main study',
                candidate_pin=pin, exact_inputs={n:sha(source/n) for n in CHECKED}, binary_sha256=sha(binary),
                godot=subprocess.check_output(['godot','--version'],text=True).strip(), rows=rows, observed_ordinary_success=True,
                prompt_pixels=None, production_migration=None, counts_towards_180=False)
    (out/'summary.json').write_text(json.dumps(record,indent=2)+'\n')
    print(f'{len(rows)} actual game playbacks; ordinary controls and matched available events passed. {out}')


if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('source',type=Path);p.add_argument('binary',type=Path);p.add_argument('out',type=Path)
    g=p.add_mutually_exclusive_group(required=True);g.add_argument('--dry-run',action='store_true');g.add_argument('--candidate',type=Path)
    p.add_argument('--arm',choices=ARMS); a=p.parse_args()
    if a.candidate and not a.arm: p.error('--candidate requires --arm')
    if a.dry_run and a.arm: p.error('--dry-run covers all three arms')
    verify(a.source.resolve(),a.binary.resolve(),a.out.resolve(),{i:json.dumps({KEY:1200}) for i in ARMS} if a.dry_run else {a.arm:a.candidate.read_text()},a.dry_run)
