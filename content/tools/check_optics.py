"""Independent B consumer: check C PPM and audio sample data, not just renderer logs.
Usage: python3 content/tools/check_optics.py reports/G0/B/c-review
"""
import hashlib, pathlib, struct, sys, wave
root = pathlib.Path(sys.argv[1])
def readppm(name):
    blob=(root/name).read_bytes()
    magic,size,maxv,px=blob.split(b"\n",3)
    assert magic==b"P6" and size==b"320 180" and maxv==b"255" and len(px)==320*180*3
    return px
a=readppm("frame-000.ppm");b=readppm("frame-030.ppm")
diff=[(i%320,i//320) for i in range(320*180) if a[i*3:i*3+3]!=b[i*3:i*3+3]]
assert len(diff)>400
# Foreground moves right; center should expose background rather than same painted box.
i=(90*320+160)*3
assert a[i:i+3]!=b[i:i+3] and a[0:3]==b[0:3]
with wave.open(str(root/"cue.wav"),"rb") as w:
 assert (w.getnchannels(),w.getsampwidth(),w.getframerate(),w.getnframes())==(1,2,48000,48000)
 a16=struct.unpack("<48000h",w.readframes(48000))
first=next(i for i,v in enumerate(a16) if v);last=max(i for i,v in enumerate(a16) if v)
assert 18*800<=first<=18*800+20 and (18+12)*800-30<=last<(18+12)*800
text=(root/"observations.txt").read_text()
kv=dict(line.split("=",1) for line in text.splitlines() if "=" in line)
assert 0<float(kv["center_depth_near"])<float(kv["center_depth_far"])<1 and int(kv["changed_pixels"])==len(diff)
assert kv["stale_equal_image_rejected"]=="true" and kv["draw_order_pixel_identical"]=="true"
assert kv["sink"]=="offscreen-pbuffer" and (root/"shader-rejection.txt").read_text().strip()
print("raster",len(a)//3,"center_before_rgb",list(a[i:i+3]),"center_after_rgb",list(b[i:i+3]),"changed_pixels",len(diff),"dirty_bounds",min(x for x,y in diff),min(y for x,y in diff),max(x for x,y in diff),max(y for x,y in diff))
print("mixer_first_nonzero",first,"last_nonzero",last,"peak_abs",max(map(abs,a16)),"mix_not_DAC")
print("pixel_sha256",hashlib.sha256(a).hexdigest(),hashlib.sha256(b).hexdigest())
