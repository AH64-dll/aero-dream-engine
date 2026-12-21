import importlib.util
import json
import pathlib
import unittest
import subprocess
import sys
p=pathlib.Path(__file__).resolve().parents[1]/"fixtures"/"protocol_v1.py"
spec=importlib.util.spec_from_file_location("protocol",p)
k=importlib.util.module_from_spec(spec);spec.loader.exec_module(k)
class Contract(unittest.TestCase):
    def setUp(self):self.w=k.World(); self.a=k.Session("author","alice",self.w);self.b=k.Session("author","bob",self.w); self.p=k.Session(world=self.w);self.i=0
    def ask(self,s,op,**kw):
        self.i+=1
        msg={"protocol":1,"session":s.name,"request":"r"+str(self.i),"op":op,**kw}
        return s.handle(k.dumps(msg))
    def stage(self,s):return self.ask(s,"stage",base=self.w.revision,edits=[{"key":"lobby.fog/density","value":40}])["tx"]
    def test_roles(self):
        for op in ("stage","inspect","audit","promote","test","poi","capture"):
            self.assertEqual(self.ask(self.p,op)["code"],"forbidden")
        self.assertEqual(self.ask(self.p,"discover",mode="author")["code"],"forbidden")
        text=k.dumps(self.ask(self.p,"discover",topic="fog"))
        for secret in ("lobby","sword","hidden","source:","retained_revision"):self.assertNotIn(secret,text)
        self.assertEqual(self.ask(self.p,"observe")["outcome"],"unassessed")
    def test_discover(self):
        self.assertEqual(self.ask(self.a,"discover",topic="fog")["entries"],["lobby.fog/density"])
        self.assertEqual(self.ask(self.a,"discover",topic="sword")["entries"],["ren.combo.a/start"])
        x=self.ask(self.a,"discover",limit=1);self.assertTrue(x["truncated"])
        self.assertNotEqual(x["entries"],self.ask(self.a,"discover",limit=1,cursor=x['next_cursor'])["entries"])
        self.assertEqual(self.ask(self.a,"discover",limit=0)["code"],"bad-page")
    def test_group_invalid(self):
        before=dict(self.w.overlay)
        v=self.ask(self.a,"stage",edits=[{"key":"lobby.fog/density","value":45},{"key":"ren.combo.a/start","value":False}],base=1)
        self.assertEqual(v["code"],"out-of-range");self.assertEqual(v["field"],"ren.combo.a/start")
        self.assertEqual(self.w.overlay,before);self.assertEqual(self.w.revision,1);self.assertFalse(self.a.txs)
    def test_cas_and_owner(self):
        a=self.stage(self.a);b=self.stage(self.b);self.assertEqual(self.ask(self.a,"apply",tx=a,base=1)["active_revision"],2)
        self.assertEqual(self.ask(self.b,"apply",tx=b,base=1)["code"],"stale-base")
        self.assertEqual(self.ask(self.b,"rollback",tx=b,base=2)["code"],"not-active")
    def test_idempotency(self):
        tx=self.stage(self.a)
        a=self.ask(self.a,"apply",tx=tx,base=1,request="retry-1");b=self.ask(self.a,"apply",tx=tx,base=1,request="retry-1")
        self.assertEqual(a,b);self.assertEqual(self.w.revision,2)
        self.assertEqual(self.ask(self.a,"apply",tx=tx,base=2,request="retry-1")["code"],"idempotency-conflict")
    def test_evidence(self):
        before=dict(self.w.source);tx=self.stage(self.a);self.ask(self.a,"apply",tx=tx,base=1)
        self.assertEqual(self.ask(self.a,"capture",tx=tx,revision=1)["code"],"stale-capture")
        self.assertEqual(self.ask(self.a,"capture",tx=tx,revision=2)["outcome"],"unassessed")
        self.assertEqual(self.ask(self.a,"test",tx=tx)["outcome"],"unassessed")
        self.assertEqual(self.ask(self.a,"promote",tx=tx,base=2)["code"],"proof-required")
        self.assertEqual(self.w.source,before)
        self.w.source_gen+=1
        self.assertEqual(self.ask(self.a,"promote",tx=tx,base=2)["code"],"source-conflict")
        self.assertEqual(self.ask(self.a,"rollback",tx=tx,base=2)["restored_revision"],3)
        self.assertEqual(self.w.overlay,before);self.assertEqual(self.w.source,before)
    def test_envelopes(self):
        self.assertEqual(self.a.handle('{"request":"x","request":"y"}')["code"],"duplicate-key")
        self.assertEqual(self.ask(self.a,"discover",protocol=2)["code"],"unsupported-version")
        self.assertEqual(self.a.handle('{"bad":NaN}')["code"],"invalid-number")
        self.assertEqual(self.ask(self.a,"inspect",key="../not-a-source")["code"],"missing-field")
        self.assertEqual(self.ask(self.a,"inspect",key="lobby.fog/density",file="/tmp/a")["code"],"unexpected-field")
        self.assertEqual(self.a.handle("x"*2049)["code"],"payload-too-large")
    def test_bound_and_disconnect(self):
        for i in range(k.MAX_KEYS): self.ask(self.p,"observe")
        self.assertEqual(self.ask(self.p,"observe")["code"],"session-full")
        q=k.Session();self.ask(q,"action",action="forward-down");self.assertEqual(q.held,{"forward"})
        q.disconnect();self.assertFalse(q.held);self.assertEqual(self.ask(q,"observe")["code"],"disconnected")
    def test_framing(self):
        good=b'{"protocol":1,"session":"fixture","request":"ok","op":"observe"}\n'
        raw=b'x'*5000+b'\n'+b'\xff\n'+good
        answers=subprocess.run([sys.executable,str(p)],input=raw,stdout=subprocess.PIPE,check=True).stdout.splitlines()
        self.assertEqual(len(answers),3);self.assertEqual(json.loads(answers[0])['code'],"payload-too-large")
        self.assertEqual(json.loads(answers[1])['code'],"malformed");self.assertEqual(json.loads(answers[2])['outcome'],"unassessed")
if __name__=="__main__":unittest.main()
