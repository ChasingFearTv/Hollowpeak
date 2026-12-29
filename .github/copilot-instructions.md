Read and follow the [Hollowpeak team workflow](../AGENTS.md) before editing. Check existing work and open PRs, use a separate task branch, coordinate Git LFS locks and run relevant checks. Never force-push or overwrite another contributor's changes. Report the branch, tests and outstanding locks.

Ready team PRs can merge and publish automatically. Use drafts or the hold label for unfinished work. Follow checks, fix failures on the task branch and verify the release as described in [Finish the update](../AGENTS.md#finish-the-update).

For every task, follow the Resume existing work section in AGENTS.md first. Search branches and all PR states with `python tools/find_work.py doorway collision` (substitute task keywords), inspect relevant diffs, then continue from verified work. Report what is already done and what remains.
