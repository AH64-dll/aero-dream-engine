"""Build and audit installed-only 1x/10x content exports; does not claim frame time or GPU residency."""
from __future__ import annotations
import hashlib,json,pathlib,subprocess,sys,tempfile,time,statistics,zipfile
def run(args):
 at=time.perf_counter_ns();r=subprocess.run(args,text=True,capture_output=True,check=True);return (time.perf_counter_ns()-at)/1e6,r.stdout
def fields(line):return dict(i.split('=',1) for i in line.split() if '=' in i)
def sha(data):return hashlib.sha256(data).hexdigest()
def sized(p):return sum(x.stat().st_size for x in p.rglob('*') if x.is_file())
def ident(p):return {x.relative_to(p).as_posix():sha(x.read_bytes()) for x in sorted(p.rglob('*')) if x.is_file()}
def clone_scene(src,n):
 if not n:return src
 rows=[r.split('\t') for r in src.splitlines()[1:]];names={r[0]:f'sector{n:02d}.{r[0]}' for r in rows}
 for r in rows:
  r[0]=names[r[0]];r[4]=f'src/sector{n:02d}.aero'
  pp=[p.split('=',1) for p in r[5].split(';')];r[5]=';'.join(k+'='+names.get(v,v) for k,v in pp)
  if r[6]!='-':r[6]=','.join(names[d] for d in r[6].split(','))
 return 'aero-content-v1\n'+''.join('\t'.join(r)+'\n' for r in rows)
def main():
 binary,root,out=map(lambda x:pathlib.Path(x).absolute(),sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
 with tempfile.TemporaryDirectory(prefix='aero-content-scale-') as td:
  td=pathlib.Path(td);source=root.read_text();rows=[]
  for size in [1,10]:
   case=td/f'installed-{size}';src=case/'src';src.mkdir(parents=True);cache=case/'scratch-cache'
   keys=[];source_bytes=0;times=[]
   for n in range(size):
    name='lobby.aero' if n==0 else f'sector{n:02d}.aero';f=src/name;f.write_text(clone_scene(source,n));source_bytes+=f.stat().st_size
    elapsed,st=run([binary,'cook',f,cache]);cold=fields(st.splitlines()[0]);assert int(cold['written'])==31
    warm_elapsed,st=run([binary,'cook',f,cache]);warm=fields(st.splitlines()[0]);assert (warm['hits'],warm['written'])==('31','0');keys.append(warm['digest']);times.append((elapsed,warm_elapsed))
   dest=case/'ship';_,_=run([binary,'export',cache,dest,*keys]);assert sorted(f.name for f in dest.iterdir())==['CREDITS.tsv','ENTRY','indexes','objects']
   # Independent cold rebuild from the authored sector source into another empty store.
   second=case/'independent';newkeys=[]
   for n in range(size):
    f=src/('lobby.aero' if n==0 else f'sector{n:02d}.aero');_,st=run([binary,'cook',f,second]);newkeys.append(fields(st.splitlines()[0])['digest'])
   dest2=case/'ship2';run([binary,'export',second,dest2,*newkeys]);assert ident(dest)==ident(dest2)
   samples=[]
   for _ in range(7):
    elapsed,txt=run([binary,'verify',dest,keys[0]]);samples.append(elapsed);active=fields(txt)
   record={'installed_cells':size,'installed_records':size*31,'entry_sha':keys[0],'index_digests':keys,'source_bytes':source_bytes,'export_bytes':sized(dest),'active_reads':{k:int(active[k]) for k in ['objects','index_bytes','object_bytes']},'warm_verify_process_ms':samples,'warm_verify_median_process_ms':statistics.median(samples),'cook_ms_cold_warm':times,'independent_export_identical':True,'payload_sha256':ident(dest)}
   archive=out/f'installed-{size}x.zip'
   with zipfile.ZipFile(archive,'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
    for member in sorted(ident(dest)):
     zi=zipfile.ZipInfo(member,(1980,1,1,0,0,0));zi.compress_type=zipfile.ZIP_DEFLATED;zi.external_attr=0o100644<<16
     z.writestr(zi,(dest/member).read_bytes())
   record['zip_sha256']=sha(archive.read_bytes());record['zip_bytes']=archive.stat().st_size
   (out/f'installed-{size}x.json').write_text(json.dumps(record,indent=2)+'\n');rows.append(record)
  a,b=rows;assert a['entry_sha']==b['entry_sha'] and a['active_reads']==b['active_reads'] and a['export_bytes']<b['export_bytes']
  print('PASS isolated installation axis; same active digest/payload reads:',a['entry_sha'],a['active_reads']);print('export bytes 1x/10x',a['export_bytes'],b['export_bytes'],'warm subprocess medians ms',a['warm_verify_median_process_ms'],b['warm_verify_median_process_ms'])
if __name__=='__main__':main()
