# CI gate diagnosis and local branch hygiene

Procedures for the developer side of the pipeline: working out why a gate failed and who owns it, naming commands so it is clear what is safe to run locally, and finishing or isolating branches without losing work.

## 1. Diagnosing a failed CI gate

1. **Read from the first error.** Open the failing job log and find the first error or failed assertion, not the last line; later errors are often consequences. Note the step, command, exit code and the exact message.
2. **Classify** the failure before acting:
   | Class | Typical signs | Owner |
   |---|---|---|
   | Bug in this change | fails deterministically on the change, passes on the base | change author |
   | Flaky test | same commit passes and fails across runs; timing, ordering, concurrency, shared state, network or randomness involved | test owner |
   | Environment | runner image, dependency mirror, quota, credentials or external service unavailable; unrelated jobs fail the same way | platform or service owner |
   | Pipeline | pipeline definition, cache key, artefact passing or permissions wrong; fails before the code under test runs | pipeline owner |
3. **Prove ownership against the base.** Check whether the same job fails on the target branch's latest run, or reproduce on a clean checkout of the base commit (a separate worktree keeps your changes untouched). Fails on base: not caused by this change - link the base failure. Passes on base, fails with the change: treat as caused by the change until shown otherwise.
4. **Choose exactly one action** and verify it: fix the code and rerun; quarantine the flaky test with an owner, issue and deadline (per the pipeline reference) and fix forward; raise an environment or pipeline incident with the evidence; or revert the change.
5. **Do not rerun blindly.** A rerun is acceptable only after classifying the failure as flaky or transient environment, and the rerun is recorded; a test that passes only on retry is still flaky and gets tracked.

Record in the pull request: first error, class, base comparison result, action taken and verification.

## 2. Command taxonomy: checks versus fixers versus CI lanes

**Should:** Name and document project commands so their effect is obvious:
| Kind | Effect | Naming examples | Safe to run locally by default |
|---|---|---|---|
| Check | reads only; exits non-zero on problems | `lint`, `format:check`, `typecheck`, `validate`, `test` | yes |
| Fixer | rewrites files in the working tree | `format`, `lint:fix`, `generate`, `update-snapshots` | only when the developer intends to change files |
| CI-owned lane | needs CI credentials, shared environments or long runtime; may publish or deploy | `release`, `deploy:*`, `publish`, `e2e:staging` | no; run in CI |

- Local validation guidance and agent instructions use check commands by default; fixers are run deliberately and their diff reviewed.
- CI runs the check form (for example `format:check`, not `format`) so the pipeline never silently repairs what it is meant to verify.
- Reports of validation name each command actually run and whether any CI-owned lane was not run locally.

## 3. Finishing a development branch

Decide the outcome explicitly:
| Outcome | When | Steps |
|---|---|---|
| Merge via pull request | default for shared repositories | push branch, open request, pass review and checks, merge by the project's strategy |
| Local merge | personal or local-only repositories where this is the agreed practice | update target, merge, run checks on the result, push |
| Preserve | work not ready or abandoned for now but possibly useful | push to a remote branch or create a tag or bundle; note its purpose |
| Discard | work confirmed unwanted | only after the safeguards below |

**Should:** Before any discard or cleanup:
- Inspect the state with `git status` including untracked files; list what `git clean` would remove with its dry-run option (`-n`) before running it for real, and remember that `-x` also removes ignored files such as local configuration.
- Check for unpushed commits (`git log <upstream>..HEAD`) and stashes.
- Preserve anything uncertain (commit to a backup branch, stash including untracked files, or copy out) before deleting.
- Delete the branch only after the merge is confirmed on the remote, using the non-forcing delete so unmerged work is refused.

## 4. Working in separate worktrees

Linked worktrees let several branches be checked out at once from one repository.
- **Check existing state first:** `git worktree list` shows existing worktrees, their branches and whether they are locked or prunable; a branch already checked out in another worktree cannot normally be checked out again. Check for submodules, which complicate moving and removing worktrees.
- **Keep worktree directories out of the project tree**, or ensure the directory is ignored so tools and commits do not pick it up.
- **Establish a clean baseline:** install dependencies and run the fast checks in the new worktree before changing anything, so later failures can be attributed to your changes.
- **Remove cleanly:** use `git worktree remove` (which refuses worktrees with modifications or untracked files unless forced); if a directory was deleted by hand, run `git worktree prune`.
- **Safe fallback:** if a worktree cannot be created (unsupported repository layout, branch already checked out, tooling that assumes one checkout), use a separate clone or work on a new branch in the main checkout after committing or stashing current work - never discard work to make room.
