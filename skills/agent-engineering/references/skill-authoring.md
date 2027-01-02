# Skill and instruction-file authoring

Load this reference when writing or changing an agent skill, a repository instruction file (such as `AGENTS.md` or a Copilot instructions file) or a failure-memory record. It turns the self-contained-skill practice in the main skill into a concrete authoring and testing method. Host support for fields and loading rules varies; confirm against the current Agent Skills specification and your host's documentation.

## 1. Frontmatter and triggering

- `name`: lowercase letters, digits and single hyphens, matching the skill's directory name.
- `description`: the only text most hosts load before activation, so it decides whether the skill triggers. State what the skill does and when to use it, in the third person, with the concrete keywords and task signals a user or agent would mention. Keep workflow detail out of it; a description that summarises the procedure invites the agent to follow the summary instead of loading the skill.
- Keep optional fields (licence, compatibility, pre-approved tools) accurate; pre-approved tools widen what runs without a prompt and need the same review as any permission grant.

## 2. Progressive disclosure and bundled resources

- Keep `SKILL.md` to the decisions and steps needed on most uses; move detail that only some tasks need into `references/`, executable helpers into `scripts/` and templates or data into `assets/`.
- Link every bundled file from `SKILL.md` with a one-line statement of when to load it, and keep references one level deep: a reference that sends the agent to a third file is rarely followed.
- Prefer a tested script over prose for deterministic, fragile operations (parsing, validation, format conversion). Scripts state their dependencies, fail with actionable messages and never need network or credentials they do not declare.
- Each file has one owner topic; do not duplicate the same rule in several files, where the copies drift apart.

## 3. Choose the guidance form by the failure it prevents

| Observed failure without guidance | Form that fixes it |
| --- | --- |
| Agent does not know a fact, limit or convention | A short statement of the fact with its scope |
| Agent skips or reorders steps | A numbered procedure or checklist |
| Agent produces the wrong shape of output | A template or a worked example |
| Agent makes a judgement call badly | A decision table with the criteria that matter |
| Agent violates a hard rule despite prose | An enforceable check (test, linter, validator, hook) that fails, with the prose as explanation |
| Agent over-applies a rule | A stated scope and a counter-example |

Write guidance only for failures actually observed or clearly foreseeable; each extra line costs context on every use.

## 4. Test before release

**Should:** Evaluate a new or changed skill against the same tasks run without it, and release it only if it improves results without regressions.

1. Collect a small set of realistic example prompts: several that should trigger the skill, several near misses that should not, and the failure cases that motivated it.
2. Run each prompt without the skill to establish a baseline, recording the failures observed.
3. Write the minimum guidance that addresses those failures (section 3).
4. Run each prompt several times with the skill, because single runs of a non-deterministic model are noisy; record trigger rate, task success against explicit checks, and any new failures.
5. Compare with the baseline on the same prompts and model. If there is no measurable uplift, do not ship the skill. Repeat with each model the skill is meant to support.
6. Keep the prompts and checks as a regression set and rerun them when the skill, the host or the model changes.

## 5. Repository instruction files

An instruction file tells agents how to work in one repository. Keep it short and factual.

- **Sections to include** where relevant: project overview and layout; setup, build, test, lint and format commands; code style and conventions that tools do not already enforce; testing expectations; security notes (secrets handling, dangerous commands, protected paths); commit and pull-request conventions; where deeper documentation lives.
- **Verified commands.** **Should:** Run every command listed from a clean checkout before committing the file, and record the platform it was verified on. An instruction file with broken commands trains agents to ignore it.
- **Monorepo scoping.** Put a file at the root for repository-wide rules and a nested file in each package that differs. Most hosts apply the nearest file in the directory tree, so a nested file should restate or explicitly inherit the root rules it relies on rather than assume them.
- **No secrets or internal-only hostnames**, and no instructions that weaken host safety controls.
- **Update triggers.** Update the file in the same change that alters build or test commands, tool versions, directory layout, required checks or conventions. Review it when onboarding feedback or agent failures show it is wrong.
- **Drift checks.** Prefer automation to memory: a CI job that runs the documented commands, checks that referenced paths exist, and fails when a listed command or path disappears. Date the last manual review.

## 6. Failure-memory record

When an agent makes the same mistake more than once, record it so the fix is enforced rather than remembered.

| Field | Content |
| --- | --- |
| Failure | What the agent did, with one concrete example |
| Impact | What broke or what a human had to fix |
| Root cause | Missing fact, ambiguous instruction, missing tool, or rule not enforced |
| Preventing check | The test, linter rule, validator, hook or permission that now blocks it, with its location |
| Guidance change | The instruction or skill text changed, if any |
| Evidence | The run or change where the check caught a repeat, or the test proving it fails on the old behaviour |
| Review date | When to confirm the check still exists and still fires |

**Should:** Prefer an enforceable check over an added prose rule whenever the failure can be detected mechanically; use prose only for judgement the check cannot make, and remove prose that a check has made redundant.
