# Aero Dream · Rattle source and audit

This branch adds the [restored Rattle source](../rattle-port/) alongside the original Rust engine. The [six-agent improvement plan](Aero-Six-Agent-Plan.md) is a proposal. The code and measurements here describe the baseline before those proposed changes.

![Deep End calibration frame](work/png/deep-end.png)

## Downloads

- [Source archive](Aero-Engine-Fixed.zip) includes the compatibility workspace generator and audit script.
- [Full HTML report](Aero-Audit.html) includes the room captures and timing tables. Download and open locally.
- [Evidence archive](Aero-Evidence.zip) contains the [logs, traces and measurements](Evidence/).
- [Linux x86-64 compatibility binaries](Aero-Linux-compat.tar.gz) include the matching resources and local audit descriptor. Keep them separate from installed releases and saves.
- [SHA-256 checksums](SHA256SUMS) cover the downloadable artifacts and plan.

## Scope

The Rust compatibility build passed 78 activated cases and 11 registered tests. Seven of eleven 1080p workloads missed the frame budget on Mesa software rendering. The audit used Debian under WSL2, virtual X11 and dummy audio. Native Rattle compilation, formal proofs, physical hardware and Windows binaries remain outside that evidence.

The original handoff notes and historical records in the source tree predate the compatibility audit. The report generator in work/ expects this directory to be named outputs/ with work/ beside it in the original workspace.
