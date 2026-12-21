"""G0 FAKE transport. One process, fixed role, no network/OS actions or engine access."""
import argparse
import json
import sys
from hashlib import sha256

MAX_WIRE = 2048
MAX_REPLY = 1536
MAX_KEYS = 256
MAX_STAGED = 8
VERSION = 1
FIELDS = {
    "lobby.fog/density": ("fog", 0, 1000, 40, "milli-density", "source:lobby.fog"),
    "ren.combo.a/start": ("sword", 0, 240, 5, "ticks", "source:ren.combo.a"),
}
PUBLIC = {"discover", "observe", "action"}
OPS = {
    "player": PUBLIC,
    "author": {"discover","inspect","stage","apply","capture","test","compare","promote","rollback"},
    "evaluator": {"discover","audit"},
}
ARGS = {
    "discover": {"topic","cursor","limit"}, "observe": set(), "action": {"action"},
    "inspect": {"key"}, "stage": {"base","edits"}, "apply": {"tx","base"},
    "capture": {"tx","revision"}, "test": {"tx"}, "compare": {"tx"},
    "promote": {"tx","base"}, "rollback":{"tx","base"}, "audit": set(),
}
class Rejected(Exception):
    def __init__(self, code, field="request", next_action="send valid request"):
        self.code, self.field, self.next_action = code, field, next_action

def dumps(obj):
    return json.dumps(obj,allow_nan=False,sort_keys=True,separators=(",",":"),ensure_ascii=True)
def hash_of(obj):
    return sha256(dumps(obj).encode()).hexdigest()
def strict_pairs(pairs):
    obj={}
    for k,v in pairs:
        if k in obj: raise Rejected("duplicate-key")
        obj[k]=v
    return obj
def nonfinite(value):
    raise Rejected("invalid-number")
def nat(v):
    return type(v) is int and 0 <= v <= 2**32-1
def ident(s):
    return isinstance(s,str) and 0 < len(s)<=48 and s.isascii() and all(c.isalnum() or c in "-_" for c in s)

class World:
    def __init__(self):
        self.source={k:v[3] for k,v in FIELDS.items()}
        self.overlay=dict(self.source); self.revision=1; self.active=None; self.source_gen=1

