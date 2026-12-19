<p align="center">
  <img src="assets/e2-logo-512.png" alt="E2 logo" width="120" height="120">
</p>

# E2 — Engineering Excellence Framework

**Agent Skills that teach AI coding agents, and the people working with them, to scope a task, pick the right specialist guidance, choose the simplest sound approach and report only the checks they actually ran.**

E2 covers engineering and the work around it: product, marketing, sales, customer, finance, people, operations and governance. It works with GitHub Copilot, Claude Code, Codex and any agent that reads Agent Skills.

> Understand the task. Select the right disciplines. Coordinate specialists when it adds value. Choose the simplest sufficient approach. Verify the outcome honestly.

## What E2 asks of your agent

- Classify the task, then read `professional-foundations` first, and `engineering-foundations` too for engineering work.
- Use [`skills/SELECTION.md`](skills/SELECTION.md) to load every relevant specialist skill, without loading all of them.
- Recommend specialist agents only when independent workstreams justify them. The lead agent stays accountable for integration and the final report.
- Ask before destructive, costly, privileged or externally visible actions.
- Report only the tests, scans and reviews that actually ran, and say what could not be checked.

## Let your coding agent integrate it

Paste this into your coding agent (Copilot, Claude Code, Codex or similar) from the root of your project:

```text
Install the E2 Agent Skills from https://github.com/smuniharish/e2
(skills/professional-foundations, skills/engineering-foundations and any other
skills under skills/ that skills/SELECTION.md marks as relevant to this project)
into this project's agent skills directory, along with AGENT_OPERATING_PROTOCOL.md
and the matching instruction entry point from adapters/instructions/. Then follow
the E2 operating protocol and selected skills for all substantive work.
```

Prefer to script it:

```bash
git clone https://github.com/smuniharish/e2.git && cd e2
python scripts/export_skills.py --target copilot --repository /path/to/project \
  --skills professional-foundations engineering-foundations code-review --install-guidance
```

Use `--target copilot`, `claude-code` or `codex`. Each agent and version discovers skills differently, so confirm yours picks them up.

## What's inside

| | |
|---|---|
| **135 skills** | Engineering, product, marketing, sales, customer, finance, people, operations and governance, each with a workflow, decision guidance, core practices and acceptance checks |
| **20 playbooks** | End-to-end processes such as idea-to-launch, incident-to-restoration, lead-to-cash and procure-to-pay, with roles, gates and agent boundaries |
| **15 sector packs** | Industry overlays from software/SaaS and banking to healthcare, automotive and public sector |
| **Operating protocol** | How an agent classifies work, selects skills, delegates to specialists and reports truthfully |

## How the guidance was written

Every skill is written in E2's own words. It draws on recognised standards, published engineering practice and professional bodies of knowledge, but reproduces none of their text. The evidence behind each skill is recorded in [`evidence/`](evidence/) for anyone who wants to check it. Third-party names and standards remain their owners' property; see [`NOTICE`](NOTICE).

## How firm the rules are

E2 doesn't treat every rule the same. Each practice in a skill is labelled by how much evidence stands behind it, and the label tells your agent how firmly to apply it and when it may compromise:

| Label | Backed by | What the agent is instructed to do |
|---|---|---|
| **Must** | Standards, specifications, law, safety and security constraints | Hold firm. If it can't be met, stop, explain why and escalate rather than report the task as done |
| **Should** | Established practice and measured results | Follow it by default, and give a reason in the final report for any deviation |
| **Consider** | Expert heuristics | Weigh it against your context and make a judgement call |

When the agent is unsure whether a **Must** applies, it is told to treat it as applying and ask. Your own requirements can raise any rule to **Must**; urgency never lowers one.

These labels are instructions, not enforcement. No repository file can force an agent to comply, so check adherence in the agent and version you use. E2's own checks only confirm that every practice carries a label matching its evidence; they don't check what an agent actually does. To enforce the **Must** rules, back them with your own CI checks, branch protection and approval gates. E2 hasn't been through controlled effectiveness trials and doesn't certify legal, financial, safety or regulatory compliance, so regulated and high-impact work still needs a qualified human sign-off.

## Contributing and license

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for how to add or change skills and run the validation suite, and [`GOVERNANCE.md`](GOVERNANCE.md) for the review policy. Licensed under Apache-2.0.
