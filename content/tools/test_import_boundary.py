"""Actual Aero art authoring CLI regression, no renderer or Godot dependency."""
from pathlib import Path
import hashlib
import json
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
import zlib

ROOT = Path(__file__).resolve().parents[2]
TOOLS = ROOT / "fixtures" / "content" / "tools"
sys.path.insert(0, str(TOOLS))
import import_sceneart as importer

def hash_bytes(data):
    return hashlib.sha256(data).hexdigest()

def mutate_glb(data, f):
    n = struct.unpack_from("<I", data, 12)[0]
    g = json.loads(data[20:20+n])
    f(g)
    encoded = json.dumps(g, separators=(",", ":")).encode()
    encoded += b" " * (-len(encoded) % 4)
    rest = data[20+n:]
    return struct.pack("<III", 0x46546c67, 2, 20+len(encoded)+len(rest)) + struct.pack("<I4s", len(encoded), b"JSON") + encoded + rest

class ImportBoundary(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix="aero-import-audit-")
        self.addCleanup(self.tmp.cleanup)
        self.out = Path(self.tmp.name)
        self.source = self.out / "source"
        shutil.copytree(ROOT / "fixtures/content/src/sceneart", self.source)
        self.pack = self.out / "cooked.json"

    def authorized(self, filename, data):
        (self.source / filename).write_bytes(data)
        attribution = self.source / "attribution.json"
        meta = json.loads(attribution.read_text())
        meta["files"][filename] = hash_bytes(data)
        attribution.write_text(json.dumps(meta))

    def run_cli(self):
        return subprocess.run([sys.executable, str(TOOLS/"import_sceneart.py"), str(self.source), str(self.pack)],
                              text=True, capture_output=True, timeout=10)

    def refusal(self, diagnostic):
        prior = (ROOT/"fixtures/content/cooked/sceneart.json").read_bytes()
        self.pack.write_bytes(prior)
        r = self.run_cli()
        self.assertNotEqual(r.returncode, 0, r.stdout)
        self.assertIn(diagnostic, r.stderr)
        self.assertNotIn("Traceback", r.stderr)
        self.assertEqual(self.pack.read_bytes(), prior)

    def test_golden_exact_and_provenance_opens_each_source_once(self):
        calls = []
        read = importer.data
        def record(path):
            calls.append(path.name)
            return read(path)
        with patch.object(importer, "data", side_effect=record):
            importer.run(self.source,self.pack)
        self.assertEqual(self.pack.read_bytes(), (ROOT/"fixtures/content/cooked/sceneart.json").read_bytes())
        self.assertEqual(sorted(calls), sorted(p.name for p in self.source.iterdir()))

    def test_antialiased_atlas_is_explicitly_rejected_without_replace(self):
        w,h,lines = importer.png((self.source/"garden-stack.png").read_bytes())
        lines[8][8*4+3] = 128
        def chunk(t,b):
            return struct.pack(">I",len(b))+t+b+struct.pack(">I",zlib.crc32(t+b)&0xffffffff)
        path = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR",struct.pack(">IIBBBBB",w,h,8,6,0,0,0))
        path += chunk(b"IDAT",zlib.compress(b"".join(b"\0"+line for line in lines))) + chunk(b"IEND",b"")
        self.authorized("garden-stack.png", path)
        self.refusal("alpha must be 0 or 255")

    def test_outside_poi_is_explicitly_rejected_without_replace(self):
        name = "valley.json"
        layout = json.loads((self.source / name).read_bytes())
        layout["cells"][0]["poi"]["position"][2] = 41.5
        self.authorized(name,json.dumps(layout).encode())
        self.refusal("POI outside its cell")

    def test_transparent_lamp_material_not_silently_rendered_opaque(self):
        name = "signal-lamp.glb"
        data = mutate_glb((self.source / name).read_bytes(),lambda g:g["materials"][0].update(alphaMode="BLEND"))
        self.authorized(name,data)
        self.refusal("only opaque lamp materials are rendered")

    def test_negative_mesh_reference_does_not_retarget_to_last_accessor(self):
        name = "signal-lamp.glb"
        data = mutate_glb((self.source / name).read_bytes(),lambda g:g["animations"][0]["samplers"][0].update(output=-1))
        self.authorized(name,data)
        self.refusal("invalid accessor index")

if __name__ == "__main__":
    unittest.main()
