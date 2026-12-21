"""Deterministic original source authoring fixtures for the new game; no downloaded models.
Usage: python3 generate.py OUTPUT. Expected inputs are independently checked by the importer.
"""
from pathlib import Path
import json,struct,sys,zlib,math,hashlib
P=Path(sys.argv[1]); P.mkdir(parents=True,exist_ok=True)
def wr(name,obj): (P/name).write_text(json.dumps(obj,sort_keys=True,indent=2)+'\n')
# Two-piece waypoint lamp: broad cut-glass base, warm moving small signal at top.
def make_glb():
 b=bytearray();views=[];acc=[]
 def triple(vals,component,kind,count,fmt,*,bounds=None):
  while len(b)%4:b.append(0)
  raw=struct.pack('<'+len(vals)*fmt,*vals);start=len(b);b.extend(raw)
  view={'buffer':0,'byteOffset':start,'byteLength':len(raw)};v=len(views);views.append(view)
  a={'bufferView':v,'componentType':component,'count':count,'type':kind}
  if bounds:a.update(min=bounds[0],max=bounds[1])
  ix=len(acc);acc.append(a);return ix
 # Counterclockwise outward faces. 4 rings, each 6 vertices; marker spire overlaps base.
 rings=[(0.0,.43),(0.12,.55),(.73,.24),(1.10,.12)]
 pos=[];normals=[];indices=[];joints=[];weights=[]
 for i,(y,r) in enumerate(rings):
  for q in range(6):
   x,z=round(math.cos(q*math.tau/6),6),round(math.sin(q*math.tau/6),6)
   pos+= [r*x,y,r*z];normals += [x,0,z];joints += [0 if i<2 else 1,0,0,0];weights+=[1.,0.,0.,0.]
 for i in range(3):
  for k in range(6):
   q=i*6+k;n=i*6+(k+1)%6;indices += [q,q+6,n,n,q+6,n+6]
 lo=[min(pos[k::3]) for k in range(3)];hi=[max(pos[k::3]) for k in range(3)]
 position=triple(pos,5126,'VEC3',24,'f',bounds=(lo,hi));normal=triple(normals,5126,'VEC3',24,'f')
 ji=triple(joints,5121,'VEC4',24,'B');wg=triple(weights,5126,'VEC4',24,'f')
 ix=triple(indices,5123,'SCALAR',len(indices),'H')
 times=triple([0.,.5,1.],5126,'SCALAR',3,'f',bounds=([0.],[1.]))
 translations=triple([0.,0.,0.,0.,.19,0.,0.,0.,0.],5126,'VEC3',3,'f')
 gl={'asset':{'version':'2.0','generator':'Original six-sided signal lamp fixture'},'scene':0,'scenes':[{'nodes':[0]}],
 'nodes':[{'name':'SignalRoot','children':[1,2]},{'name':'Lantern','mesh':0,'skin':0},{'name':'BaseJoint','children':[3]},{'name':'FloatHead'}],
 'skins':[{'name':'SignalRig','skeleton':2,'joints':[2,3]}],
 'meshes':[{'name':'LitWaypoint','primitives':[{'attributes':{'POSITION':position,'NORMAL':normal,'JOINTS_0':ji,'WEIGHTS_0':wg},'indices':ix,'material':0}]}],
 'materials':[{'name':'SeaGlass','doubleSided':True,'pbrMetallicRoughness':{'baseColorFactor':[.08,.69,.55,1.],'metallicFactor':.12,'roughnessFactor':.25}}],
 'animations':[{'name':'pulse','samplers':[{'input':times,'output':translations,'interpolation':'LINEAR'}],'channels':[{'sampler':0,'target':{'node':3,'path':'translation'}}]}],
 'buffers':[{'byteLength':len(b)}],'bufferViews':views,'accessors':acc}
 data=json.dumps(gl,separators=(',',':'),sort_keys=True).encode();data+=b' '*(-len(data)%4); b.extend(b'\0'*(-len(b)%4))
 (P/'signal-lamp.glb').write_bytes(struct.pack('<III',0x46546c67,2,28+len(data)+len(b))+struct.pack('<I4s',len(data),b'JSON')+data+struct.pack('<I4s',len(b),b'BIN\0')+b)
make_glb()
def make_png():
 # 4 horizontal slices, 16x16 RGBA each, bottom (left) to top (right).
 size,n=16,4;raw=bytearray()
 for y in range(size):
  raw.append(0)
  for col in range(size*n):
   layer,x=divmod(col,size);dx=x-7.5;dy=y-7.5;r=(dx*dx+dy*dy)**.5
   if r<6-layer*.65:
    raw.extend((40+layer*22,141+layer*18,128+min(60,int((6-r)*8)),255))
   else: raw.extend((0,0,0,0))
 def chunk(tag,val):return struct.pack('>I',len(val))+tag+val+struct.pack('>I',zlib.crc32(tag+val)&0xffffffff)
 (P/'garden-stack.png').write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',size*n,size,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(bytes(raw),9))+chunk(b'IEND',b''))
make_png()
wr('garden-stack.json',{'schema':1,'albedo':'garden-stack.png','grid':[4,1],'tile_px':[16,16],'axis':'Y','slice_order':'left-to-right-bottom-to-top','step_m':.12,'half_m':[.48,.24,.48]})
wr('valley.json',{'schema':1,'id':'valley','axis':'Y','forward':'-Z','units':'m','water_y':0,'cells':[
 {'id':'valley.dock','priority':100,'center':[0,0,0],'half':[8,3,8],'poi':{'id':'valley.beacon','position':[2,.1,-3]},'files':['signal-lamp.glb']},
 {'id':'valley.garden','priority':40,'center':[0,0,-16],'half':[8,3,8],'poi':{'id':'valley.pool','position':[3,-.65,-13]},'files':['garden-stack.json','garden-stack.png']}]})
wr('neighborhood.json',{'schema':1,'id':'neighborhood','axis':'Y','units':'m','mechanics_source':'fixtures/gameplay/adventure/rooms.csv','resolve_by_area':'neighborhood','ambient_tint':[0.20,0.32,0.47],'signs':['Aster Lane','Listening Room'],'visible_only':True})
wr('attribution.json',{'schema':1,'license':'LicenseRef-ProjectFixture','author':'Aero Dream fixture authors','purpose':'Original standalone comparison game; no third-party game content.','import':{'handedness':'right','up':'Y','forward':'-Z','units':'m','albedo':'linear glTF / sRGB PNG'},'files':{p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(P.iterdir()) if p.name!='attribution.json'}})
