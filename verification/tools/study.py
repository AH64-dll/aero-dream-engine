#!/usr/bin/env python3
"""Frozen task-weighted scorecard: never extrapolate missing, incomparable or unverified arms."""
import argparse, csv, json, math, pathlib, random, statistics
from collections import Counter
TROOT=pathlib.Path(__file__).resolve().parents[2]
CASES=[r['id'] for r in csv.DictReader((TROOT/'scenarios/frozen-edits.tsv').open(),delimiter='\t')]
ARMS=('G','G+','R')
SEED=20261218;CAP=900
FIELDS='case arm repeat order result seconds tokens_total cached_input uncached_input output_tokens calls images image_bytes interventions evidence build world oracle model machine quality'.split()
BAD={'fail','timeout','invalid-setup','unassessed'}
def schedule():
    ordered=list(CASES);random.Random(SEED).shuffle(ordered)
    for i,case in enumerate(ordered):
        for rep in range(3):
            for slot in range(3):
                yield {'case':case,'arm':ARMS[(i+rep+slot)%3],'repeat':str(rep+1),'order':str(slot+1),'result':'not-run'}
def positive(s):return bool(s and s.strip())
def finite(s):
    v=float(s)
    if not math.isfinite(v) or v<0:raise ValueError('invalid duration')
    return v
def counts(r,fields):
    v={}
    for k in fields:
        if not positive(r.get(k)):continue
        n=int(r[k])
        if n<0:raise ValueError('negative '+k)
        v[k]=n
    return v
def quant(xs,q):
    x=sorted(xs); idx=(len(x)-1)*q;lo=int(idx); return x[lo]+(x[min(lo+1,len(x)-1)]-x[lo])*(idx-lo)
def report(rows):
    canonical={(r['case'],r['arm'],r['repeat']):r for r in schedule()}
    seen={}; byarm={a:{'completed':0,'succeeded':0,'failed':0,'unmeasured':0,'raw_tokens':0,'all_tokens_known':True,'success_times':[],'attempt_times':[]} for a in ARMS};table={}
    for r in rows:
        key=(r['case'],r['arm'],r['repeat'])
        if key not in canonical or key in seen or r['order']!=canonical[key]['order']: raise ValueError(f'duplicate/invalid slot {key}')
        seen[key]=r; a=byarm[r['arm']]; status=r['result']
        if status not in BAD|{'pass','not-run'}:raise ValueError('invalid outcome')
        if status=='not-run':continue
        if status in ('invalid-setup','unassessed'): a['unmeasured']+=1;continue
        if not all(positive(r.get(k)) for k in ('evidence','build','world','oracle','model','machine','quality')):raise ValueError(f'missing experiment provenance: {key}')
        a['completed']+=1
        if status=='pass':
            duration=finite(r['seconds'])
            if duration>CAP:raise ValueError(f'pass after cap {key}')
            a['succeeded']+=1;a['success_times'].append(duration)
        else:duration=CAP;a['failed']+=1
        a['attempt_times'].append(duration);table[key]=duration
        obs=counts(r,['tokens_total','cached_input','uncached_input','output_tokens','calls','images','image_bytes','interventions'])
        if 'tokens_total' not in obs:a['all_tokens_known']=False
        else:
            t=obs['tokens_total'];fields=('cached_input','uncached_input','output_tokens')
            subtotal=sum(obs.get(k,0) for k in fields)
            if subtotal>t or (all(k in obs for k in fields) and subtotal!=t):raise ValueError('totals double-count or omit tokens: '+str(key))
            a['raw_tokens']+=t
    pairs={a:[] for a in ('G','G+')}; incomplete=[];incomparable=[]
    for c in CASES:
        for base in pairs:
            need=[(c,a,str(r)) for a in (base,'R') for r in (1,2,3)]
            if not all(k in table for k in need):incomplete.append(c+':'+base);continue
            if any(len({seen[k][field] for k in need})!=1 for field in ('oracle','world','model','machine','quality')):incomparable.append(c+':'+base);continue
            ta=statistics.median(table[k] for k in need[:3]);tb=statistics.median(table[k] for k in need[3:]);pairs[base].append((c,ta/tb)) if tb>0 else incomparable.append(c+':'+base)
    for a in byarm.values():
        a['slots_without_measurable_attempt']=60-a['completed']
        den=a['succeeded'];a['tokens_per_verified_success']=a['raw_tokens']/den if den and a['all_tokens_known'] else None
        a['strict_tokens_per_verified_success']=a['tokens_per_verified_success'] if a['completed']==60 else None
        a['known_token_subtotal_observed']=a['raw_tokens'] if a['completed'] else None
        if not a['completed'] or not a['all_tokens_known']:a['raw_tokens']=None
        if not a['completed']:a['all_tokens_known']=False
        for key in ['success_times','attempt_times']:
            t=a.pop(key);a[key]={q:quant(t,n) for q,n in [('p50',.5),('p95',.95)]} if t else None
    ratios={};rng=random.Random(SEED)
    for b,entries in pairs.items():
        if len(entries)<20:ratios[b]=None;continue
        raw=[t for _,t in entries]; boot=sorted(statistics.median(rng.choices(raw,k=len(raw))) for _ in range(10000))
        ratios[b]={'median':statistics.median(raw),'task_bootstrap95':[quant(boot,.025),quant(boot,.975)],'five_worst':sorted(entries,key=lambda e:e[1])[:5],'per_task':dict(entries)}
    # This script is not an automated GO switch: unmeasured Victus, human, cost, and trust prevent endorsement.
    return {'schema':1,'study':'fresh game only','slots_planned':180,'slots_recorded':len(seen),'counts':dict(Counter(r['result'] for r in seen.values())),'missing_slots':180-len(seen),'arms':byarm,'paired_time_ratios':ratios,'missing_pairs':incomplete,'unmatched_conditions':incomparable,'decision':'not-issued; independent quality, trust, platform and cost evidence required'}
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('op',choices=['plan','report']);p.add_argument('path',type=pathlib.Path);args=p.parse_args()
    if args.op=='plan':
        with args.path.open('x') as f:w=csv.DictWriter(f,FIELDS);w.writeheader();w.writerows(schedule())
    else:
        with args.path.open() as f:print(json.dumps(report(list(csv.DictReader(f))),indent=2))
