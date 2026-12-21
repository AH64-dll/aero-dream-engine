"""Rehearse offline install, pristine verification, upgrade v0.1.0 -> v0.1.1-rehearsal,
and rollback back to v0.1.0 with zero lost player progress (AD23).
"""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

source = Path(sys.argv[1]).resolve()
release_root = Path(sys.argv[2]).resolve()
out = Path(sys.argv[3]).resolve()
out.mkdir(parents=True, exist_ok=True)
tar_v1 = release_root / "aero-dream-v0.1.0-linux-x86_64.tar.gz"
assert tar_v1.is_file(), f"missing {tar_v1}"

env = {
    **os.environ,
    "SDL_VIDEODRIVER": "dummy",
    "SDL_AUDIODRIVER": "dummy",
    "EGL_PLATFORM": "surfaceless",
    "LIBGL_ALWAYS_SOFTWARE": "1",
}

with tempfile.TemporaryDirectory(prefix="aero-rehearse-") as tmp:
    t = Path(tmp)
    # 1. Clean offline unpack of v0.1.0
    with tarfile.open(tar_v1, "r:gz") as tf:
        tf.extractall(t, filter="data")
    v1_dir = t / "aero-dream-v0.1.0-linux-x86_64"
    audit_raw = subprocess.check_output(
        [sys.executable, "verify_release.py", "--pristine"], cwd=v1_dir, text=True
    )
    audit = json.loads(audit_raw)
    assert audit["pristine"] and audit["events"] == 71 and audit["earned_stamp"] == 1

    # 2. Shipping isolation audit on packaged binary
    ship_out = out / "shipped-check"
    if ship_out.exists():
        shutil.rmtree(ship_out)
    subprocess.run(
        [
            sys.executable,
            "-B",
            str(source / "integration/verify_shipped.py"),
            str(v1_dir / "aero-dream"),
            str(ship_out),
            str(source),
        ],
        check=True,
    )

    # 3. Build v0.1.1-rehearsal package using the same shipping binary (separate metadata)
    v2_root = t / "v2-pkg"
    v2_root.mkdir()
    subprocess.run(
        [sys.executable, "-B", str(source / "integration/build_release.py"), str(source), str(v2_root), "0.1.1-rehearsal"],
        check=True,
    )
    v2_dir = v2_root / "aero-dream-v0.1.1-rehearsal-linux-x86_64"
    audit_v2 = json.loads(
        subprocess.check_output(
            [sys.executable, "verify_release.py", "--pristine"], cwd=v2_dir, text=True
        )
    )
    assert audit_v2["pristine"]

    # 4. Player progress slot across v0.1.0 -> v0.1.1-rehearsal -> rollback v0.1.0
    slot = t / "player-slot"
    slot.mkdir()
    # Play 120 ticks on v0.1.0 using live slot? Note slots reject --replay, so run interactive
    # under Xvfb with dummy video? Actually slot runs cleanly with SDL dummy + stop 120!
    r1 = subprocess.run(
        [str(v1_dir / "aero-dream"), "adventure", "--slot", str(slot), "--stop", "60", "--reduced-motion"],
        env=env,
        capture_output=True,
        text=True,
        timeout=30,
        check=True,
    )
    hist1 = json.loads(
        subprocess.check_output([str(v1_dir / "aero-dream"), "slot-history", str(slot)], text=True)
    )
    assert len(hist1) == 1 and hist1[0]["tick"] == 60, hist1

    # Upgrade to v0.1.1-rehearsal and continue saving on the same slot
    subprocess.run(
        [str(v2_dir / "aero-dream"), "adventure", "--slot", str(slot), "--stop", "120", "--reduced-motion"],
        env=env,
        capture_output=True,
        text=True,
        timeout=30,
        check=True,
    )
    hist2 = json.loads(
        subprocess.check_output([str(v2_dir / "aero-dream"), "slot-history", str(slot)], text=True)
    )
    assert len(hist2) == 2 and hist2[0]["tick"] == 120 and hist2[1]["tick"] == 60, hist2

    # Rollback to v0.1.0: verify newest generation opens cleanly and generation 1 recovers cleanly
    subprocess.run(
        [str(v1_dir / "aero-dream"), "adventure", "--slot", str(slot), "--stop", "140", "--reduced-motion"],
        env=env,
        capture_output=True,
        text=True,
        timeout=30,
        check=True,
    )
    subprocess.run(
        [str(v1_dir / "aero-dream"), "adventure", "--slot", str(slot), "--recover", "1", "--stop", "90", "--reduced-motion"],
        env=env,
        capture_output=True,
        text=True,
        timeout=30,
        check=True,
    )
    hist_final = json.loads(
        subprocess.check_output([str(v1_dir / "aero-dream"), "slot-history", str(slot)], text=True)
    )
    assert len(hist_final) == 4 and hist_final[0]["generation"] == 4, hist_final

report = {
    "status": "pass",
    "v1_pristine_audit": audit,
    "v2_pristine_audit": audit_v2,
    "slot_history_after_upgrade_rollback_recover": hist_final,
    "scope": "Automated clean offline unpack, pristine SHA256 audit, shipping isolation, v0.1.0->v0.1.1-rehearsal->rollback->recover slot continuity.",
}
(out / "rehearsal.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
print(json.dumps(report, indent=2))