class Session:
    def __init__(self,role="player",name="fixture",world=None):
        if role not in OPS or not ident(name): raise ValueError("invalid server launch config")
        self.role=role; self.name=name; self.world=world if world is not None else World()
        self.cache={}; self.txs={}; self.serial=0; self.held=set(); self.closed=False

    def err(self,e):
        v={"status":"error","code":e.code,"field":e.field,"next":e.next_action}
        if self.role!="player":v["retained_revision"]=self.world.revision
        return v

    def handle(self,line):
        try:
            if self.closed: raise Rejected("disconnected")
            if not isinstance(line,str) or len(line.encode())>MAX_WIRE:raise Rejected("payload-too-large")
            msg=json.loads(line,object_pairs_hook=strict_pairs,parse_constant=nonfinite)
            if type(msg) is not dict:raise Rejected("bad-shape")
            if type(msg.get("protocol")) is not int or msg["protocol"]!=VERSION:raise Rejected("unsupported-version","protocol","use protocol 1")
            if msg.get("session")!=self.name:raise Rejected("wrong-session")
            if "mode" in msg and msg["mode"]!=self.role:raise Rejected("forbidden")
            rid=msg.get("request")
            if not ident(rid):raise Rejected("bad-request-id")
            op=msg.get("op")
            if not isinstance(op,str) or op not in OPS[self.role]:raise Rejected("forbidden")
            if set(msg)-({"protocol","session","mode","request","op"}|ARGS[op]):raise Rejected("unexpected-field")
            key=hash_of(msg)
            if rid in self.cache:
                if self.cache[rid][0]!=key:raise Rejected("idempotency-conflict")
                return self.cache[rid][1]
            if len(self.cache)>=MAX_KEYS:raise Rejected("session-full","request","reconnect")
            try: result=self.dispatch(op,msg)
            except Rejected as e: result=self.err(e)
            result={"protocol":1,"session":self.name,"request":rid,**result}
            result.setdefault("status","ok")
            if len(dumps(result).encode())>MAX_REPLY:raise RuntimeError("fixture response bound")
            self.cache[rid]=(key,result)
            return result
        except Rejected as e:return self.err(e)
        except (ValueError,RecursionError,UnicodeError):return self.err(Rejected("malformed"))

    def disconnect(self):
        self.held.clear(); self.closed=True

    def dispatch(self,op,m):
        w=self.world
        if op=="discover":
            topic=m.get("topic",""); cursor=m.get("cursor",0); limit=m.get("limit",1)
            if not isinstance(topic,str) or len(topic)>40 or not nat(cursor) or not nat(limit) or not 1<=limit<=4:raise Rejected("bad-page")
            entries=[k for k,row in FIELDS.items() if row[0]==topic] if self.role=="author" and topic else [v for v in sorted(OPS[self.role]) if not topic or v==topic]
            page=entries[cursor:cursor+limit]
            more=cursor+len(page)<len(entries)
            return {"entries":page,"truncated":more,"next_cursor":cursor+len(page) if more else None}
        if op=="observe": return {"outcome":"unassessed","reason":"fixture-no-camera","frame":None}
        if op=="action":
            action=m.get("action")
            if action not in ("forward-down","forward-up","jump"):raise Rejected("invalid-action")
            if action=="forward-down":self.held.add("forward")
            elif action=="forward-up":self.held.discard("forward")
            return {"accepted":True,"evidence":"intent-only"}
        if op=="audit": return {"fixture":True,"revision":w.revision,"has_camera":False}
        if op=="inspect":
            k=m.get("key")
            if not isinstance(k,str) or k not in FIELDS:raise Rejected("missing-field")
            topic,lo,hi,_,unit,src=FIELDS[k]
            return {"key":k,"unit":unit,"range":[lo,hi],"value":w.overlay[k],"source":src,"revision":w.revision}
        if op=="stage":
            if not nat(m.get("base")) or m["base"]!=w.revision:raise Rejected("stale-base","base","inspect revision")
            edits=m.get("edits")
            if type(edits) is not list or not 1<=len(edits)<=len(FIELDS):raise Rejected("bad-edit-list")
            if len(self.txs)>=MAX_STAGED:raise Rejected("stage-limit")
            patch={}
            for e in edits:
                if type(e) is not dict or set(e)!={"key","value"}: raise Rejected("bad-edit")
                k,v=e["key"],e["value"]
                if not isinstance(k,str) or k not in FIELDS or k in patch:raise Rejected("bad-edit-key")
                _,lo,hi,*_=FIELDS[k]
                if type(v) is not int or not lo<=v<=hi:raise Rejected("out-of-range",k,"inspect allowed range")
                patch[k]=v
            self.serial+=1; tx="t"+str(self.serial)
            self.txs[tx]={"base":w.revision,"before":dict(w.overlay),"source_gen":w.source_gen,"patch":patch,"state":"staged"}
            return {"tx":tx,"base":w.revision,"diff":patch,"checks":["fresh-render","combat-event"],"evidence":"fixture-only"}
        tx=m.get("tx")
        if not isinstance(tx,str) or tx not in self.txs:raise Rejected("unknown-transaction")
        t=self.txs[tx]
        if op in ("apply","promote","rollback") and (not nat(m.get("base")) or w.revision!=m["base"]):raise Rejected("stale-base","base","inspect revision")
        if op=="apply":
            if t["base"]!=w.revision or t["state"]!="staged":raise Rejected("stale-transaction")
            if w.active is not None:raise Rejected("candidate-active")
            w.overlay={**w.overlay,**t["patch"]};w.revision+=1;w.active=(self,tx);t["state"]="applied"
            return {"tx":tx,"active_revision":w.revision,"evidence":"pending"}
        if w.active!=(self,tx) or t["state"]!="applied":raise Rejected("not-active")
        if op=="capture":
            if not nat(m.get("revision")) or m["revision"]!=w.revision:raise Rejected("stale-capture")
            return {"tx":tx,"outcome":"unassessed","origin":"no-render","frame":None}
        if op=="test":return {"tx":tx,"outcome":"unassessed","reason":"no-oracle-or-runtime"}
        if op=="compare":return {"tx":tx,"diff":t["patch"],"state_hash":hash_of(w.overlay),"evidence":"pending"}
        if op=="promote":
            if t["source_gen"]!=w.source_gen:raise Rejected("source-conflict")
            raise Rejected("proof-required","evidence","run independent checks on real candidate")
        if op=="rollback":
            w.overlay=dict(t["before"]);w.revision+=1;t["state"]="rolled-back";w.active=None
            return {"tx":tx,"restored_revision":w.revision,"state_hash":hash_of(w.overlay)}
        raise Rejected("unsupported")

def main():
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument("--fixture-role",choices=sorted(OPS),default="player");ap.add_argument("--fixture-session",default="fixture")
    args=ap.parse_args();session=Session(args.fixture_role,args.fixture_session)
    stream=sys.stdin.buffer
    while True:
        raw=stream.readline(MAX_WIRE+2)
        if not raw:break
        if len(raw)>MAX_WIRE+1 or (len(raw)>MAX_WIRE and not raw.endswith(b"\n")):
            if not raw.endswith(b"\n"):
                while raw and not raw.endswith(b"\n"): raw=stream.readline(MAX_WIRE+2)
            out=session.err(Rejected("payload-too-large"))
        else:
            try:out=session.handle(raw.rstrip(b"\n").decode("utf8"))
            except UnicodeError:out=session.err(Rejected("malformed"))
        print(dumps(out),flush=True)
    session.disconnect()
if __name__=="__main__":main()
