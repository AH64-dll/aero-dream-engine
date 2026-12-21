"""Fail-closed control-room checks for a future blind measurement; never launches agents.

Only a trusted evaluator may supply envelopes and raw host events. A caller
cannot establish runtime freshness, the evaluator's identity, or a real mount
boundary merely by constructing a JSON file. This checks a trusted handoff,
not cryptographic attestation and not an isolation provider.
"""
import argparse,hashlib,importlib.util,json,math,pathlib,re

SPEC=importlib.util.spec_from_file_location('telemetry',pathlib.Path(__file__).resolve().parents[1]/'verification/fresh/telemetry.py')
TEL=importlib.util.module_from_spec(SPEC);SPEC.loader.exec_module(TEL)
TASKS={'DE1','DE2','DE3','DE4','DL1','DL2','DL3','DL4','NB1','NB2','NB3','NB4','LU1','LU2','LU3','LU4','BS1','BS2','BS3','BS4'}

def req(x,msg):
    if not x:raise ValueError(msg)

def digest(d):
    return isinstance(d,str) and re.fullmatch(r'[a-f0-9]{64}',d) is not None

def admit(envelope,entries,raw,trusted_receipt=False):
    req(trusted_receipt,'trusted external evaluator confirmation required')
    req(envelope.get('schema')=='aero-external-trial/v1','receipt schema')
    req(envelope.get('kind') in {'pilot','full'},'invalid trial kind')
    for key in ('build_sha256','arm_manifest_sha256','task_sha256','host_event_sha256','isolation_receipt_sha256'):
        req(digest(envelope.get(key)),'missing or malformed '+key)
    req(len(raw)<=16*1024**2 and hashlib.sha256(raw).hexdigest()==envelope['host_event_sha256'],'actual provider-event bytes changed')
    req([json.loads(line)for line in raw.splitlines()if line.strip()]==entries,'parsed events do not match host bytes')
    req(envelope.get('model_requested')==TEL.MODEL and envelope.get('effort_requested')==TEL.EFFORT,'unapproved model or effort')
    req(envelope.get('model_runtime')==TEL.MODEL and envelope.get('effort_runtime')==TEL.EFFORT,'runtime model and effort unverified')
    req(envelope.get('assessed_source')=='host-events','worker output is not provenance')
    req(set(envelope.get('isolation',{}))=={'fresh_thread','no_resume','no_inherited_history','no_cross_arm_mount','oracle_canary_denied','tools_allowed_by_manifest','no_unapproved_network'},'missing independent boundary check')
    req(all(i is True for i in envelope['isolation'].values()),'isolation control failed')
    req(envelope.get('case') in TASKS and envelope.get('arm') in {'G','G+','R'},'invalid assigned slot')
    cap=120 if envelope['kind']=='pilot' else 900
    duration=envelope.get('monotonic_wall_sec');req(type(duration) in (int,float) and math.isfinite(duration) and 0<=duration<=cap,'invalid wall limit')
    measured=TEL.single_turn(entries)
    req(measured['new_thread_id']==envelope.get('thread_id') and envelope.get('thread_not_seen_before') is True,'missing or duplicate thread receipt')
    if envelope['kind']=='pilot':
        # No secondary shell or tool events on a one-turn finite edit, even if
        # an incorrectly configured adapter ran one before the final reply.
        req(all(isinstance(e.get('item'),dict) and e['item'].get('type') in {'agent_message','reasoning'} for e in entries if e['type'].startswith('item.')),'unexpected pilot tool activity')
        req(envelope.get('case')=='DE1' and envelope.get('count_in_full_study') is False,'pilot must not enter 180 rows')
    else:
        tok=envelope.get('equal_provider_cap')
        req(type(tok) is int and tok>0 and envelope.get('cap_runtime_enforced') is True,'full study requires an equal enforced provider ceiling')
        req(measured['tokens_total']<=tok,'publisher cap overshoot')
    return {'mode':envelope['kind'],'case':envelope['case'],'arm':envelope['arm'],'tokens_total':measured['tokens_total'],'token_breakdown':{k:measured[k] for k in ('cached_input','uncached_input','output_tokens')},'admitted_for_external_scoring':True,'success':None,'provider_identity':'caller verified host, not model self-report'}

def observed(root):
    # Do not ship worker outputs or OS paths from raw events/stderr.
    p=root/'reports/followup/F/native-neutral'
    files=[('native-neutral','raw.events.ndjson','exit-status.txt','driver.stderr'),
           ('reviewed-retry','access-retry.events.ndjson','access-retry.status','access-retry.stderr'),
           ('disjoint-scratch','disjoint-state.events.ndjson','disjoint-state.status','disjoint-state.stderr')]
    receipts=[]
    for name,events,state,err in files:
        data=(p/events).read_bytes();text=(p/err).read_text().lower();code=int((p/state).read_text())
        rejected=(not data and code!=0 and ('read-only file system' in text or 'os error 30' in text))
        receipts.append({'probe':name,'raw_event_bytes':len(data),'exit':code,'pre_inference_filesystem_refusal_observed':rejected})
    plan=__import__('csv').DictReader((root/'reports/followup/F/frozen-180.csv').open())
    rows=list(plan);req(len(rows)==180 and len({(r['case'],r['arm'],r['repeat'])for r in rows})==180,'incorrect study slots')
    req(all(r['result']=='not-run' for r in rows),'do not classify live rows from setup probes')
    req(all(x['pre_inference_filesystem_refusal_observed']for x in receipts),'unexpected neutral telemetry: manual adjudication required')
    return {'observations':receipts,'planned_slots':180,'fresh_game_runs_admitted':0,'usage':None,'model_launch_verified':False,'decision':'paused; native probe failed before emitting an event; no provider fallback or spend'}

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('repo',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args()
    result=observed(a.repo.resolve());a.out.write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
