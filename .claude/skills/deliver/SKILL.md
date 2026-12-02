---
name: deliver
description: Builder's delivery checklist for EQOA Enhanced. Use when a builder's change is written and about to be reported done - tests with red controls, generated files, a self-review, commit, CI runners for the exact SHA, and the report to the lead.
---

# Deliver a change

Run these in order. Each step's result goes into the report. A step you skipped is written as "not checked", never as passed.
`~/Paseo/Worker_Rules.md` and your brief win where they differ from this list.

## 1. Build slot

- `python tools/preflight.py --fast` needs no slot (no cargo, about 15 s). Run it as often as you like.
- Any cargo command (check, build, test, clippy) and a full `python tools/preflight.py` need the lead's build slot.
  Ask the lead for it, run, then tell the lead you have released it. The guard hook blocks cargo while another
  process holds `~/Paseo/cargo-build.lock`. If it does, wait; don't work around it.
- Before a local cargo run in the shared target dir, touch your sources (a full `preflight.py` does this for you).
  State in the report that your local results were built from touched sources.

## 2. Tests, each with a red control

For every new or changed behaviour test:
1. Run it with the fix and record a pass.
2. Undo only the fix (keep the test), run it again, and record the failure line.
3. Restore the fix, run it again, and record a pass.

A test that prints SKIP and returns Ok proved nothing: count the skips and list them in the report.

## 3. Generated files (only when what they record changed)

- API names, fields or doc strings changed: rebuild the client, then
  `eqoa.exe mod-api --format md --out docs/modding/SUPPORT-TABLE.md` and
  `eqoa.exe mod-api --format json --out docs/modding/eqoa-1-surface.json`, then `python tools/eqoa1_freeze.py update`.
- Bundled mod files changed: `python tools/update_bundled_manifest.py`, then confirm `--check` passes.
- Then check all three builds, which a full `python tools/preflight.py` runs with the slot: `cargo check` non-test,
  `--tests` and wasm32.

## 4. Self-review before the reviewer sees it

Spawn a subagent to review `git diff develop...HEAD` as a strict reviewer. Give it the diff, not your conclusions.
Have it look for:
- behaviour changes in upstream files or in a cut meant to be neutral
- shared-file edits that are not hook calls (the footprint budget)
- missing `cfg`/wasm gates beside their neighbours
- code inserted between an attribute and its item
- stale generated files
- tests with no red control, tests that depend on path case, and tests that share global state across threads
- fork names in host lines

It reports findings as HIGH, MEDIUM or LOW, each with file:line. Fix every HIGH before going on, and list the rest in the report.

## 5. Commit

Commit on your own branch only. The guard hook runs `preflight --fast` on each commit and blocks a failing one.
Fix what it names. Use `EQOA_PREFLIGHT_SKIP=<reason>` only when the lead has said a commit must land red, and say so in the report.

## 6. CI runners, for this exact commit

Skip this step only when the lead has marked the change as a small Lua-only fix.
1. Run `python tools/preflight.py` (full, with the slot), or `--fast` if the lead gave no slot, and say which.
2. Push with `python tools/ci_gates.py push <branch>` and record the SHA it pushed (`git rev-parse HEAD`).
3. Wait with `python tools/ci_gates.py status <branch>`. Confirm the run it reports is for that SHA; an older
   run on the same branch proves nothing.
4. On a failure, classify it as real, generated-file drift, or a known flake (name it). Fix real failures and drift,
   then go back to step 5. Note flakes; do not rerun to make them pass.
5. Once you have reported, run `python tools/ci_gates.py cleanup <branch>`.

"Done" means pushed to the runners and green for this SHA, or a lead-marked Lua-only fix with its local tests green.

## 7. Report (the Worker_Rules format)

Include:
- a summary in at most ten plain sentences
- the branch, commits and final SHA
- the CI run link with pass/fail per gate
- each check as its exact command and result
- red-control evidence for each new test
- the skip count
- flakes seen
- what was not checked

Send it to the lead that is current now. If your brief names a lead that has since handed off, ask before sending.
