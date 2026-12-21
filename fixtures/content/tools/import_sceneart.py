"""Offline importer for this project's original, reviewed, bounded interchange profile.
GLB: single indexed triangles/2-joint/translation clip, metric RH Y up.
PNG: non-interlaced truecolor RGBA8, grid metadata. External resources disallowed.
References: Khronos glTF 2.0 sections 3.4, 3.6, 3.7.3 and 3.11; W3C PNG 3 §9.
"""
import hashlib,json,math,os,re,struct,sys,tempfile,zlib
from pathlib import Path
def check(ok,msg):
 if not ok:raise ValueError(msg)
def data(p):
 check(not p.is_symlink() and p.is_file(),f'{p.name}: expected a regular source')
 with p.open('rb') as f:
  b=f.read(2**20+1)
 check(len(b)<=2**20,f'{p.name}: source exceeds 1 MiB')
 return b
def indexed(items,index,label):
 check(type(index) is int and 0<=index<len(items),f'invalid {label} index')
 return items[index]
def finite(xs):return all(type(x) in (float,int) and math.isfinite(x) and abs(x)<1000000 for x in xs)
def parse_glb(b):
 check(len(b)>=28,'GLB truncated'); magic,ver,total=struct.unpack_from('<III',b);check(magic==0x46546c67 and ver==2 and total==len(b),'GLB header')
 def chunk(pos,tag):
  check(0<=pos<=len(b)-8,'GLB truncated chunk');n,t=struct.unpack_from('<I4s',b,pos);check(t==tag and n%4==0 and pos+8+n<=len(b),'GLB chunk');return pos+8+n,b[pos+8:pos+8+n]
 off,raw=chunk(12,b'JSON');off,buf=chunk(off,b'BIN\0');check(off==len(b),'GLB unhandled chunks');g=json.loads(raw)
 check(g['asset']['version']=='2.0' and not g.get('extensionsUsed') and len(g['buffers'])==1 and 'uri' not in g['buffers'][0],'unsupported GLB profile')
 length_b=g['buffers'][0]['byteLength'];check(type(length_b) is int and length_b>0 and 0<=len(buf)-length_b<=3,'GLB buffer length')
 def acc(idx,kind,component):
  a=indexed(g['accessors'],idx,'accessor');check(a['type']==kind and a['componentType']==component and not a.get('sparse') and not a.get('normalized'),'accessor type')
  v=indexed(g['bufferViews'],a['bufferView'],'buffer view');check(type(v.get('buffer')) is int and v.get('buffer')==0,'external view')
  count=a['count'];arity={'VEC3':3,'VEC4':4,'SCALAR':1}[kind];fmt={5121:'B',5123:'H',5126:'f'}[component]*arity;length=struct.calcsize('<'+fmt);stride=v.get('byteStride',length)
  view_start=v.get('byteOffset',0);view_length=v['byteLength'];delta=a.get('byteOffset',0)
  check(all(type(q) is int for q in [count,stride,view_start,view_length,delta]) and all(q>=0 for q in [view_start,delta]),'accessor offsets')
  start=view_start+delta;end=view_start+view_length
  check(0<count<100000 and 0<=start<end<=length_b and stride>=length and start+(count-1)*stride+length<=end,'accessor bounds')
  result=[struct.unpack_from('<'+fmt,buf,start+i*stride) for i in range(count)]
  check(all(finite(r) for r in result),'nonfinite values');return result
 check(len(g['meshes'])==len(g['skins'])==len(g['animations'])==1,'one mesh/skin/clip only')
 mesh=g['meshes'][0];check(len(mesh['primitives'])==1,'one primitive');p=mesh['primitives'][0];check(p.get('mode',4)==4 and 'targets' not in p,'primitive')
 at=p['attributes'];check(set(at)=={'POSITION','NORMAL','JOINTS_0','WEIGHTS_0'},'unsupported mesh attributes')
 pos=acc(at['POSITION'],'VEC3',5126);norm=acc(at['NORMAL'],'VEC3',5126);j=acc(at['JOINTS_0'],'VEC4',5121);w=acc(at['WEIGHTS_0'],'VEC4',5126)
 idx=[i[0] for i in acc(p['indices'],'SCALAR',5123)]
 check(3<=len(pos)<=8192 and len(pos)==len(norm)==len(j)==len(w) and 3<=len(idx)<=131072 and len(idx)%3==0 and all(i<len(pos) for i in idx),'vertex or index count')
 check(all(abs(v)<=1000 for row in pos for v in row),'vertex outside supported bounds')
 check(all(abs(sum(v*v for v in r)-1)<1e-4 for r in norm),'normal not unit')
 skin=g['skins'][0];jids=skin['joints'];check(len(jids)==2 and len(set(jids))==2 and skin.get('inverseBindMatrices') is None and skin['skeleton']==jids[0],'only two-joint identity-bind profile supported')
 nodes=g['nodes'];joints=[indexed(nodes,i,'joint node') for i in jids]
 check(jids[1] in joints[0].get('children',[]) and not any(set(n)&{'translation','rotation','scale','matrix'} for n in nodes),'unsupported node transforms')
 names=[n['name'] for n in joints]
 check(len(set(names))==2 and all(isinstance(n,str) and 0<len(n.encode())<=96 for n in names),'joint names')
 check(all(max(r)<=1 for r in j) and all(min(r)>=0 and abs(sum(r)-1.)<1e-5 for r in w),'invalid joints or weights')
 anim=g['animations'][0];check(len(anim['channels'])==len(anim['samplers'])==1,'unsupported channels')
 ch=anim['channels'][0];sm=indexed(anim['samplers'],ch['sampler'],'animation sampler');check(sm.get('interpolation','LINEAR')=='LINEAR' and ch['target']=={'node':jids[1],'path':'translation'},'unsupported animation')
 times=[i[0] for i in acc(sm['input'],'SCALAR',5126)];trans=acc(sm['output'],'VEC3',5126)
 check(1<len(times)==len(trans)<=2048 and times[0]==0 and .001<=times[-1]<=3600 and all(a<b for a,b in zip(times,times[1:])),'bad clip interval')
 check(isinstance(anim['name'],str) and 0<len(anim['name'].encode())<=96 and all(abs(v)<=1000 for row in trans for v in row),'bad clip name or translation bounds')
 material=indexed(g['materials'],p['material'],'material');check(material.get('alphaMode','OPAQUE')=='OPAQUE','only opaque lamp materials are rendered')
 mat=material['pbrMetallicRoughness'];albedo=mat['baseColorFactor'];rough=mat['roughnessFactor'];metal=mat.get('metallicFactor',1.);check(finite(albedo+[rough,metal]) and len(albedo)==4 and all(0<=v<=1 for v in albedo+[rough,metal]),'bad material')
 # Import settings: authored +Z front marker -> game -Z (+180 degrees about Y); no mirroring.
 turn=lambda r:[-r[0],r[1],-r[2]]
 return dict(positions=list(map(turn,pos)),normals=list(map(turn,norm)),indices=idx,joints=j,weights=w,joint_parents=[None,0],joint_names=names,inverse_bind_identity=True,clip_name=anim['name'],clip_seconds=times[-1],key_times=times,key_translations=list(map(turn,trans)),albedo_linear=albedo,roughness=rough,metallic=metal)
