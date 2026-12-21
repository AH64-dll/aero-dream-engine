"""E independent synthetic study-calculator checks. Never counts as a real model task."""
import copy,importlib.util,json,pathlib,sys
p=pathlib.Path(__file__).resolve().parents[1]/'verification/tools/study.py';s=importlib.util.spec_from_file_location('st',p);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def main():
 rows=list(m.schedule());assert len(rows)==180 and len({(r['case'],r['arm'],r['repeat'])for r in rows})==180
 out={}
 for r in rows:r.update(result='pass',seconds='10'if r['arm']=='R'else'20',tokens_total='10',cached_input='2',uncached_input='5',output_tokens='3',model='test-model',machine='test-machine',quality='test-quality',evidence='synthetic-only',build='mock-build-'+r['arm'],world='sim',oracle='mock')
 z=m.report(rows);assert all(t['median']==2 and t['task_bootstrap95']==[2,2]for t in z['paired_time_ratios'].values());out['synthetic_expected_time_ratio']=2
 x=copy.deepcopy(rows)
 for r in x:
  if r['arm']=='R' and r['repeat']=='1':r['result']='fail'
 q=m.report(x);assert q['arms']['R']['succeeded']==40 and q['arms']['R']['failed']==20 and q['arms']['R']['attempt_times']['p95']==900 and q['arms']['R']['tokens_per_verified_success']==15;out['synthetic_failure_penalty_and_tokens']=True
 x=copy.deepcopy(rows);x[0]['tokens_total']=''
 q=m.report(x);assert q['arms'][x[0]['arm']]['strict_tokens_per_verified_success'] is None;out['unknown_total_no_strict_token_claim']=True
 for label,edit in [('missing-model',{'model':''}),('token-sum',{'cached_input':'100'}),('pass-after-cap',{'seconds':'901'}),('negative-token-component',{'cached_input':'-1','uncached_input':'8','output_tokens':'3'}),('nonfinite',{'seconds':'NaN'})]:
  x=copy.deepcopy(rows);x[0].update(edit)
  try:m.report(x)
  except (AssertionError,ValueError):out[label]='rejected'
  else:out[label]='incorrectly accepted'
 x=copy.deepcopy(rows);x[0]['world']='different';y=m.report(x);assert y['unmatched_conditions'] and None in y['paired_time_ratios'].values();out['incomparable_not_combined']=True
 q=m.report(rows[:-1]);assert q['missing_slots']==1 and q['missing_pairs'];out['truncated_no_full_claim']=True
 print(json.dumps(out,indent=2))
 if 'incorrectly accepted' in out.values():sys.exit(1)
if __name__=='__main__':main()
