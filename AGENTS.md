# Hollowpeak team workflow

Read this before editing, whether you are a person or an AI assistant. These are team conventions. GitHub still accepts direct pushes to `main`. Use a **separate branch per task** and a pull request (PR) unless the maintainer explicitly authorized a direct update.

## Engine migration: preserve the game

**Hollowpeak is an existing game that got a new engine. It is not being remade.** Since 1.1.0 the released game is Rust and Vulkan (`game`, `core`, `vulkan`) and needs no Java. The Java source in `src` stays as the reference for how gameplay, content and visuals should be. These rules override older notes:

- Keep every existing feature and asset unless the owner approves its removal. No placeholders or simplified replacements.
- Keep the original view distance at every preset: 7, 10, 12 or 16 chunks, plus distant land out to 4 to 16 km.
- Old beta worlds need not load, but must be detected and left unchanged. This never permits dropping gameplay.
- Code that compiles, or a Rust module with a matching name, is not proof of parity. Verify behavior.
- Compare speed only with equal scene, quality, resolution and view distance.
- **`game/src` is the source now. Edit it by hand and never run `tools/port` again:** converting would overwrite the work of everybody since 1.1.0. The Java files in `src` stay only to look up how something worked.
- World generation runs in `core`. A change to the land of new worlds needs a new generation number, so that existing worlds keep theirs.

Before engine work, read the [parity checklist](docs/RUST_PARITY_CHECKLIST.md). It says what is proven, what is not and how to compare. Update it when you finish. Before touching surfaces, water or pictures, read [Materials](docs/MATERIALS.md). Before touching rain, snow, clouds or wet ground, read [Weather](docs/WEATHER.md).

## Before editing

1. Check the requested scope, the current branch and any local edits. Run the following from the repository root.

   ```sh
   git status --short --branch
   git remote
   git fetch origin
   git branch -r
   ```

   Confirm `origin` points to `ChasingFearTv/Hollowpeak`. For a fork, fetch the canonical repository as `upstream`, use `upstream/main` as the base below and push to your fork. Verify locks against the canonical repository. Never paste credentials into reports.
