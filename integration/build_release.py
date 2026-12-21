"""Build a clean offline Linux release directory + tarball verified by verify_linux_release.py."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import time
import zipfile

source = Path(sys.argv[1]).resolve()
out_root = Path(sys.argv[2]).resolve()
version = sys.argv[3] if len(sys.argv) > 3 else "0.1.0"
target_release = source.parent / "target" / "release"
pkg_name = f"aero-dream-v{version}-linux-x86_64"
pkg = out_root / pkg_name
if pkg.exists():
    shutil.rmtree(pkg)
pkg.mkdir(parents=True, exist_ok=True)


def sha256(p: Path) -> str:
    h = hashlib.sha256()
    with p.open("rb") as f:
        for blk in iter(lambda: f.read(1 << 20), b""):
            h.update(blk)
    return h.hexdigest()


commit = subprocess.check_output(
    ["git", "-c", f"safe.directory={source}", "rev-parse", "HEAD"], cwd=source, text=True
).strip()
rustc = subprocess.check_output(["rustc", "--version"], cwd=source, text=True).strip()

# Shipping binary (built WITHOUT developer feature)
player_src = target_release / "aero-app"
player_dst = pkg / "aero-dream"
shutil.copy2(player_src, player_dst)
player_dst.chmod(0o755)
player_sha = sha256(player_dst)

# Minimal required source files
for rel in [
    "Cargo.lock",
    ".cargo/config.toml",
    "fixtures/gameplay/adventure/scripted-normal.csv",
    "fixtures/gameplay/adventure/rooms.csv",
    "rules/adventure.v1.json",
]:
    dst = pkg / "source" / rel
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source / rel, dst)

# Embedded local review ZIP containing core docs and source license/metadata
review_dir = pkg / "review"
review_dir.mkdir(parents=True, exist_ok=True)
review_zip = review_dir / "aero-dream-review-bundle.zip"
with zipfile.ZipFile(review_zip, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    for rel in ["README.md", "tools/STUDIO.md", "Cargo.toml", "rust-toolchain.toml"]:
        p = source / rel
        if p.is_file():
            zi = zipfile.ZipInfo(rel, (2026, 12, 21, 0, 0, 0))
            zi.compress_type = zipfile.ZIP_DEFLATED
            zi.external_attr = 0o100644 << 16
            z.writestr(zi, p.read_bytes())

# Copy verifier verbatim
shutil.copy2(
    source / "verification/tools/verify_linux_release.py", pkg / "verify_release.py"
)

# Runtime dependencies manifest
ldd_out = subprocess.run(
    ["ldd", str(player_dst)], capture_output=True, text=True, check=False
)
(pkg / "DEPENDENCIES.txt").write_text(
    (ldd_out.stdout or "") + (ldd_out.stderr or ""), encoding="utf-8"
)

# Licenses manifest (MIT + aero-cook audit JSON)
cook_bin = target_release / "aero-cook"
audit_json = subprocess.check_output(
    [str(cook_bin), "audit", str(source / "fixtures/content/src/lobby.aero")],
    text=True,
)
audit = json.loads(audit_json)
lic_text = "\n".join(
    [
        "Aero Dream Engine — License Inventory",
        "=====================================",
        "",
        "Workspace license: MIT",
        f"Source commit: {commit}",
        f"Content manifest digest: {audit['manifest_digest']}",
        f"Audited content records: {audit['total_records']}",
        f"License counts: {json.dumps(audit['license_counts'], sort_keys=True)}",
        "",
        "Third-party Rust dependencies are locked offline in source/Cargo.lock.",
        "This package contains no developer authoring binary, no network listener,",
        "and no privileged control entry points.",
    ]
) + "\n"
(pkg / "LICENSES.txt").write_text(lic_text, encoding="utf-8")

# START-HERE.md
(pkg / "START-HERE.md").write_text(
    "\n".join(
        [
            f"# Aero Dream v{version} (Linux x86-64 offline package)",
            "",
            "## Quick start",
            "```sh",
            "mkdir -p saves/player1",
            "touch settings.json && echo '{}' > settings.json",
            "./aero-dream adventure --slot saves/player1 --preferences settings.json --size 1920x1080",
            "```",
            "",
            "## Controls",
            "- Move: WASD | Turn: Q / E | Interact / Save (paused): F",
            "- Jump / Glide: C | Dive: V | Dash: Left Shift | Slide: Left Ctrl",
            "- Tune: R | Swap character / Options (paused): Tab | Strike: J or Space",
            "- Retry: Enter | Pause: P | Quit & save: Esc",
            "- Gamepad: Left stick / D-pad, LB/RB turn, A jump/glide, B dash/retry, X strike, Y interact/save, Back swap/options, Start pause, LT interrupt, RT dive.",
            "",
            "## Verify package & rollback",
            "```sh",
            "python3 verify_release.py --pristine",
            "./aero-dream slot-history saves/player1",
            "./aero-dream adventure --slot saves/player1 --recover 1",
            "```",
            "Keep a backup of the previous release folder and player `saves/` directory before upgrading.",
            "To roll back, replace the package directory with the previous release and point `--slot` at the preserved save directory.",
            "",
        ]
    ),
    encoding="utf-8",
)

# RELEASE.json
release_meta = {
    "product": "aero-dream",
    "version": version,
    "source_commit": commit,
    "player_sha256": player_sha,
    "rustc": rustc,
    "build_features": "desktop (shipping; developer feature excluded)",
    "built_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
    "target": "x86_64-unknown-linux-gnu",
}
(pkg / "RELEASE.json").write_text(json.dumps(release_meta, indent=2) + "\n", encoding="utf-8")

# SHA256SUMS covering every file except itself
lines = []
for f in sorted(pkg.rglob("*")):
    if f.is_file():
        rel = f.relative_to(pkg).as_posix()
        lines.append(f"{sha256(f)}  {rel}")
(pkg / "SHA256SUMS").write_text("\n".join(lines) + "\n", encoding="utf-8")

# Create tarball
tar_path = out_root / f"{pkg_name}.tar.gz"
with tarfile.open(tar_path, "w:gz") as tf:
    tf.add(pkg, arcname=pkg_name)

print(
    json.dumps(
        {
            "package_dir": str(pkg),
            "tarball": str(tar_path),
            "tarball_sha256": sha256(tar_path),
            "tarball_bytes": tar_path.stat().st_size,
            "files": len(lines),
            **release_meta,
        },
        indent=2,
    )
)
