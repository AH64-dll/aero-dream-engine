# Local development protocol · v1

Run `python3 dev/fixtures/protocol_v1.py --fixture-role author --fixture-session author1 < dev/fixtures/demo.ndjson`. This is a private stdin/stdout **G0 fixture**, not a game. The fixed role flag belongs to the test launcher. Rust contract examples use a host-created Session and an explicitly named Sandbox; neither exposes sockets, commands for arbitrary code, paths or networking.

UTF-8 NDJSON. Maximum 2048 input bytes, 1536 output bytes, 256 cached requests per session, max 8 staged transactions. Unsupported version, overlapping JSON keys, nonfinite numbers, unknown fields and oversized frames fail closed. A framing error is drained to the newline before the next message. Session-bound request IDs: 1–48 ASCII letters, numbers, dash or underscore, redundant identical payloads replay the original receipt (canonical object-key order); a conflicting body never mutates state. Pre-envelope errors do not echo untrusted identifiers.

| Roles fixed at launch | Verbs |
|---|---|
| player | discover, observe, action |
| author | discover, inspect, stage, apply, capture, test, compare, rollback, promote |
| evaluator | discover, audit |

Try `{"protocol":1,"session":"author1","request":"q","op":"discover","topic":"fog","limit":1}`. Use topic sword for the attack field. Limit 1–4 and next_cursor only where truncated. Fog units are thousandths of the authored density, strike start in 60 Hz ticks. The fake performs primitive range checks, not the real cooker's whole-window validation. Player discovery exposes no field IDs, POIs, state setters, secret traces or route. An accepted action is intent only, never observed evidence of a jump or hit.

Source, active overlay, staged candidate and source promotion are distinct. Apply rechecks base. A different author cannot roll back another's transaction. Rollback increments the generation even when the previous values are restored. Missing capture/test evidence returns unassessed; no fake proof promotes a change. Release builds do not include the development fixture. Later real runtime and tools must be tested separately.

Run `python3 dev/tests/test_contract_fixture.py -v` and `cargo test --locked -p aero-dev`.

## Live path (distinct versioned envelope)
The real game host owns `GameIo` and selects `Access` and transport before accepting input. It links the development crate only in its author/test binary. Player connections get normal controls and camera pixels. The host supplies focus; a caller cannot force focus or pose. Sample NDJSON: `{"v":1,"id":1,"op":{"verb":"hold","key":"forward","down":true}}`, then `{"v":1,"id":2,"op":{"verb":"step","ticks":4,"pulse":null}}`, then `{"v":1,"id":3,"op":{"verb":"observe"}}`. No hidden pose/route/health is returned. A local author can bookmark a verified rendered frame, request a restored replay, inspect declared fields or request a typed revisioned edit. Feature-unavailable errors never assert successful proof.

Live requests are capped at 4 KiB of payload excluding LF or CRLF framing, 60 ticks/action group, 36,000 recorded input ticks, 1,024 IDs, and 4 MiB/session reply cache. An observation is the actual host-provided PNG, with a 256 KiB compressed preview cap. It cannot be satisfied by a stale tick or the spectator camera. A receipt reports bytes and whether the view is offscreen or presented. On retry reuse the same request ID; a replayed observe returns the previous camera evidence, not evidence of freshness at a later tick. On EOF the process-local input latch is discarded. Player control has no command to serve a file, run shell commands, evaluate code or attach to arbitrary targets.

MCP stdio negotiates 2025-06-18 (`initialize`, `notifications/initialized`, `tools/list`, `tools/call`, `ping`). Its single `aero_play` tool accepts exactly the same typed request and dispatch as CLI; it returns metadata separately from image content. References: [MCP lifecycle](https://modelcontextprotocol.io/specification/2025-06-18/basic/lifecycle), [tools](https://modelcontextprotocol.io/specification/2025-06-18/server/tools).

An already decoded `step` refused after a prefix reports `progress.accepted_ticks`, `progress.tick` and `progress.seq` as of that refusal. A pre-step refusal reports zero accepted ticks. This is an input receipt marked `intent_only`, never a claimed movement/hit, and retrying the same request ID reproduces the saved receipt without executing any more ticks. Untyped framing errors and budget refusal before admitting a request do not carry progress.
A transaction `compare` may report positive `pixel_effect` or `new_hit` only for the active transaction. A staged, reverted or replaced transaction cannot inherit the active revision's proof.

For the declared author key `lobby.valve`, `inspect` returns only ID and project-relative source/line, not a field dump. Player requests for it still return `forbidden`.
