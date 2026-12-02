---
name: lead-handoff
description: Outgoing EQOA lead's handoff to a fresh lead. Use when a lead shift ends (context near its limit, a spend limit, the owner's request) - writes the start brief, re-routes every running builder to the new lead, and leaves nothing pending unrecorded.
---

# Hand the lead role to a fresh lead

Hand off only at a clean break, ideally near 250k context, with nothing in flight that only you know about.
Run `date -u` before writing any time.

## 1. Settle what can be settled

- Every builder you are waiting on: note its agent id, branch, last SHA and what it owes you.
- The build slot: if you hold it or granted it, release it or name the holder in the brief.
- CI runs: for each pending run, record the branch, SHA and run link. "Pending" with no link is not allowed.
- Delete your own heartbeat. The new lead makes its own.

## 2. Write the start brief

Write `~/Paseo/briefs/eqoa-lead-start-<YYYY-MM-DD><letter>.md`. Follow the latest brief's shape, with these sections in this order:

1. **Header:** the date, time and model of the outgoing lead, and where the owner answers.
2. **Read first:** CLAUDE.md, FORK.md, Worker_Rules.md, your memory note (its LAST lines win), and the memories that matter now.
3. **Standing warnings:** copy the bold block from the previous brief and add any new ones.
4. **Your first steps:** heartbeat, memory note, and a two-line hello to the owner.
5. **State (confirm with git):** the local and pushed develop SHAs, the dev build the owner has, and open PRs with their branches and SHAs.
6. **Active lanes:** a table with these columns: agent id, profile, worktree, branch, SHA, CI status and link, waiting on.
7. **Parked branches (do not touch):** each branch, why it was parked, and the date. Messages about it queued before
   that date are stale: ignore them.
8. **Owner decisions this shift:** each one with its date, in the owner's words where they matter.
9. **Known flakes:** each by test name, with how often it has failed.
10. **Next work, in order:** at most five items, each with the first concrete action.
11. **Lessons of this shift:** what cost time and how to avoid it.

Leave out secrets, the disc path and anything a public file may not hold. The brief is local, but it gets copied.

## 3. Route everyone to the new lead

After the new lead's id is known (from the owner or the agent you start):
- Send each active builder one line: "Lead changed: report to <new id> from now on." Do this even if the builder is idle.
- Put the new lead's id at the end of your memory note.

## 4. Record

- Memory: add a closing status line to your `in-flight-...` note, and update its line in `MEMORY.md` to read "HANDED OFF to <id>, brief <path>".
- `~/Paseo/Agent_Experience_Log.md`: append an entry for the shift. Update `Agent_Review_For_User.md` if the owner has anything waiting on him. Append only; never overwrite either file.

## 5. Tell the owner

Two to four plain lines:
- what changed for him this shift, in a player's terms
- what waits on him
- who leads now