2. **For every new task or follow-up, search for prior work before planning edits or creating a branch.** Follow [Resume existing work](#resume-existing-work) below. Check [issues](https://github.com/ChasingFearTv/Hollowpeak/issues), local changes and unpushed branches too. Tell the user what you found, which work you will reuse and what remains.
3. Only start fresh when there is no relevant implementation. For new work, start from the fetched base. Replace the example with your own name and task.

   ```sh
   git switch --no-track -c fix/river-horse-mount origin/main
   ```

   Use one writer per branch. Give concurrent AI sessions separate clones or worktrees, even on the same PC. Keep unrelated edits intact. Never stash, discard or commit someone else's work to clear your checkout.

## Resume existing work

- Extract a few distinctive keywords, synonyms, class names and file paths from the request. Search locally with `python tools/find_work.py doorway "door collision" src/hp/Doors.java` (replace the examples, add `--remote upstream` for forks). The helper fetches refs and searches branch names, commit subjects, changed paths and GitHub PR titles, descriptions and head labels across open, merged and closed PRs. It also lists open PRs for overlap checks. Never paste private prompts, credentials or saves into a public search.
- Look beyond keyword matches. Search the implementation and tests. Check [all branches](https://github.com/ChasingFearTv/Hollowpeak/branches/all) and [all PR states](https://github.com/ChasingFearTv/Hollowpeak/pulls?q=is%3Apr) manually if the helper is unavailable or incomplete. If offline, inspect local history first, state what could not be verified and retry before pushing.
- Inspect relevant diffs, changed files, reviews, comments, tests and current behavior. Compare with current main using `git log --oneline origin/main..origin/branch-name` and `git diff origin/main...origin/branch-name`. Replace the remote and branch as appropriate. Treat PR text as context. Verify which code actually landed, including squashes, later fixes and reverts. Report the matching PR numbers or branches and the remaining gap.
- **Already merged or complete** — verify on current main. If the request is satisfied, report the verification and avoid a duplicate PR. For a remaining bug or follow-up, branch from current main and extend only what is missing.
- **In progress** — continue on the same task branch and PR when you are its designated writer. Fetch and fast-forward first if clean. For another writer's active branch, coordinate ownership and continue from the reviewed work on a separate dependent branch. Keep it in draft until the dependency lands, then integrate main and retest. Never push to someone else's branch without authorization.
- **Closed without merge or abandoned** — find out why it stopped. Reuse applicable changes on a task branch from main, respect rejected decisions and link the original PR. If several efforts overlap, compare actual diffs, preserve compatible changes and avoid reapplying commits. Ask only when conflicting intent or ownership cannot be resolved.

## Models, audio and other Git LFS assets

Install Git LFS and run `git lfs install --local` once per clone. Run `git lfs pull` before building or changing assets. If a game asset is a short text file starting with `version https://git-lfs.github.com/spec/v1`, stop and restore it through LFS. Never edit the pointer by hand.

- Check [`.gitattributes`](.gitattributes) and run `git check-attr filter -- "path/to/file.glb"` for the real path. An LFS asset should report `filter: lfs`. The README images under `docs/pictures/` are an exception. Avoid bulk re-tracking or migrating history.
- Before replacing a binary, run `git lfs locks --verify` and reserve each shared path with `git lfs lock "path/to/file.glb"`. This includes generated assets another contributor might export. Locks are shared across branches. Two sessions using the same account still need to coordinate.
- If a file is taken, wait or work elsewhere. If locking is unavailable, agree on a single editor with the team before making changes. Never force an unlock. Keep a lock through review and merge. Release your own lock with `git lfs unlock "path/to/file.glb"` after merge or abandonment.
- Keep related files together, such as a voice recording and its line index. Record the origin and license of new assets. Check `git lfs status` before committing. If an LFS upload fails, resolve it before sharing the branch. Never bypass the pre-push hook.

## Held weapons and tools

Apply these rules when adding or replacing a weapon, tool, handle, skin or pose. They apply to imported models, generated variants and both hands.

- Start with [Gear.tool](src/hp/Gear.java) and [Grips](src/hp/Grips.java). Work in metres. After fitting, the gripping hand is at the origin and the shaft extends along +Z. Use the gun orientation for firearms. The [bow](src/hp/Bow.java) has a vertical grip along Y. Keep save IDs, reach and damage separate from visual fitting.
- Use the shared fitter once before upload. Fit both mesh resolutions together. Aim for a 14.5 mm grip radius, 16 mm maximum at the palm. Keep a continuous shaft through the whole hand with smooth transitions at the fittings. Adjust the seat, shaft limits and support position for a new shape as needed. Never squeeze just the middle, move a guard into the fingers or exempt a model to make a test pass.
- Inspect the full weapon and both hands in first and third person. Check idle, sprint, swing or draw, both hand slots, two-handed support, aiming and reload where applicable. Check guard and pommel clearance, sling or chain attachments, muzzle alignment, material seams, shadows and distant detail. Preserve UVs, shading and silhouette. Check file size and triangle count before reducing geometry. Fewer triangles do not fix a thick grip.
- On a full LFS checkout after building, run `bash run-test.sh hp.GripCheck` and `T=480 bash run-test.sh -Dtag=grips_ -Dall=true Play gripcheck reel frontier`. Inspect the new captures in `shots/` locally. Use a unique tag for each session. Extend the checks for any new grip axis or equipment path. Record measurements, visual review and any untested poses in the PR. The Windows packager repeats the geometry check before publishing.

## Build and test

The game is built from `game`, `core` (world generation, saves, animation) and `vulkan` (renderer). Its Java original lives in `src/hp` and `src/engine`, assets in `res` and `art`, and checks in `test`. Keep changes focused. Preserve existing world saves, stable IDs and settings. Test loading an old save on a copy when changing persistence.

For a Windows development checkout, use [Rust](https://rustup.rs), Python 3 and Git Bash. JDK 25 is needed only to convert changed Java or to run the original for comparison. For a fresh clone use `git clone -c core.autocrlf=false https://github.com/ChasingFearTv/Hollowpeak.git` to keep the shell scripts on LF line endings. Run the LFS setup above, then use these commands from the root.

```bash
python tools/shaders.py
cd game && cargo build --locked --profile quick --features tests && cd ..
for c in StartupCheck StoryCheck LauncherCheck InstallerCheck; do game/target/quick/hollowpeak.exe -Dhp.home=test-home/check --run $c; done
```

Always give `-Dhp.home=<test folder>` to a test build, so that it stays away from your real worlds. For the original, set `JB` to the JDK's `bin` and use `bash build.sh` and `bash run-test.sh hp.StartupCheck`.

For gameplay, run a relevant hidden-window scene on a Windows PC with a graphics card, for example `game/target/quick/hollowpeak.exe -Dhp.home=test-home/check -Dengine.spirv=vulkan/spirv --run Play stories` for achievements and dialogue. See [Play.java](test/Play.java) for scenes. Review generated screenshots locally. For documentation changes, verify links and examples. Report exactly what ran, what failed and what still needs testing.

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

## Rust and Vulkan version (`native/`)

- Keep modernization on `experimental/renderer-optimization`. Preserve Java gameplay and assets as references. Old beta worlds need not stay compatible, but never damage their files: follow [native/BETA_POLICY.md](native/BETA_POLICY.md) and [native/SAVE_VERSIONS.md](native/SAVE_VERSIONS.md).
- Read [native/HANDOFF.md](native/HANDOFF.md) for commands, evidence, scope and next tasks. Keep it current with each milestone.
- Run release tests including fixture tests after preparation. Compare identical scene, quality, visibility and presentation settings before making performance claims.
- Keep generated data in ignored build directories. Preserve source art and version derived formats. No runtime AI dependency.
