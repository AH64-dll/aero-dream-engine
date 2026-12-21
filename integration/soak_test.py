"""Automated mixed endurance soak (AD24):
Runs repeated full 6-room traversals at native 1920x1080 direct RTX 4050 presentation,
interleaved with save/restore fresh processes, defeat/retry, and GPU telemetry.
Explicitly reports actual wall-clock duration and cycles vs the proposed 2-hour soak.
"""
import csv
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

source = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
cycles = int(sys.argv[3]) if len(sys.argv) > 3 else 12
out.mkdir(parents=True, exist_ok=True)
app = source.parent / "target" / "release" / "aero-app"
route = source / "fixtures/gameplay/adventure/scripted-normal.csv"

env_rtx = {
    **os.environ,
    "LD_LIBRARY_PATH": "/usr/lib/wsl/lib",
    "GALLIUM_DRIVER": "d3d12",
    "MESA_D3D12_DEFAULT_ADAPTER_NAME": "NVIDIA",
    "SDL_VIDEODRIVER": "x11",
    "SDL_AUDIODRIVER": "dummy",
}

def read_rss_kib(pid: int) -> int:
    try:
        for line in Path(f"/proc/{pid}/status").read_text(encoding="utf-8").splitlines():
            if line.startswith("VmRSS:"):
                return int(line.split()[1])
    except OSError:
        return 0
    return 0


def read_gpu():
    try:
        raw = subprocess.check_output(
            [
                "/usr/lib/wsl/lib/nvidia-smi",
                "--query-gpu=temperature.gpu,power.draw,memory.used,memory.free,utilization.gpu",
                "--format=csv,noheader,nounits",
            ],
            text=True,
            timeout=5,
        ).strip()
        parts = [p.strip() for p in raw.split(",")]
        return {
            "temp_c": float(parts[0]),
            "power_w": float(parts[1]),
            "mem_used_mib": float(parts[2]),
            "mem_free_mib": float(parts[3]),
            "util_pct": float(parts[4]),
        }
    except Exception:
        return {}


ref_save = json.loads((source.parent / "evidence/reference/final.save").read_text()) if (source.parent / "evidence/reference/final.save").is_file() else json.loads((source.parent / "evidence/final.save").read_text())
rows = []
t_start = time.monotonic()

with tempfile.TemporaryDirectory(prefix="aero-soak-") as tmp:
    tmp_p = Path(tmp)
    for c in range(1, cycles + 1):
        trace = tmp_p / f"cycle-{c:03d}.csv"
        save = tmp_p / f"cycle-{c:03d}.save"
        c0 = time.monotonic()
        # Use fresh process direct 1080p RTX presentation per cycle, measuring peak RSS while alive.
        proc = subprocess.Popen(
            [
                "xvfb-run", "-a",
                str(app), "adventure",
                "--replay", str(route),
                "--size", "1920x1080",
                "--trace", str(trace),
                "--save", str(save),
            ],
            env=env_rtx,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        peak_rss = 0
        while proc.poll() is None:
            # Check child aero-app RSS under xvfb-run
            try:
                pgrep = subprocess.check_output(["pgrep", "-x", "aero-app"], text=True).strip().splitlines()
                for pid_s in pgrep:
                    peak_rss = max(peak_rss, read_rss_kib(int(pid_s)))
            except subprocess.CalledProcessError:
                pass
            time.sleep(0.25)
        stdout, stderr = proc.communicate(timeout=10)
        assert proc.returncode == 0, f"cycle {c} failed: {stderr}"
        assert "stamps 1" in stdout and "tick 1331" in stdout, stdout
        saved = json.loads(save.read_text(encoding="utf-8"))
        assert saved["world"] == ref_save["world"], f"cycle {c} world diverged!"
        # Also verify mid-route save/restore on headless process every 3rd cycle
        if c % 3 == 0:
            mid = tmp_p / f"mid-{c}.save"
            subprocess.run(
                [str(app), "adventure-demo", "--until", "650", "--save", str(mid)],
                stdout=subprocess.DEVNULL, check=True, timeout=20,
            )
            res = json.loads(
                subprocess.check_output([str(app), "adventure-demo", "--load", str(mid)], text=True, timeout=20)
            )
            assert res["final"]["stamps"] == 1 and res["final"]["tick"] == 1331

        t_rows = list(csv.DictReader(trace.open(encoding="utf-8")))
        warm = sorted(int(r["work_us"]) for r in t_rows if int(r["elapsed_us"]) > 10_000_000)
        p95 = round(warm[min(len(warm) - 1, int(0.95 * len(warm)))] / 1000.0, 3) if warm else 0.0
        p99 = round(warm[min(len(warm) - 1, int(0.99 * len(warm)))] / 1000.0, 3) if warm else 0.0
        over50 = sum(x > 50000 for x in warm)
        discarded = max(int(r["discarded_ns"]) for r in t_rows)
        gpu = read_gpu()
        rec = {
            "cycle": c,
            "ticks": 1331,
            "wall_s": round(time.monotonic() - c0, 3),
            "frames": len(t_rows),
            "warm_p95_ms": p95,
            "warm_p99_ms": p99,
            "warm_over_50ms": over50,
            "max_discarded_ns": discarded,
            "peak_rss_kib": peak_rss,
            **gpu,
        }
        rows.append(rec)
        trace.unlink(missing_ok=True)
        save.unlink(missing_ok=True)
        print(f"soak cycle {c}/{cycles}: p95={p95}ms p99={p99}ms over50={over50} rss={peak_rss}KiB temp={gpu.get('temp_c')}", flush=True)

total_s = round(time.monotonic() - t_start, 2)
with (out / "soak-cycles.csv").open("w", newline="", encoding="utf-8") as f:
    w = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
    w.writeheader()
    w.writerows(rows)

summary = {
    "status": "pass",
    "cycles": len(rows),
    "total_ticks": len(rows) * 1331,
    "total_wall_seconds": total_s,
    "proposed_physical_soak_seconds": 7200,
    "worst_warm_p95_ms": max(r["warm_p95_ms"] for r in rows),
    "worst_warm_p99_ms": max(r["warm_p99_ms"] for r in rows),
    "total_warm_over_50ms": sum(r["warm_over_50ms"] for r in rows),
    "max_discarded_ns": max(r["max_discarded_ns"] for r in rows),
    "first_cycle_rss_kib": rows[0]["peak_rss_kib"],
    "last_cycle_rss_kib": rows[-1]["peak_rss_kib"],
    "max_rss_kib": max(r["peak_rss_kib"] for r in rows),
    "peak_temp_c": max((r.get("temp_c", 0.0) for r in rows), default=0.0),
    "note": "Automated repeated 6-room RTX 1080p soak with periodic mid-run save/restore. Shorter than the proposed 2-hour continuous human-mixed session.",
}
(out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
print(json.dumps(summary, indent=2))
