# EQOA Enhanced

A native Rust client for EverQuest Online Adventures: Frontiers, forked from the vanilla client
(`origin`, github.com/DabDavis/eqoa-rust-client-vanilla) and published as LoopRook/eqoa-enhanced
(`looprook`). Vanilla keeps the game as it was; this fork adds to it: modding (native Lua addons
that run unchanged FrontiersForge packages), the native maps and guidance, and quality-of-life
features. Additions are this fork's purpose. Each one is the owner's call: propose it, then build
it once approved.

Two goals shape every change. **Modular**: syncing upstream stays cheap, so fork code lives in
fork-owned files and upstream's files carry only hook calls. **Moddable**: other people build mods
on this client, so the addon API is a stable, documented contract (its capabilities, its versions,
and visible diagnostics for what is unsupported) rather than an accident of the implementation.
`eqoa/1` is additive only: a supported name, field or meaning never changes or disappears; a breaking change
is `eqoa/2`. The frozen record is two files: `docs/modding/eqoa-1-frozen.json` (the names the shared host registers) and `docs/modding-enhanced/eqoa-1-frozen-enhanced.json` (the fork's own); `eqoa1_frozen_surface_only_grows` and its fork twin check names and status.

The owner does not write code. Agents implement; the owner plays the build and decides acceptance.
Report results in a player's terms, with what was tested and what was not.

## Starting a session

1. Read `FORK.md`. It is the source of truth for scope, file ownership and merge policy.
2. Read the current handoff for the work at hand. Handoffs live in `docs/` on the branch that holds
   the work (Forge/addons: `docs/FORGE-COMPATIBILITY-HANDOFF.md`). `docs/backlog.md` holds deferred
   requests. Direction and the order of work (owner, 2026-11-09): `docs/plans/EQOA-MOD-API-PLAN.md`.
   The fork is heading for "upstream plus mods": neutral hooks are offered upstream, the fork's own
   features move into mods, and each round runs in the order that plan gives (2.5, 3, 3u, 4 to 7).
3. Read `%USERPROFILE%\Paseo\Agent_Learning_Instructions.md` and the experience log beside it. Add an
   entry there after each meaningful task, and update the existing entry when the owner's test
   results arrive.
4. Check `git status`, the branch, and `git worktree list` before touching anything.

## Multi-agent rules

### Shared build slot

Only one agent may run cargo (check/build/test/clippy) at a time. Before any cargo command, confirm
the lead has granted you the build slot. Release it immediately when you finish, and tell the lead
you released it. `python tools/preflight.py --fast` needs no slot. The guard hook
(`.claude/hooks/eqoa_guard.py`) blocks a direct cargo command while another process holds
`~/Paseo/cargo-build.lock`, and runs `preflight --fast` before every `git commit` (it blocks a
failing commit; `EQOA_PREFLIGHT_SKIP=<reason>` in the command is for a commit the lead says must land
red, and the report says so). The hook binds Claude agents only; other providers' workers follow
`Worker_Rules.md`.

### Scope discipline

- If asked for a report, diagnosis or read-only work, do not write code changes.
- If a branch is parked, ignore queued messages about that branch that predate the park. Confirm
  with the lead before resuming.
- If an upstream PR cut needs a behaviour change, stop and ask before making it. Neutral cuts only.
- If an API addition is not in the brief, stop and ask the lead. Small additive `eqoa/1` names that
  an approved feature needs are the lead's call (owner, 2026-11-27); anything else needs the
  owner's approval first.

### Runtime bugs: evidence before code reading

For a bug the owner saw in play, first list what would tell a code regression from a character or
session state (does a relog fix it? another character? the build before?). Ask for those log lines or
that check, or reproduce it with a scripted scene, before tracing code. Each hypothesis cites file:line.

### Skills

`/deliver` is the builder's checklist from finished code to a reported, CI-green SHA. `/lead-handoff`
is the outgoing lead's brief and re-routing of every builder to the new lead.

## Branches and worktrees

| Branch | Role | Who moves it |
|---|---|---|
| `master` | Upstream mirror: fast-forward to `origin/master` only. This is the sync branch. | Sync only |
| `enhanced` | **Stable.** What players run. Release tags `vX.Y.Z` are cut here. GitHub's default branch. | Release merges from `develop`, hotfixes |
| `develop` | **Development.** Integration of finished, tested features; previews are built from here. | Merges of feature branches |
| feature branches | One per piece of work (`forge-compatibility`, `fix/...`, `feat/...`), branched from `develop`. | The agent doing that work |

- A **worktree** is a separate folder with its own branch checked out, sharing one repository. Give
  each concurrent agent its own Paseo worktree (`create_workspace`, isolation `worktree`) so agents
  never edit the same folder. The main checkout (`<repo>`)
  stays on `develop`.
- A feature merges into `develop` after its tests pass, the footprint check passes and an independent
  review is done. `develop` merges into `enhanced` only for a release the owner approved, after the
  owner's live test.
- Upstream sync: run `python tools/sync_upstream.py` (procedure: `docs/UPSTREAM-SYNC.md`). It makes
  `sync/<date>` from `develop`, merges `origin/master`, resolves the routine conflicts, tests, and
  stops for anything that needs judgment; then review and merge into `develop`. A CLAUDE.md conflict always resolves to this
  file automatically (`.gitattributes` `merge=ours`; each clone needs `git config merge.ours.driver
  true` once). Refresh `docs/upstream/CLAUDE.md` from the new upstream, read upstream's diff for rules
  worth adopting here, and move `reviewed_base` in `docs/fork-footprint.json` deliberately.
- Hotfix: branch from `enhanced`, release, then merge `enhanced` back into `develop`.
- Commit as LoopRook (the repo-local git config). Pushing to `looprook`, tagging and merging into
  `enhanced` need the owner's go-ahead each time. Nothing of the fork goes to `origin` or `master`.

## Agents (Paseo)

Claude leads and spends its allowance on decisions, integration and review; bounded work goes to
workers. Read `list_profiles` and pick by each profile's notes. Defaults:

- Scouting (read-only): Scout-Free (DeepSeek free), then Scout-Backup (GLM).
- Implementation: Worker-Deepseek (free) or Worker-DeepSeek-Go for scoped fixes; Worker-Build (Kimi)
  for multi-file features; Worker-Second (MiniMax) for an alternate approach or a second lane.
- Hard bugs: Worker-Debug (GLM high). Review: Review-Codex when Codex has quota, otherwise MiniMax
  or GLM, never the same model that wrote the change.
- Antigravity (Gemini) runs with no permission prompts. Give it its own worktree and a feature
  branch, tell it to commit only there (no push, merge, tag, or other folders), and review its diff
  before anything merges.

One cargo build at a time across all agents: builds are slow and share the CPU. All agents share ONE `CARGO_TARGET_DIR`, `%USERPROFILE%/Paseo/targets/shared` (the builds are serial
behind the lock anyway, so one cache serves every branch; separate folders cost about 10-15 GB each and
filled the owner's SSD on 2026-11-09). Never create a per-worktree or per-task target folder. Before you
finish, delete any `target` folder you made inside a worktree, and the lead deletes a retired worktree's
folder when its branch merges.

Full gate runs: when the PC's build slot is busy, run them on GitHub's runners with `python tools/ci_gates.py push <branch>`
then `status <branch>` (and `cleanup <branch>` after); disc, GPU and release-build checks stay local (docs/DEV-TOOLS.md §5).

## Engineering rules kept from upstream

Upstream's full instructions are preserved verbatim in `docs/upstream/CLAUDE.md`. Read the matching
section there before changing a ported system (anything under `crates/vi`, `ee`, `dnas`, `snd`,
`drdp`, the pregame, input, the renderer, the patcher, S2). These always apply:

- New fork code goes in fork-owned files (`crates/eqoa/src/fork_ext/`, `map/`, `questguide/`, ...);
  shared upstream files get a hook call within their budget. `python tools/check_fork_footprint.py
  --base <reviewed_base>` must PASS; a budget grows only with a reviewed reason. Deleting or
  rewriting upstream code in a shared file means the design is wrong: keep upstream's code and
  route around it with a hook. Put this in every worker's instructions.
- Game-logic floats and compares go through `ee::*`. `vi` structs stay `#[repr(C)]` in the EE layout.
- Port game behaviour from the decomp, line by line. The decomp and eqoa-port's oracle are not on
  this machine, so oracle tests skip here: say so in the report. The owner's Frontiers disc IS here:
  hard-link it as `run/eqoa.iso` in each checkout or worktree (git-ignored; no extra space) and set
  `EQOA_ISO` to it; its real path stays in the lead's local notes, never in the repository. Without
  it about 200 disc tests skip.
- What the game counts in frames steps on `frames.rs`'s 30 Hz clock, never once per frame drawn.
- Server worlds: keep the shared Disc/Sink composer streaming one zone at a time on native and browser; mirror composer changes to the server's Compose contract/CRC (see docs/upstream/CLAUDE.md).
- A lost graphics device is made again in place (`gpulost`, `viewer::recover`; a page's new device from `web::remake`); the main loop ends only through `give_up_gfx`/`web::give_up`, so never add an unconditional exit on `web::graphics_lost` to it (only the `fxview` preview stops on it). Unsupported WebGL2 lighting stays off through the renderer's guard. Hat D-pads combine mapped buttons, axes and raw hat codes; retain upstream's controller diagnostics and test paths.
- Android: platform inputs go through android::Event into App::finger/key_input;
  keep APK signing keys and their folder untracked. Enhanced currently publishes Windows only.
- Windows: the main thread links an 8 MB stack (`crates/eqoa/build.rs`); the program is a GUI
  subsystem binary.
- Tests: behaviour tests with a negative control (show the test fails without the fix). A test that
  logs SKIP and returns Ok proved nothing; count skips in the report.
- Never commit game data, disc images, decrypted modules, server patches, credentials, or anything
  under `run/` or `Testing Resources/`.

## Testing & CI

### Definition of done for builders

1. Run the relevant tests locally before committing, and `python tools/preflight.py` (full with the
   slot, `--fast` without) before every runners' push.
2. Every new test needs a red control: show it fails without the fix.
3. Push the branch to the CI runners (`python tools/ci_gates.py push <branch>`).
4. Confirm the commit's own CI run is green before reporting done. Make sure you are watching the
   CI job for the correct commit SHA. (Small Lua-only fixes the lead marks as such skip worker CI.)
5. Rerun the full suite after any merge with develop.
6. Known flakes (the auction-line timing test, the macOS audio timing test, the 1 ms upstream timing
   test): note them in the report. Do not rerun them.

## Rust / CI pitfalls

### Generated files and cfg gotchas

- If you change doc strings, API names or function signatures, regenerate the generated files before
  committing; CI checks them. API: `eqoa.exe mod-api --format md --out docs/modding/SUPPORT-TABLE.md`,
  `--format json --out docs/modding/eqoa-1-surface.json`, then `python tools/eqoa1_freeze.py update`
  (docs/DEV-TOOLS.md). Bundled mods: `python tools/update_bundled_manifest.py`.
- Check all three builds (`cargo check` non-test, `--tests`, wasm32); a full preflight runs them.
- Never insert code between a `#[cfg(test)]` (or any attribute) and the item it applies to.
- New aliases and types need the wasm cfg gates that match their neighbours.
- Tests must not depend on path case (Linux CI is case-sensitive) and must not share global state
  across parallel threads.

## Tooling

### Shell editing

Prefer the Edit/Write tools over sed, heredocs or inline Python for code edits. When you need a
script, write it to a file first and do not embed backticks or nested quotes in one-liners. Use the
same temp directory from both bash and Python.

## Where upstream's rules give way to this fork

`docs/upstream/CLAUDE.md` is written for the vanilla client. For this fork:

- Scope: `FORK.md` and the owner's decisions replace the "Vanilla" rule.
- Identity: commits are LoopRook's.
- Releases: versioned tags on `enhanced` through `official-release.yml` (`docs/RELEASING.md`);
  upstream's `dev.yml`/`dev` release is not used.
- Notes: player notes go in `FORK-UPDATE-NOTES.md`; `UPDATE-NOTES.md` stays upstream's.
- Reports: F3/HUD and crash offers save locally through fork_ext/report_core.rs.
  No production upload path; historical transport tests use loopback fixtures only.

## Platform

Windows 11, PowerShell and Git Bash. Rust in `%USERPROFILE%/.cargo/bin`, Python at
`C:/Python314/python.exe`. Managed worktrees need `git -c safe.directory=*` per command; leave global
git config alone. The owner's disc: `$EQOA_ISO`.
