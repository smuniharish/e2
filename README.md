<p align="center">
  <img src="assets/e2-logo-512.png" alt="E2 logo" width="120" height="120">
</p>

# E2 — Engineering Excellence Framework

**Agent Skills that help AI coding agents, and the people working with them, scope a task, apply the right specialist guidance, choose the simplest sound approach and report only the checks they actually ran.**

E2 covers engineering and the work around it: product, marketing, sales, customer, finance, people, operations and governance. It works with GitHub Copilot, Claude Code, Codex and any agent that reads Agent Skills.

> Understand the task. Select the right disciplines. Coordinate specialists when it adds value. Choose the simplest sufficient approach. Verify the outcome honestly.

## What changes when your agent uses E2

- It works out what kind of task it has before it starts changing anything.
- It applies only the guidance relevant to your project, not everything at once.
- It suggests specialist agents only when the work genuinely splits into independent parts, and it stays responsible for the end result.
- It asks before doing anything destructive, costly, privileged or externally visible.
- It reports the tests, scans and reviews it actually ran, and says what it couldn't check.

## Get started

Paste this into your coding agent (Copilot, Claude Code, Codex or similar) from the root of your project:

```text
Install the E2 Agent Skills from https://github.com/smuniharish/e2 into this
project, choosing only the skills relevant to it, and follow E2 for all
substantive work.
```

Prefer to script it? See the [install guide](adapters/README.md). Agents discover skills differently, so confirm yours has picked them up.

## What's included

| | |
|---|---|
| **189 skills** | Engineering, security, cloud, data, AI/ML, product, marketing, sales, customer, finance, people, operations and governance, with specialist skills for the deep technical work |
| **20 playbooks** | End-to-end processes such as idea-to-launch, incident-to-restoration, lead-to-cash and procure-to-pay |
| **15 sector packs** | Industry guidance from software/SaaS and banking to healthcare, automotive and public sector |

## How firm the rules are

Not every rule carries the same weight. Each practice is labelled by how much evidence stands behind it, and the label tells your agent how firmly to apply it:

| Label | Backed by | What the agent is instructed to do |
|---|---|---|
| **Must** | Standards, law, safety and security constraints | Hold firm. If it can't be met, stop, explain why and escalate |
| **Should** | Established practice and measured results | Follow by default, and explain any deviation |
| **Consider** | Expert judgement | Weigh it against your context |

If the agent is unsure whether a **Must** applies, it treats it as applying and asks. Your own requirements can make any rule a **Must**; urgency never weakens one.

## What E2 is not

- **Not enforcement.** The labels are instructions. No file can force an agent to comply, so back the rules that matter to you with your own CI checks, branch protection and approval gates.
- **Not a certification.** E2 doesn't certify legal, financial, safety or regulatory compliance. Regulated and high-impact work still needs a qualified person to sign off.
- **Not formally trialled.** E2 hasn't been through controlled effectiveness trials. Check how well it works with the agent and version you use.

## Where the guidance comes from

Every skill is written in E2's own words. It draws on recognised standards, published engineering practice and professional bodies of knowledge, but reproduces none of their text. Third-party names and standards remain their owners' property; see [`NOTICE`](NOTICE).

## Security, contributing and license

Report vulnerabilities privately as described in [`SECURITY.md`](SECURITY.md). To propose changes, see [`CONTRIBUTING.md`](CONTRIBUTING.md). Licensed under Apache-2.0.