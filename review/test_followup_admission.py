"""Synthetic acceptance/negative cases for the handoff contract, never actual model runs."""
import copy,hashlib,json,unittest
from followup_admission import admit

def sealed():
    events=[{'type':'thread.started','thread_id':'test-only'},
            {'type':'turn.started'},
            {'type':'item.completed','item':{'type':'agent_message','text':'fixture'}},
            {'type':'turn.completed','usage':{'input_tokens':20,'cached_input_tokens':4,'output_tokens':5}}]
    raw=b'\n'.join(json.dumps(e).encode() for e in events)
    base=dict(schema='aero-external-trial/v1',kind='pilot',build_sha256='a'*64,arm_manifest_sha256='b'*64,task_sha256='c'*64,isolation_receipt_sha256='d'*64,host_event_sha256=hashlib.sha256(raw).hexdigest(),
        model_requested='gpt-6.2-astra',effort_requested='ultra',model_runtime='gpt-6.2-astra',effort_runtime='ultra',assessed_source='host-events',case='DE1',arm='R',thread_id='test-only',thread_not_seen_before=True,
        isolation={k:True for k in ('fresh_thread','no_resume','no_inherited_history','no_cross_arm_mount','oracle_canary_denied','tools_allowed_by_manifest','no_unapproved_network')},monotonic_wall_sec=25,count_in_full_study=False)
    return base,events,raw

class TestAdmission(unittest.TestCase):
    def test_positive_synthetic_pair_never_awarded_success(self):
        y,e,r=sealed();s=admit(y,e,r,trusted_receipt=True)
        self.assertEqual(s['tokens_total'],25);self.assertIsNone(s['success'])
    def test_negative_default(self):
        y,e,r=sealed()
        with self.assertRaisesRegex(ValueError,'trusted external'):admit(y,e,r)
    def test_ambiguous_sources(self):
        y,e,r=sealed()
        for field,v in [('model_runtime',None),('effort_runtime','high'),('monotonic_wall_sec',float('nan')),('count_in_full_study',True),('thread_not_seen_before',False),('host_event_sha256','e'*64),('assessed_source','model says')]:
            with self.subTest(field=field):
                with self.assertRaises(ValueError):admit({**y,field:v},e,r,trusted_receipt=True)
    def test_bad_isolation_cap_or_tool(self):
        y,e,r=sealed()
        for gate in y['isolation']:
            n=copy.deepcopy(y);n['isolation'][gate]=False
            with self.assertRaises(ValueError):admit(n,e,r,trusted_receipt=True)
        with self.assertRaisesRegex(ValueError,'equal enforced'):admit({**y,'kind':'full'},e,r,trusted_receipt=True)
        n=e[:2]+[{'type':'item.completed','item':{'type':'command_execution'}}]+e[2:];nr=b'\n'.join(json.dumps(q).encode()for q in n)
        with self.assertRaisesRegex(ValueError,'unexpected pilot'):admit({**y,'host_event_sha256':hashlib.sha256(nr).hexdigest()},n,nr,trusted_receipt=True)

if __name__=='__main__':unittest.main()
