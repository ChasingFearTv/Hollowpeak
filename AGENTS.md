# Hollowpeak team workflow

Read this before editing, whether you are a person or an AI assistant. These are team conventions. GitHub still accepts direct pushes to `main`. Use a **separate branch per task** and a pull request (PR) unless the maintainer explicitly authorized a direct update.

## Before editing

1. Check the requested scope, the current branch and any local edits. Run the following from the repository root.

   ```sh
   git status --short --branch
   git remote
   git fetch origin
   git branch -r
   ```

   Confirm `origin` points to `ChasingFearTv/Hollowpeak`. For a fork, fetch the canonical repository as `upstream`, use `upstream/main` as the base below and push to your fork. Verify locks against the canonical repository. Never paste credentials into reports.
2. Check [open pull requests](https://github.com/ChasingFearTv/Hollowpeak/pulls) and [issues](https://github.com/ChasingFearTv/Hollowpeak/issues). Tell the team which files or systems you plan to touch. For overlapping work, agree on an owner or split the change first. AI assistants should give the user a short plan and flag overlaps before editing. If you cannot see the remote, say so.
3. For new work, start from the fetched base. Replace the example with your own name and task. For an existing task, resume its branch.

   ```sh
   git switch --no-track -c fix/river-horse-mount origin/main
   ```

   Use one writer per branch. Give concurrent AI sessions separate clones or worktrees, even on the same PC. Keep unrelated edits intact. Never stash, discard or commit someone else's work to clear your checkout.

## Models, audio and other Git LFS assets

Install Git LFS and run `git lfs install --local` once per clone. Run `git lfs pull` before building or changing assets. If a game asset is a short text file starting with `version https://git-lfs.github.com/spec/v1`, stop and restore it through LFS. Never edit the pointer by hand.

- Check [`.gitattributes`](.gitattributes) and run `git check-attr filter -- "path/to/file.glb"` for the real path. An LFS asset should report `filter: lfs`. The README images under `docs/pictures/` are an exception. Avoid bulk re-tracking or migrating history.
- Before replacing a binary, run `git lfs locks --verify` and reserve each shared path with `git lfs lock "path/to/file.glb"`. This includes generated assets another contributor might export. Locks are shared across branches. Two sessions using the same account still need to coordinate.
- If a file is taken, wait or work elsewhere. If locking is unavailable, agree on a single editor with the team before making changes. Never force an unlock. Keep a lock through review and merge. Release your own lock with `git lfs unlock "path/to/file.glb"` after merge or abandonment.
- Keep related files together, such as a voice recording and its line index. Record the origin and license of new assets. Check `git lfs status` before committing. If an LFS upload fails, resolve it before sharing the branch. Never bypass the pre-push hook.

## Build and test

Game code lives in `src/hp`, the engine in `src/engine`, assets in `res` and `art`, and checks in `test`. Keep changes focused. Preserve existing world saves, stable IDs and settings. Test loading an old save on a copy when changing persistence.

For a Windows development checkout, use JDK 25 and Git Bash. Set `JAVA_HOME` to the JDK directory. For a fresh clone use `git clone -c core.autocrlf=false https://github.com/ChasingFearTv/Hollowpeak.git` to keep the shell scripts on LF line endings. Run the LFS setup above, then use these commands from the root.

```bash
export JB="$(cygpath -u "$JAVA_HOME")/bin"
bash build.sh && bash run-test.sh hp.StartupCheck && bash run-test.sh hp.StoryCheck
```

For gameplay, run a relevant hidden-window scene on a Windows PC with OpenGL 4.6, for example `bash run-test.sh Play stories` for achievements and dialogue. See [Play.java](test/Play.java) for scenes. Review generated screenshots locally. For documentation changes, verify links and examples. Report exactly what ran, what failed and what still needs testing.

## Commit and share

1. Inspect `git status --short` and `git diff`. Stage explicit paths using `git add -- path/to/file`. Review `git diff --cached --stat`, `git diff --cached --check` and `git diff --cached`. Exclude unrelated screenshots, generated builds, ZIPs, saves, logs, credentials and local MCP settings. Commit one focused change at a time.
2. With a clean working tree, refresh the base before pushing. The two path lists show your changes and new changes on main since you branched.

   ```sh
   git fetch origin
   git diff --name-only origin/main...HEAD
   git diff --name-only HEAD...origin/main
   ```

   If the same files appear in both lists, review the overlap with the other editor. On your task branch run `git merge origin/main` if the base has advanced. Preserve both intended changes in text. For conflicting binaries, stop and agree on a source version or re-export together. Never blindly select one side. Use `git merge --abort` to return to the clean pre-merge state if needed. Retest the combined result.
3. Confirm `git branch --show-current` is your task branch. When authorized, run `git push -u origin HEAD` and open a PR targeting `main`. If a push is rejected, fetch and inspect the new commits with the branch owner. **Never force-push, rewrite shared history or push over another contributor.**
4. **A ready team PR can go live automatically.** Use a draft or the `hold` label until review and manual playtesting are complete. For changes to saves, the updater or GitHub workflows, review compatibility and permissions before marking ready. Forks require maintainer review and a manual merge.

## Finish the update

- When authorized to deliver a change, follow [Team checks and merge](.github/workflows/team.yml) through completion. It tests the merged tree on Windows. Eligible same-repository PRs by writers merge automatically after checks pass. It rechecks if main advances. Keep branches up to date and resolve conflicts locally if GitHub cannot form the test merge.
- If blocked, an active AI assistant should inspect the failing run, reproduce the problem, fix it on the task branch, retest and push the correction. For overlapping edits preserve both intents. Ask the maintainer only when intent, ownership or permissions are unclear. Never bypass tests, dismiss reviews, override a hold or guess at binary conflicts. Use the workflow's manual PR number input to recheck a transient failure. Actions retries transfers but does not write code fixes.
- [Publish Windows](.github/workflows/publish.yml) runs after a team merge or direct game change to main. Watch the run and verify that the public release contains the correct Windows ZIP and SHA-256. Documentation-only updates need no new build. If publishing fails, inspect the draft, correct the cause and rerun on main. Never overwrite a public build.
- Release your own asset locks after merge. Report tests, PR, release link if applicable, remaining locks and any blockers. Update a local installation only when requested or covered by the owner's standing instructions.
