#!/usr/bin/env python3
"""Verify an unpacked Aero Dream Linux release and run its ordinary-input smoke.

When packaging, copy this file to the release root as verify_release.py.
User saves, notes and build outputs may exist after unpacking. Use --pristine
for an unopened release: absolutely every file except SHA256SUMS must be listed.
"""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import tempfile

DIGEST = re.compile(r"[0-9a-f]{64}")
COMMIT = re.compile(r"[0-9a-f]{40}")
AREAS = {"deep-end", "dream-lab", "neighborhood", "lullaby", "arcade", "broken-sky"}


class AuditError(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise AuditError(message)


def sha256(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def manifest_root(root, pristine):
    manifest = root / "SHA256SUMS"
    require(manifest.is_file() and not manifest.is_symlink(), "missing regular SHA256SUMS")
    tracked = set()
    for line_number, line in enumerate(manifest.read_text(encoding="utf-8").splitlines(), 1):
        digest, delimiter, name = line.partition("  ")
        require(delimiter and DIGEST.fullmatch(digest),
                f"bad SHA256SUMS record {line_number}")
        rel = PurePosixPath(name)
        require(rel.parts and not rel.is_absolute() and not rel.anchor and ".." not in rel.parts
                and "\\" not in name and rel.as_posix() == name and name not in tracked
                and name != "SHA256SUMS", f"unsafe or duplicate manifest record {line_number}: {name!r}")
        p = root
        for part in rel.parts:
            p = p / part
            require(not p.is_symlink(), f"unexpected symbolic link: {name}")
        require(p.is_file(), f"missing regular release file: {name}")
        require(sha256(p) == digest, f"checksum mismatch: {name}")
        tracked.add(name)
    required = {"aero-dream", "RELEASE.json", "START-HERE.md", "verify_release.py",
                "source/Cargo.lock", "source/.cargo/config.toml",
                "source/fixtures/gameplay/adventure/scripted-normal.csv"}
    require(required <= tracked, f"files missing from manifest: {sorted(required - tracked)}")
    require(any(n.startswith("review/") and n.endswith(".zip") for n in tracked),
            "no embedded local review ZIP in manifest")
    if pristine:
        actual = {p.relative_to(root).as_posix() for p in root.rglob("*")
                  if p.is_symlink() or not p.is_dir()}
        unknown = actual - tracked - {"SHA256SUMS"}
        require(not unknown, f"unlisted files in pristine folder: {sorted(unknown)[:12]}")
    return tracked


def run_smoke(root):
    player = root / "aero-dream"
    meta = json.loads((root / "RELEASE.json").read_text(encoding="utf-8"))
    require(isinstance(meta, dict), "invalid RELEASE.json shape")
    commit = meta.get("source_commit")
    native = meta.get("player_sha256")
    require(isinstance(commit, str) and COMMIT.fullmatch(commit), "bad source commit")
    require(isinstance(native, str) and DIGEST.fullmatch(native)
            and sha256(player) == native, "bad native player digest in RELEASE.json")

    def run(*args):
        return subprocess.run([player, *args], cwd=root, capture_output=True,
                              timeout=30, check=False)

    with tempfile.TemporaryDirectory(prefix="aero-release-audit-") as scratch:
        out = Path(scratch) / "ordinary"
        result = run("adventure-demo", "--out", out)
        require(result.returncode == 0, f"ordinary replay failed: {result.stderr.decode('utf-8', 'replace')}")
        data = json.loads(result.stdout)
        require(isinstance(data, dict) and data == json.loads((out / "result.json").read_text()),
                "native result differs from result file")
        end = data.get("final", {})
        events = json.loads((out / "events.json").read_text())
        require(set(data.get("areas", [])) == AREAS and type(data.get("events")) is int
                and data["events"] == len(events) == 71 and end.get("area") == "broken-sky"
                and type(end.get("tick")) is int and end["tick"] == 1331
                and type(end.get("stamps")) is int and end["stamps"] == 1,
                "wrong area, tick, event count, or final stamp")
        ordinals = [(e["tick"], e["ordinal"]) for e in events]
        require(ordinals == sorted(set(ordinals)), "trace order or duplicate event")
        require(sum(e["kind"] == "stamp" for e in events) == 1,
                "no unique stamp event in ordinary native trace")
        denied = run("author", "cli")
        require(denied.returncode == 2 and not denied.stdout
                and b"unknown player command" in denied.stderr,
                "shipping did not refuse author command normally")
        edits = run("adventure-demo", "--edits", Path(scratch) / "absent.json")
        require(edits.returncode == 2 and not edits.stdout
                and b"controlled edits require separate development build" in edits.stderr,
                "shipping did not refuse controlled edits normally")
    return {"source": commit, "native": native, "six_areas": True, "events": 71,
            "tick": 1331, "earned_stamp": 1, "author_disabled": True,
            "scope": "known ordinary-input smoke; not independent play, graphical or audio certification"}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--root", type=Path, default=Path(__file__).resolve().parent)
    ap.add_argument("--pristine", action="store_true",
                    help="reject any file not listed in the release manifest")
    args = ap.parse_args()
    root = args.root.resolve()
    try:
        tracked = manifest_root(root, args.pristine)
        result = run_smoke(root)
    except (OSError, ValueError, KeyError, TypeError, AttributeError, subprocess.SubprocessError) as exc:
        print(f"Release verification failed: {exc}", file=sys.stderr)
        return 1
    print(json.dumps({"verified_files": len(tracked), "pristine": args.pristine, **result}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
