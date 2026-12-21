#!/usr/bin/env python3
"""Admit only host-captured usage from one fresh Codex CLI turn, not worker claims."""
from __future__ import annotations
import argparse
import json
from pathlib import Path

SCHEMA = "codex-cli-jsonl/turn.completed"
MODEL = "gpt-6.2-astra"
EFFORT = "ultra"


def token_count(value: object, name: str) -> int:
    if type(value) is not int or value < 0:
        raise ValueError(f"invalid usage field: {name}")
    return value


def single_turn(events: list[dict]) -> dict:
    if any(not isinstance(x, dict) or not isinstance(x.get("type"), str) for x in events):
        raise ValueError("unrecognized JSONL event shape")
    by = lambda key: [i for i, x in enumerate(events) if x["type"] == key]
    if by("turn.failed") or by("error"):
        raise ValueError("runtime surfaced an error or failed turn; total usage not admitted")
    a, b, c = by("thread.started"), by("turn.started"), by("turn.completed")
    if any(len(v) != 1 for v in (a, b, c)) or not a[0] < b[0] < c[0]:
        raise ValueError("need one new thread, one started turn and one terminal completed turn")
    uid = events[a[0]].get("thread_id")
    if not isinstance(uid, str) or not uid.strip():
        raise ValueError("missing host thread receipt")
    use = events[c[0]].get("usage")
    if not isinstance(use, dict):
        raise ValueError("terminal usage missing")
    x, k, y = [token_count(use.get(n), n) for n in ("input_tokens", "cached_input_tokens", "output_tokens")]
    if k > x:
        raise ValueError("cached input is a subset of input, not additive")
    t = x + y
    if "total_tokens" in use and token_count(use["total_tokens"], "total_tokens") != t:
        raise ValueError("conflicting total counter")
    observed = [i for e in events[b[0] + 1:c[0]] if e.get("type") == "item.completed" for i in [e.get("item")] if isinstance(i, dict)]
    messages = [i for i in observed if i.get("type") == "agent_message"]
    if not messages or not isinstance(messages[-1].get("text"), str):
        raise ValueError("missing final response from live turn")
    return {
        "source": SCHEMA,
        "new_thread_id": uid,
        "cached_input": k,
        "uncached_input": x - k,
        "output_tokens": y,
        "tokens_total": t,
        "host_event_count": len(events),
        "runtime_items": [i.get("type") for i in observed],
        "host_usage_event": use,
        "candidate": messages[-1]["text"],
    }


def read_jsonl(path: Path) -> list[dict]:
    if path.stat().st_size > 16 * 1024**2:
        raise ValueError("raw CLI event log exceeds collector bound")
    return [json.loads(l) for l in path.read_text().splitlines() if l.strip()]


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("events", type=Path)
    a = p.parse_args()
    print(json.dumps(single_turn(read_jsonl(a.events)), indent=2))
