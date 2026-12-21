"""Measure all four warm edit latency categories (AD04 / AD20):
1. Data/material/fog edit -> verified visible PNG (aero-author, RTX 4050 with software fallback, budget p95 <= 250 ms)
2. Rule edit -> verified behavior/event (aero-lab, budget p95 <= 1000 ms)
3. Small native edit -> recompile, checkpoint restore, 192-case check (native_rebuild.py, budget p95 <= 3000 ms)
4. Project/checkpoint restart -> verified scene (aero-lab --project, budget p95 <= 5000 ms)
"""
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

root = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
target = root.parent / "target" / "release"
author_bin = target / "aero-author"
lab_bin = target / "aero-lab"
app_bin = target / "aero-app"


def stats(values):
    cold = values[0]
    warm = sorted(values[1:])
    n = len(warm)
    return {
        "cold_ms": round(cold, 3),
        "count": n,
        "p50_ms": round(warm[n // 2 - (1 if n % 2 == 0 else 0)], 3),
        "p95_ms": round(warm[min(n - 1, int(0.95 * n))], 3),
        "p99_ms": round(warm[min(n - 1, int(0.99 * n))], 3),
        "max_ms": round(warm[-1], 3),
    }


def summarize_phases(phase_log: Path):
    by_stage = {}
    for line in phase_log.read_text(encoding="utf-8", errors="replace").splitlines():
        if not line.startswith("{"):
            continue
        obj = json.loads(line)
        op = obj.get("operation", "unknown")
        timings = obj.get("timings_us", {})
        if not isinstance(timings, dict):
            continue
        for k, v in timings.items():
            if isinstance(v, (int, float)) and not isinstance(v, bool):
                by_stage.setdefault(f"{op}.{k}", []).append(float(v))
    out_phases = {}
    for key, vals in sorted(by_stage.items()):
        if len(vals) > 1:
            warm = sorted(vals[1:])
        else:
            warm = sorted(vals)
        n = len(warm)
        out_phases[key] = {
            "count": n,
            "p50_us": round(warm[n // 2 - (1 if n % 2 == 0 else 0)], 1),
            "p95_us": round(warm[min(n - 1, int(0.95 * n))], 1),
        }
    return out_phases


def try_fog(use_rtx: bool):
    env = dict(os.environ)
    env["AERO_EDIT_PHASES"] = "1"
    if use_rtx:
        env.update(
            {
                "LD_LIBRARY_PATH": "/usr/lib/wsl/lib",
                "GALLIUM_DRIVER": "d3d12",
                "MESA_D3D12_DEFAULT_ADAPTER_NAME": "NVIDIA",
                "EGL_PLATFORM": "x11",
            }
        )
        cmd = ["xvfb-run", "-a", str(author_bin), "author", "cli"]
    else:
        env.update({"EGL_PLATFORM": "surfaceless", "LIBGL_ALWAYS_SOFTWARE": "1"})
        cmd = [str(author_bin), "author", "cli"]

    phase_log = out / ("fog-phases-rtx.ndjson" if use_rtx else "fog-phases-sw.ndjson")
    totals = []
    req_id = 0
    driver = "unknown"
    with phase_log.open("w", encoding="utf-8") as stderr_f, subprocess.Popen(
        cmd,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=stderr_f,
        env=env,
    ) as proc:
        def ask(verb, **values):
            nonlocal req_id
            req_id += 1
            msg = {"v": 1, "id": req_id, "op": {"verb": verb, **values}}
            proc.stdin.write((json.dumps(msg) + "\n").encode())
            proc.stdin.flush()
            raw = proc.stdout.readline(500000)
            if not raw:
                raise RuntimeError("author closed stdout early")
            r = json.loads(raw)
            assert r["id"] == req_id and r["status"] == "ok", (msg, r)
            return r["result"]

        gen = 1
        for i in range(101):
            fog = 70 if i % 2 == 0 else 40
            t0 = time.perf_counter_ns()
            st = ask("edit", change={"verb": "stage", "base": gen, "fog_milli": fog})
            ask("edit", change={"verb": "apply", "base": gen, "transaction": st["transaction"]})
            gen += 1
            obs = ask("observe")
            assert obs["proof"] == "completed-frame" and int(obs["generation"]) == gen
            if i == 0:
                driver = obs.get("renderer", obs.get("driver", "unknown"))
            totals.append((time.perf_counter_ns() - t0) / 1e6)
        proc.stdin.close()
        assert proc.wait(timeout=15) == 0

    csv_path = out / ("fog-samples-rtx.csv" if use_rtx else "fog-samples-sw.csv")
    with csv_path.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["sample", "total_ms"])
        for i, ms in enumerate(totals):
            w.writerow([i, round(ms, 4)])
    s = stats(totals)
    s["budget_p95_ms"] = 250.0
    s["pass"] = s["p95_ms"] <= 250.0
    s["backend"] = "rtx4050-d3d12" if use_rtx else "llvmpipe-software"
    s["renderer"] = driver
    s["phases_us"] = summarize_phases(phase_log)
    return s


def measure_fog():
    try:
        return try_fog(True)
    except Exception as exc:
        print(f"RTX fog profile failed ({exc}); falling back to software", file=sys.stderr)
        res = try_fog(False)
        res["rtx_fallback_reason"] = str(exc)
        return res


def measure_lab():
    lab_dir = out / "lab-timing"
    if lab_dir.exists():
        raise RuntimeError(f"{lab_dir} already exists; use a fresh output directory")
    subprocess.run(
        [sys.executable, "-B", str(root / "integration/profile_lab.py"), str(lab_bin), str(lab_dir)],
        cwd=root,
        check=True,
    )
    raw = json.loads((lab_dir / "summary.json").read_text(encoding="utf-8"))
    rule = dict(raw["rule-to-event"], budget_p95_ms=1000.0)
    rule["pass"] = rule["p95_ms"] <= 1000.0
    place = dict(raw["placement-to-scene"], budget_p95_ms=1000.0)
    place["pass"] = place["p95_ms"] <= 1000.0
    restart = dict(raw["project-restart"], budget_p95_ms=5000.0)
    restart["pass"] = restart["p95_ms"] <= 5000.0
    return rule, place, restart


def measure_native():
    nat_dir = out / "native-timing"
    nat_dir.mkdir(parents=True, exist_ok=True)
    env = {
        **os.environ,
        "CARGO_TARGET_DIR": str(root.parent / "target"),
        "PATH": "/mnt/e/home/amrhares/.rustup/toolchains/1.93.0-x86_64-unknown-linux-gnu/bin:/usr/bin:/bin",
    }
    subprocess.run(
        [
            sys.executable,
            "-B",
            str(root / "dev/worker-fixture/native_rebuild.py"),
            str(app_bin),
            "--out",
            str(nat_dir),
            "--n",
            "100",
        ],
        cwd=root,
        env=env,
        check=True,
    )
    raw = json.loads((nat_dir / "rebuild-summary.json").read_text(encoding="utf-8"))
    out_map = {}
    for arm, data in raw["results"].items():
        out_map[arm] = {
            "count": data["n"],
            "p50_ms": round(data["p50_ms"], 3),
            "p95_ms": round(data["p95_ms"], 3),
            "budget_p95_ms": 3000.0,
            "pass": data["p95_ms"] <= 3000.0,
        }
    return out_map


def main():
    fog = measure_fog()
    rule, place, restart = measure_lab()
    native = measure_native()
    summary = {
        "data_fog_png": fog,
        "rule_to_event": rule,
        "placement_to_scene": place,
        "project_restart": restart,
        "native_rebuild_192": native,
    }
    (out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()