def png(b):
 check(b[:8]==b'\x89PNG\r\n\x1a\n','bad PNG signature');offset=8;idat=bytearray();header=None;ended=False
 while offset<len(b):
  check(offset+12<=len(b),'PNG truncated chunk');n,t=struct.unpack_from('>I4s',b,offset);check(n<=2**20 and offset+n+12<=len(b),'PNG chunk bounds')
  v=b[offset+8:offset+8+n];crc=struct.unpack_from('>I',b,offset+8+n)[0];check(crc==zlib.crc32(t+v)&0xffffffff,'PNG CRC');offset+=12+n
  if t==b'IHDR':
   check(header is None and len(v)==13 and not idat,'PNG IHDR');header=struct.unpack('>IIBBBBB',v)
  elif t==b'IDAT':check(header and not ended,'unexpected IDAT');idat+=v
  elif t==b'IEND':check(not n and offset==len(b),'bad IEND');ended=True
  elif t[0]<97:raise ValueError('unsupported critical PNG chunk')
 check(header and ended,'incomplete PNG');w,h,*opts=header;check(0<w<=1024 and 0<h<=1024 and opts==[8,6,0,0,0],'PNG must be noninterlaced RGBA8')
 d=zlib.decompressobj();expected=(w*4+1)*h;raw=d.decompress(idat,expected+1);check(len(raw)==expected and d.eof and not d.unused_data,'PNG stream length')
 out=[];prev=bytearray(w*4)
 def paeth(a,b,c):
  p=a+b-c;v=[abs(p-a),abs(p-b),abs(p-c)];return [a,b,c][v.index(min(v))]
 for row in range(h):
  start=row*(w*4+1);f=raw[start];check(f<=4,'unknown row filter');line=bytearray(raw[start+1:start+1+w*4])
  for i in range(len(line)):
   left=line[i-4] if i>=4 else 0;up=prev[i];ul=prev[i-4] if i>=4 else 0
   line[i]=(line[i]+[0,left,up,(left+up)//2,paeth(left,up,ul)][f])%256
  out.append(line);prev=line
 return w,h,out
def vector(v,low,high):
 return isinstance(v,list) and len(v)==3 and finite(v) and all(low<=x<=high for x in v)
def identifier(s):
 return isinstance(s,str) and s not in ('.','..') and re.fullmatch(r'[A-Za-z0-9._-]{1,96}',s) is not None
def validate_layout(valley,neighborhood,sources):
 check(type(valley.get('schema')) is int and valley['schema']==1 and (valley['id'],valley['axis'],valley['forward'],valley['units'])==('valley','Y','-Z','m') and finite([valley['water_y']]) and abs(valley['water_y'])<=1000,'invalid Valley basis/schema')
 cells=valley['cells'];check(isinstance(cells,list) and 1<=len(cells)<=128,'invalid Valley cell count')
 ids=set();pois=set()
 for cell in cells:
  sid=cell['id'];poi=cell['poi'];pid=poi['id']
  check(identifier(sid) and sid not in ids and identifier(pid) and pid not in pois,'invalid or duplicate cell/POI ID')
  ids.add(sid);pois.add(pid)
  check(type(cell['priority']) is int and -(2**31)<=cell['priority']<2**31,'cell priority')
  check(vector(cell['center'],-1000,1000) and vector(cell['half'],0,1000) and all(x>0 for x in cell['half']) and vector(poi['position'],-1000,1000),f'{sid}: invalid cell extents')
  check(all(abs(a-b)<=half for a,b,half in zip(poi['position'],cell['center'],cell['half'])),f'{sid}: POI outside its cell')
  files=cell['files']
  check(isinstance(files,list) and 1<=len(files)<=128 and all(isinstance(x,str) and x in sources for x in files) and len(set(files))==len(files),f'{sid}: unresolved or repeated cell source')
 check(type(neighborhood.get('schema')) is int and neighborhood['schema']==1 and (neighborhood['id'],neighborhood['axis'],neighborhood['units'],neighborhood['resolve_by_area'],neighborhood['mechanics_source'])==('neighborhood','Y','m','neighborhood','fixtures/gameplay/adventure/rooms.csv') and neighborhood['visible_only'] is True and vector(neighborhood['ambient_tint'],0,1),'invalid Neighborhood basis/schema')
 signs=neighborhood['signs'];check(isinstance(signs,list) and len(signs)<=128 and all(isinstance(x,str) and 0<len(x.encode())<=128 for x in signs),'invalid sign names')
def run(p,output):
 manifest=json.loads(data(p/'attribution.json'));check(type(manifest.get('schema')) is int and manifest['schema']==1 and manifest['license']=='LicenseRef-ProjectFixture','unapproved attribution schema or license')
 required={'signal-lamp.glb','garden-stack.png','garden-stack.json','valley.json','neighborhood.json'}
 check(set(manifest['files'])==required,'source set mismatch')
 sources={k:data(p/k) for k in sorted(required)}
 for k,b in sources.items():check(hashlib.sha256(b).hexdigest()==manifest['files'][k],f'{k} source hash changed')
 m=parse_glb(sources['signal-lamp.glb']);w,h,pixels=png(sources['garden-stack.png'])
 s=json.loads(sources['garden-stack.json']);nx,ny=s['grid'];sw,sh=s['tile_px']
 check(all(type(x) is int for x in [nx,ny,sw,sh,s['schema']]) and s['schema']==1 and s['albedo']=='garden-stack.png' and 1<=nx<=32 and ny==1 and 1<=sw<=64 and 1<=sh<=64 and sw*nx==w and sh==h and s['axis']=='Y' and finite([s['step_m']]) and .0001<=s['step_m']<=100 and vector(s['half_m'],0,1000) and all(x>0 for x in s['half_m']) and s['slice_order']=='left-to-right-bottom-to-top','bad stack layout')
 check(all(row[x] in (0,255) for row in pixels for x in range(3,len(row),4)),'atlas alpha must be 0 or 255')
 stack=dict(width=sw,height=sh,step_m=s['step_m'],half_m=s['half_m'],layers=[[list(row[4*x:4*x+4]) for row in pixels for x in range(i*sw,(i+1)*sw)] for i in range(nx)])
 valley=json.loads(sources['valley.json']);neighborhood=json.loads(sources['neighborhood.json'])
 validate_layout(valley,neighborhood,sources)
 final=dict(schema=1,sources=manifest['files'],lamp=m,stack=stack,valley=valley,neighborhood=neighborhood)
 encoded=(json.dumps(final,separators=(',',':'),sort_keys=True,allow_nan=False)+'\n').encode()
 check(len(encoded)<=2**21,'cooked scene art exceeds 2 MiB')
 temp=None
 try:
  with tempfile.NamedTemporaryFile(dir=output.parent,prefix='.sceneart-',delete=False) as f:
   temp=Path(f.name);f.write(encoded);f.flush();os.fsync(f.fileno())
  os.replace(temp,output)
 finally:
  if temp is not None:temp.unlink(missing_ok=True)
if __name__=='__main__':
 if len(sys.argv)!=3:
  sys.exit('Usage: import_sceneart.py SOURCE_DIRECTORY OUTPUT_JSON')
 try:
  run(Path(sys.argv[1]),Path(sys.argv[2]))
 except (OSError,ValueError,TypeError,AttributeError,KeyError,IndexError,OverflowError,struct.error,zlib.error) as e:
  print(f'aero art import refused: {e}',file=sys.stderr);sys.exit(2)
