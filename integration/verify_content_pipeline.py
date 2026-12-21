"""Verify Stage 3 (AD18) content pipeline: cold vs incremental cook agreement,
partial dependency rebuild, pointed rejection of broken refs/licenses/tampering.
"""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

cook = Path(sys.argv[1]).resolve()
src_fixture = Path(sys.argv[2]).resolve()
out = Path(sys.argv[3]).resolve()
out.mkdir(parents=True, exist_ok=True)


def run(args, expect_ok=True):
    proc = subprocess.run([str(cook), *map(str, args)], capture_output=True, text=True)
    if (proc.returncode == 0) != expect_ok:
        raise RuntimeError((args, proc.returncode, proc.stdout, proc.stderr))
    return proc.stdout, proc.stderr


def tree_hashes(root):
    return {
        p.relative_to(root).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in sorted(root.rglob("*"))
        if p.is_file()
    }


def fields(stdout):
    return dict(tok.split("=", 1) for tok in stdout.split() if "=" in tok)


# 1. Audit clean manifest & capture license/dependency inventory.
audit_out, _ = run(["audit", src_fixture])
audit = json.loads(audit_out)
assert audit["total_records"] > 0 and audit["license_counts"]
assert all(r["license"] for r in audit["records"])

with tempfile.TemporaryDirectory(prefix="aero-ad18-") as tmp:
    t = Path(tmp)
    c1, c2 = t / "cold", t / "inc"
    e1, e2 = t / "exp1", t / "exp2"

    # 2. Cold cook vs second incremental warm cook produce identical digest & cache files.
    out_cold, _ = run(["cook", src_fixture, c1])
    st_cold = fields(out_cold)
    digest = st_cold["digest"]
    assert int(st_cold["written"]) > 0 and int(st_cold["hits"]) == 0
    out_warm, _ = run(["cook", src_fixture, c1])
    st_warm = fields(out_warm)
    assert st_warm["digest"] == digest and int(st_warm["written"]) == 0 and int(st_warm["hits"]) > 0

    # Independent cold cook matches byte-for-byte.
    out_c2, _ = run(["cook", src_fixture, c2])
    assert fields(out_c2)["digest"] == digest
    run(["export", c1, e1, digest])
    run(["export", c2, e2, digest])
    assert tree_hashes(e1) == tree_hashes(e2)

    # 3. Edit one record -> only that record (plus dependent index) is rewritten.
    edited = t / "edited.aero"
    raw = src_fixture.read_text(encoding="utf-8")
    assert "density=0.04" in raw
    edited.write_text(raw.replace("density=0.04", "density=0.07", 1), encoding="utf-8")
    out_edit, _ = run(["cook", edited, c1])
    st_edit = fields(out_edit)
    assert st_edit["digest"] != digest
    assert 1 <= int(st_edit["written"]) <= 2 and int(st_edit["hits"]) >= int(st_warm["hits"]) - 2, (st_edit, st_warm, out_edit)

    # 4. Pointed rejection: disallowed license.
    bad_lic = t / "bad_lic.aero"
    bad_lic.write_text(raw.replace("LicenseRef-ProjectFixture", "PROPRIETARY-UNKNOWN", 1), encoding="utf-8")
    _, err_lic = run(["audit", bad_lic], expect_ok=False)
    assert "license" in err_lic and "unsupported-license" in err_lic, err_lic

    # 5. Pointed rejection: broken dependency reference.
    bad_ref = t / "bad_ref.aero"
    bad_ref.write_text(raw.replace("lobby.camera.pose", "lobby.missing.pose", 1), encoding="utf-8")
    _, err_ref = run(["audit", bad_ref], expect_ok=False)
    assert "lobby.missing.pose" in err_ref or "missing" in err_ref, err_ref

    # 6. Pointed rejection: invalid bounds / unit (negative half extent).
    bad_bound = t / "bad_bound.aero"
    bad_bound.write_text(raw.replace("half=0.9,0.1,2.4", "half=-0.9,0.1,2.4", 1), encoding="utf-8")
    _, err_bound = run(["audit", bad_bound], expect_ok=False)
    assert err_bound.strip(), "expected error on negative half extent"

    # 7. Tampered cache object rejected on verify.
    tamper_cache = t / "tamper"
    shutil.copytree(c2, tamper_cache)
    obj = next((tamper_cache / "objects").iterdir())
    data = bytearray(obj.read_bytes())
    data[-1] ^= 0xFF
    obj.write_bytes(data)
    _, err_tamper = run(["verify", tamper_cache, digest], expect_ok=False)
    assert err_tamper.strip(), "expected error on tampered cache object"

report = {
    "status": "pass",
    "cook_binary_sha256": hashlib.sha256(cook.read_bytes()).hexdigest(),
    "fixture": str(src_fixture),
    "manifest_digest": digest,
    "cold_written": int(st_cold["written"]),
    "warm_hits": int(st_warm["hits"]),
    "warm_written": int(st_warm["written"]),
    "single_edit_written": int(st_edit["written"]),
    "single_edit_hits": int(st_edit["hits"]),
    "independent_export_identical": True,
    "rejected_bad_license": err_lic.strip(),
    "rejected_broken_ref": err_ref.strip(),
    "rejected_bad_bound": err_bound.strip(),
    "rejected_tampered_cache": err_tamper.strip(),
    "license_counts": audit["license_counts"],
    "total_records": audit["total_records"],
}
(out / "content-audit.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
(out / "license-inventory.json").write_text(json.dumps(audit, indent=2) + "\n", encoding="utf-8")
print(json.dumps(report, indent=2))
