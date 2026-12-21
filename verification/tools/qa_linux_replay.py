#!/usr/bin/env python3
"""Independent Linux player check; write only below a new caller-chosen evidence directory."""
from concurrent.futures import ThreadPoolExecutor
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

SPLITS = (114, 137, 266, 394, 527, 660, 793, 1125, 1250, 1280, 1330)
AREAS = ("deep-end", "dream-lab", "neighborhood", "lullaby", "arcade", "broken-sky")


def need(ok, message):
    if not ok:
        raise ValueError(message)


def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def data(p):
    return json.loads(p.read_text())


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("player", type=Path)
    ap.add_argument("source", type=Path, help="extracted or exact-pinned source containing review and fixtures")
    ap.add_argument("out", type=Path)
    ap.add_argument("--review", type=Path, help="optional exact nested review ZIP")
    ap.add_argument("--previous", type=Path, help="optional last release executable for cross-build save comparison")
    ap.add_argument("--strict-cli", action="store_true", help="require invalid requests to leave no output and all render declarations to match")
    a = ap.parse_args()
    app, source, out = (p.resolve() for p in (a.player, a.source, a.out))
    out.mkdir()
    env = dict(os.environ, LC_ALL="C", SDL_VIDEODRIVER="dummy", SDL_AUDIODRIVER="dummy",
               EGL_PLATFORM="surfaceless", LIBGL_ALWAYS_SOFTWARE="1", PYTHONDONTWRITEBYTECODE="1")
    rows = {}

    def run(name, *args, exe=app, expect=0, custom_env=None):
        r = subprocess.run([exe, *map(str, args)], cwd=out, env=custom_env or env,
                           capture_output=True, check=False, timeout=30)
        (out / f"{name}.stdout").write_bytes(r.stdout)
        (out / f"{name}.stderr").write_bytes(r.stderr)
        need(expect is None or r.returncode == expect,
             f"{name}: exit {r.returncode}, expected {expect}; {r.stderr.decode(errors='replace')}")
        return r

    def rehearse(name, *args):
        result = run(name, "adventure-demo", *args, "--out", out / name)
        d = json.loads(result.stdout)
        p = out / name
        need(d == data(p / "result.json"), f"{name}: mismatch of stdout/result")
        return d, data(p / "events.json")

    old_file = out / "old sentinel unchanged.stable"
    old_file.write_bytes(b"previous caller-owned data\n")
    old_hash = digest(old_file)
    final_save = out / "full normal stamp.json"
    entire, events = rehearse("entire", "--save", final_save, "--render")
    need(set(entire["areas"]) == set(AREAS) and entire["events"] == len(events) == 71
         and entire["final"]["tick"] == 1331 and entire["final"]["stamps"] == 1
         and entire["final"]["area"] == "broken-sky", "wrong whole-route outcome")
    frames = list((out / "entire").glob("*.ppm"))
    need({re.sub(r"^[0-9]+-", "", p.stem) for p in frames} == set(AREAS),
         "no actual frame in one of six ordinary-play areas")
    need(all(p.read_bytes().startswith(b"P6\n640 360\n255\n") for p in frames),
         "unexpected raw frame format")
    rows["native"] = {"areas": 6, "frames": len(frames), "events": len(events), "t": 1331, "stamp": 1}
    replay, e1 = rehearse("second", "--render")
    second = out / "second"
    need(replay == entire and e1 == events and
         all(digest(p) == digest(second / p.name) for p in frames), "cold native render/state mismatch")
    reduced, e2 = rehearse("reduced", "--render", "--reduced-motion")
    need(reduced["final"] == entire["final"] and e2 == events
         and any(digest(p) != digest(out / "reduced" / p.name) for p in frames),
         "reduced motion must keep authority with changed actual visuals")
    rows["determinism"] = {"same_input_same_frames": len(frames), "reduced_motion_state_and_events": "equal"}

    def split(tick):
        cp = out / f"checkpoint {tick:04}.json"
        suffix = out / f"resumed end {tick:04}.json"
        prefix, observed = rehearse(f"prefix-{tick}", "--until", tick, "--save", cp)
        source_hash = digest(cp)
        push, late = rehearse(f"suffix-{tick}", "--load", cp, "--save", suffix)
        need(prefix["final"]["tick"] == tick and observed == [e for e in events if e["tick"] <= tick],
             f"wrong ordinary prefix t{tick}")
        need(observed + late == events and push["final"] == entire["final"]
             and digest(suffix) == digest(final_save) and digest(cp) == source_hash,
             f"wrong ordinary restoration t{tick}")
        return [tick, len(observed), len(late)]

    with ThreadPoolExecutor(max_workers=3) as pool:
        rows["splits_prefix_suffix_events"] = list(pool.map(split, SPLITS))
    baseline_save = out / "checkpoint 0527.json"
    before = digest(baseline_save)
    run("existing-destination", "adventure-demo", "--until", 12, "--save", old_file, expect=2)
    need(digest(old_file) == old_hash, "existing save replaced")
    for name, transform in (
        ("bad-checksum-field", lambda s: {**s, "world_sha256": "0" * 64}),
        ("bad-authority-field", lambda s: {**s, "authority": "different-build"}),
        ("malformed-world-shape", lambda s: {**s, "world": "not a byte vector"}),
    ):
        bad = out / f"{name}.json"
        bad.write_text(json.dumps(transform(data(baseline_save))))
        before_bad = digest(bad)
        dest = out / f"{name}.destination"
        run(name, "adventure-demo", "--load", bad, "--until", 600, "--save", dest, expect=2)
        need(not dest.exists() and digest(bad) == before_bad, f"{name}: altered input or created save")
    need(digest(baseline_save) == before, "changed valid retained checkpoint")
    rows["save_refusals"] = 4

    bad_inputs = {
        "format-empty": b"tick,side,forward,turn,action\n",
        "format-duplicate-tick": b"tick,side,forward,turn,action\n1,0,0,0,-\n1,0,0,0,-\n",
        "format-skipped-tick": b"tick,side,forward,turn,action\n1,0,0,0,-\n3,0,0,0,-\n",
        "format-invalid-axis": b"tick,side,forward,turn,action\n1,2,0,0,-\n",
        "format-duplicate-edge": b"tick,side,forward,turn,action\n1,0,0,0,attack+attack\n",
        "format-unsupported-edge": b"tick,side,forward,turn,action\n1,0,0,0,go-left\n",
        "format-malformed-encoding": b"tick,side,forward,turn,action\n1,0,0,0,\xff\n",
        "format-100001-ticks": b"tick,side,forward,turn,action\n"
              + b"".join(f"{i},0,0,0,-\n".encode() for i in range(1, 100_002)),
        "format-oversize-input": b" " * 2_000_001,
    }
    side_effects = []
    for name, value in bad_inputs.items():
        p = out / (name + ".csv")
        p.write_bytes(value)
        d = out / (name + ".partial")
        dest = out / (name + ".destination")
        r = run(name, "adventure-demo", "--out", d, "--input", p, "--save", dest, expect=2)
        need(not dest.exists() and not r.stdout, f"{name}: returned success or published save")
        if d.exists():
            side_effects.append(name)
    valid_max = out / "limit valid.csv"
    valid_max.write_bytes(b"\r\n".join(
        bad_inputs["format-100001-ticks"].splitlines()[:-1]) + b"\r\n")
    max_play = run("valid-at-limit", "adventure-demo", "--input", valid_max,
                   "--until", 100000)
    md = json.loads(max_play.stdout)
    need(md["final"]["tick"] == 100000 and md["final"]["stamps"] == 0,
         "100000 neutral ticks or CRLF failed")
    rows["input_limits"] = {"rejected": len(bad_inputs), "accepted_exact_limit": 100000}

    base_tape = source / "fixtures/gameplay/adventure/scripted-normal.csv"
    header, *tape = base_tape.read_text().splitlines()
    inputs = [row.split(",", 1)[1] for row in tape]
    neutral, tap = "0,0,0,-", "0,0,0,interact"

    def altered_route(name, view):
        path = out / (name + ".csv")
        path.write_text(header + "\n"
                        + "".join(f"{i},{frame}\n" for i, frame in enumerate(view, 1)))
        d, e = rehearse(name, "--input", path)
        return d["final"], e

    def archive_steps(e, kind):
        return [[x["tick"], x["subject"]] for x in e if x["kind"] == kind]

    altered = {}
    for name, i, action, expected in (
        ("missing-green", 1179, neutral, []),
        ("missing-apricot", 1255, neutral, [[1179, "green"], [1227, "blue"]]),
        ("unfocused-apricot", 1255, "0,0,0,interact+unfocused", [[1179, "green"], [1227, "blue"]]),
        ("skip-exit", 1280, neutral, [[1179, "green"], [1227, "blue"], [1255, "apricot"]]),
    ):
        trial = inputs.copy()
        need(trial[i-1] == tap, f"{name}: changed scripted fixture")
        trial[i-1] = action
        f, e = altered_route(name, trial)
        legits = archive_steps(e, "beacon")
        need(legits == expected and not archive_steps(e, "stamp")
             and f["area"] == "arcade" and f["stamps"] == 0,
             f"{name}: bypassed ordinary arcade reward conditions")
        altered[name] = legits
    f, e = altered_route("repeat-green", inputs[:1179] + [tap, tap, tap] + inputs[1179:])
    need(archive_steps(e, "beacon") == [[1179, "green"], [1230, "blue"], [1258, "apricot"]]
         and archive_steps(e, "stamp") == [[1283, "arcade"]] and f["stamps"] == 1,
         "rapid repeats added a beacon/stamp or broke valid order")
    altered["repeat-green"] = archive_steps(e, "beacon")
    f, e = altered_route("timed-green-recovery",
                         inputs[:1179] + [neutral] * 239 + [tap] + inputs[1179:])
    need(archive_steps(e, "beacon") == [[1179, "green"], [1419, "green"], [1467, "blue"], [1495, "apricot"]]
         and archive_steps(e, "timeout") == [[1419, "arcade"]] and
         [x["kind"] for x in e if x["tick"] == 1419] == ["timeout", "beacon"]
         and archive_steps(e, "stamp") == [[1520, "arcade"]] and f["stamps"] == 1,
         "arcade did not correctly expire at exactly 240 ticks and recover with ordinary action")
    altered["timed-green-recovery"] = archive_steps(e, "beacon")
    f, e = altered_route("lookout-repeat", inputs + [tap, tap, tap])
    need(archive_steps(e, "stamp") == [[1280, "arcade"]] and f["stamps"] == 1
         and f["area"] == "broken-sky" and len(archive_steps(e, "lookout")) == 4,
         "repeated lookout duplicated a reward or left the final scene")
    altered["lookout-repeat"] = archive_steps(e, "lookout")
    rows["ordinary_arcade_adverses"] = altered

    for name, opts in (("until-too-late", ["--until", 1332]),
                       ("until-before-save", ["--load", baseline_save, "--until", 526]),
                       ("option-missing", ["--until"]),
                       ("option-duplicate", ["--until", 1, "--until", 2])):
        old_target = out / (name + ".partial")
        run(name, "adventure-demo", "--out", old_target, *opts, expect=None if name == "option-duplicate" else 2)
        if old_target.exists():
            side_effects.append(name)
    play_file = out / "rejected lobby recording.tsv"
    run("lobby-contradictory-recording", "play", "--record", play_file, "--replay",
        source / "scenarios/lobby-normal.tsv", expect=2)
    if play_file.exists():
        side_effects.append("lobby record+replay")

    equal = out / "render-no-step"
    r = run("render-no-step", "adventure-demo", "--load", baseline_save, "--until", 527,
            "--render", "--out", equal, expect=None)
    if r.returncode == 0 and bool(json.loads(r.stdout).get("rendered")) != bool(list(equal.glob("*.ppm"))):
        side_effects.append("rendered=true with no actual frames")
    if r.returncode != 0 and equal.exists():
        side_effects.append("render-no-step invalid left output")
    lobby_trace = out / "invalid lobby trace.tsv"
    lobby_frame = out / "invalid lobby capture.ppm"
    run("lobby-invalid-capture-range", "demo", "--ticks", 12, "--trace", lobby_trace,
        "--capture", lobby_frame, "--at", 13, expect=2)
    if lobby_trace.exists() or lobby_frame.exists():
        side_effects.append("lobby invalid capture range")
    shared_out = out / "same save and record"
    run("desktop-shared-save-record", "adventure", "--stop", 12, "--save", shared_out,
        "--record", shared_out, expect=2)
    if shared_out.exists():
        side_effects.append("same desktop save/record path")
    delayed_rec = out / "unexpected record despite unusable save"
    run("desktop-existing-save-and-fresh-record", "adventure", "--stop", 12, "--save",
        old_file, "--record", delayed_rec, expect=2)
    need(digest(old_file) == old_hash, "changed existing caller file")
    if delayed_rec.exists():
        side_effects.append("desktop existing save creates fresh record")
    no_display_rec = out / "unexpected record without display"
    run("desktop-no-display", "adventure", "--stop", 12, "--record", no_display_rec, expect=2,
        custom_env=dict(env, SDL_VIDEODRIVER="nonexistent-test"))
    if no_display_rec.exists():
        side_effects.append("desktop missing display creates fresh record")
    rows["cli_output_qualification"] = side_effects
    native = run("SDL-desktop", "adventure", "--stop", 12, "--reduced-motion")
    need(b"tick 12" in native.stdout and b"stamps 0" in native.stdout, "wrong SDL desktop control")
    muted = run("SDL-no-audio-device", "adventure", "--stop", 12, "--reduced-motion",
                custom_env=dict(env, SDL_AUDIODRIVER="nonexistent-test"))
    need(native.stdout == muted.stdout and b"Audio output unavailable" in muted.stderr
         and b"Audio output unavailable" not in native.stderr, "invalid audio did not degrade honestly")
    rows["desktop"] = "SDL dummy submit and missing-audio state parity (no physical signal claim)"

    if a.review:
        review = run("embedded-review-restore", source / "review/bundle.py", "restore", app,
                     a.review.resolve(), exe=Path(sys.executable))
        rd = json.loads(review.stdout)
        need(rd["restored_ticks"] == 40 and rd["annotated_tick"] == 66 and rd["human_approval"] is None,
             "wrong portable review")
        rows["review"] = rd
    if a.previous:
        prior = a.previous.resolve()
        prior_save = out / "previous package save.json"
        run("prior-save", "adventure-demo", "--until", 114, "--save", prior_save, exe=prior)
        before = digest(prior_save)
        passed = out / "compatibility acceptance.json"
        cross = run("cross-save", "adventure-demo", "--load", prior_save, "--until", 115,
                    "--save", passed, expect=None)
        old_accepts = run("previous-own-save", "adventure-demo", "--load", prior_save, "--until", 115,
                          exe=prior)
        need(digest(prior_save) == before and json.loads(old_accepts.stdout)["final"]["tick"] == 115,
             "valid previous package save not retained/replayable")
        if cross.returncode == 0:
            need(json.loads(cross.stdout)["final"] == json.loads(old_accepts.stdout)["final"]
                 and passed.exists(), "cross-save silently changes world")
            rows["cross_save"] = "accepted and final state matches previous same-save continuation"
        else:
            need(cross.returncode == 2 and b"incompatible adventure save" in cross.stderr
                 and not passed.exists(), "unexpected refused prior package save outcome")
            rows["cross_save"] = "explicitly refused, old executable/file still work"
    rows["player_sha256"] = digest(app)
    (out / "audit.json").write_text(json.dumps(rows, indent=2) + "\n")
    print(json.dumps(rows, indent=2))
    if a.strict_cli:
        need(not side_effects, f"unresolved CLI side effects or misleading claims: {side_effects}")


if __name__ == "__main__":
    main()
