"""Independent-from-recording local negative and UI checks; uses an in-memory offline browser document."""
import argparse,contextlib,hashlib,json,os,pathlib,sys,tempfile,zipfile
from playwright.sync_api import sync_playwright
from bundle import MEMBERS,read,restore,view,sha,canonical
def main():
 p=argparse.ArgumentParser();p.add_argument('app',type=pathlib.Path);p.add_argument('bundle',type=pathlib.Path);p.add_argument('--report',type=pathlib.Path,required=True);a=p.parse_args();m,d=read(a.bundle,a.app);out={}
 with tempfile.TemporaryDirectory()as s:
  s=pathlib.Path(s);wrong=s/'other-build';wrong.write_bytes(b'invalid')
  try:read(a.bundle,wrong)
  except ValueError as e:out['wrong_build']=str(e)
  else:raise AssertionError('wrong build accepted')
  broken=s/'changed.zip'
  with zipfile.ZipFile(a.bundle) as src,zipfile.ZipFile(broken,'w',zipfile.ZIP_DEFLATED)as dst:
   for info in src.infolist():
    b=src.read(info);dst.writestr(info,b+b' ' if info.filename=='events.ndjson'else b)
  try:read(broken,a.app)
  except ValueError as e:out['changed_trace']=str(e)
  else:raise AssertionError('changed trace accepted')
  # Even a newly rehashed bundle must not substitute someone else's normal input or camera.
  for field in ('input','camera','invented_sound','invented_approval'):
   changed=dict(d);meta=dict(m)
   if field=='input':changed['input.tsv']=b'1\tright\tdown\n2\tright\tup\n'
   elif field=='camera':meta['camera']='spectator'
   elif field=='invented_sound':meta['audio']='recorded'
   else:meta['human_approval']=True
   meta['hashes']={k:sha(v)for k,v in changed.items()};path=s/(field+'.zip')
   with zipfile.ZipFile(path,'w',zipfile.ZIP_DEFLATED)as z:
    for k,v in changed.items():z.writestr(k,v)
    z.writestr('manifest.json',canonical(meta))
   try:restore(path,a.app)
   except ValueError as e:out['mismatched_'+field]=str(e)
   else:raise AssertionError('accepted mismatched '+field)
  # Build trusted view without opening the bundle's embedded HTML.
  html=s/'review.html';view(a.bundle,a.app,html);requests=[];errors=[]
  with sync_playwright()as pw:
   br=pw.chromium.launch(executable_path=os.environ.get('AERO_CHROMIUM','/usr/bin/chromium'),headless=True,args=['--disable-dev-shm-usage']);ctx=br.new_context(accept_downloads=True);ctx.set_offline(True);page=ctx.new_page();page.on('pageerror',lambda e:errors.append(str(e)));page.on('request',lambda r:requests.append(r.url.split(':',1)[0]))
   page.goto(html.as_uri());page.wait_for_function("document.querySelector('video').readyState>=2")
   assert page.locator('#a option').count()==4 and page.locator('#b option').count()==4
   page.select_option('#a','41');page.select_option('#b','80');assert page.locator('#ia').get_attribute('src')!=page.locator('#ib').get_attribute('src')
   page.select_option('#speed','.25');page.locator('#toggle').click();page.wait_for_timeout(140);page.locator('#toggle').click();tick=page.locator('#movie').evaluate('(v)=>v.currentTime');page.wait_for_timeout(120);assert abs(page.locator('#movie').evaluate('(v)=>v.currentTime')-tick)<.002, 'pause drift'
   page.locator('#note').fill('Review replayed target at tick 66; software test, not real approval');page.select_option('#verdict','pending')
   with page.expect_download()as dl:page.locator('#save').click()
   f=s/'note.json';dl.value.save_as(f);note=json.loads(f.read_text());assert note['decision']=='pending' and not note['modifies_source']
   assert 41<=note['tick']<=80 and note['reference']==41 and note['marked']==80
   assert not errors and all(x in ('file','data','blob') for x in requests)
   out.update(viewer_offline=True,pause_holds=True,movie_seconds=page.locator('#movie').evaluate('(v)=>v.duration'),review_note=note,audio=m['audio'],references=True)
   ctx.close();br.close()
 a.report.write_text(json.dumps(out,indent=2)+'\n');print(json.dumps(out))
if __name__=='__main__':main()
