# Follow-up study preregistration

The delivered release and paired scripted controls remain frozen. This is a new
study on the independently authored standalone games; no historical Godot repo
is needed or inferred. The publishing decision stays **revise / retain Godot**
until missing evidence is collected. Participant conditions cannot be changed
after any results are seen without marking a new block and retaining the old one.

## Publication benchmark (180 attempts)

- Use the frozen `scenarios/frozen-edits.tsv` cases, the existing
  `verification/tools/study.py` scorecard and exact seed `20261218`. 20 tests ×
  3 alternatives × 3 independently initiated attempts. The arm order takes the
  three cyclic rotations within every case (each arm starts first, second and
  third exactly once); case order is shuffled. Across the three positions and
  each case the test conditions are balanced; there is no within-case learner
  crossover because every attempt receives a new context. Fixed 900-second wall
  limit starts when the task is presented, not when editing begins, and includes
  outside verification, restarts, corrections and waiting. Preserve all slots.
- G is ordinary Godot authoring; G+ is an independent copy with optional common
  tools; R is the Rust developer workflow. Present the same intended outcome,
  empty operator history, equivalent non-answer starting save/assets, complete
  runnable project, normal controls and equivalent language/tool documentation
  quality. Use the same default rendering/audio, device, caps, inference settings,
  access/service tier, permissions and task wording. Authoring tool availability
  specific to one arm is the treatment, not an excuse to deny another its normal
  tools. Strict visual/interactive claims require the matching screen/audio arm.
- Directly marshal a curated revision per arm onto a scratch filesystem. Reject
  .git/history, private scoring files, build receipts, diagnostic traces, old
  prompts/responses, scripted working paths, sibling attempts, and world-readable
  private reference dirs. Keep evaluation packets/screens outside the operator
  sandbox, not merely in an obscure subfolder. CLI start is ephemeral (do not
  resume, fork, or attach the existing six contexts). Disallow tools that can
  access private study chat, network/internet, previous arms, state setters or
  the evaluator. Validate effective isolation with a harmless canary and run
  real expected positive/adverse cases before the first scored subject. The
  six implementation/review seats may not serve again in their existing contexts.
- An evaluator, not an agent, executes the submitted isolated edit on a fresh
  actual game, using normal inputs, pinning state/presentation capture and
  comparing held cases with an independently authored expectation. Diagnose
  post hoc with permitted instrumentation and record actual wrong answers as
  fail. Score blind discovery separately from instructed edits: no route,
  screenshots with answer overlays, location/phase hints, or author-state reads.
- Record launcher/model/effort attestation, provider and exact source/build,
  machine, seeds, I/O quality, per-arm start hash and capability manifest, neutral
  warmup procedure and release/version. Capture external monotonic seconds, tool
  calls, screen bytes, human interventions and runtime-reported cached input,
  uncached input and output. Do not mine private session history or derive token
  counts from output size, local tokenizers, counters inferred by the model, or
  account usage percentages. The per-turn usage event's input contains cached
  input; only input + output is total. Model configuration claims are not
  cryptographic worker attestation. Use a runtime usage facility with aggregate
  completion coverage including failures before comparative token conclusions.
- Use an explicit equal cumulative provider token ceiling once enforceable, in
  addition to the 900-second cap. Record the provided boundary, enforcement
  signal and any overshoot separately; no use of fallback model or paid API.
  If counters/identity/caps are unavailable or trial setup lacks intended
  features, mark not-run/unassessed/invalid-setup as applicable. Raw gaps stay
  null. Failure-capped results and success-only times are separate. Compute
  overall ratios only for 20 complete comparable task sets; treat uncertainty,
  release readiness, maintenance and device gates separately.

## Reduced launch pilot (not counted in the 180)

The first pilot, DE1, narrows the outcome to interaction range and no unintended
rule mutation. It uses the actual game in each arm and hidden gameplay checks
replayed through normal key events. The model is given only task and a finite
parameter document through a shell-free one-shot session. Neither task wording
nor manifest names the withheld designed routes. This does not test visual
prompt fidelity, diagnose UI interaction, offer a full editor, measure a
human, or prove a comparable G/G+/R migration benefit. In this narrow pilot no
assignment can count as one of the 180 full tasks. Choose DE4 only if DE1 fails
setup, not because of outcome. Do not substitute a successful scripted test for
an unavailable model.

Pilot budget: at most one neutral telemetry request; then at most one fresh
single-turn submission per arm, strictly serial, ≤120 seconds total wall per
request plus ≤120 seconds after it for external adjudication; no on-error model
retry, automatic fallback, internet research, agent delegation or paid API.
This pilot records actual provider-reported tokens if available; it does not
claim a hard total-token cap if the CLI cannot enforce a per-turn token budget.
For a full economic study, freeze an enforceable equal budget before launch.
An expected neutral usage-log test can be run independently from the pilot and
has no code or study outcome in its prompt. `telemetry.py` checks real event
identity and accounting, not text saying usage is known.

## Negative admission controls

Missing/wrong-shaped/doubled usage, resumed/shared context, external oracle
visibility, model/effort mismatch, invalid JSON or extra rule/field, out-of-range
or unchanged edit, wrong build, mismatched map, skipped key pulse, duplicate
valve progress, stale response, capped session and post-cap evidence cannot
be a pass. Observer confusion or setup failure is not an economic loss/win.
The manually scripted dry run proves the game or evaluator path only.
