# Agent adapters

The canonical source is `skills/<skill-name>/SKILL.md`, using the open Agent Skills directory format. This repository includes a target-aware exporter for common project-level discovery locations. Compatibility has levels: format-valid, discovery-tested, workflow-tested and effectiveness-evaluated. This repository currently guarantees format validation and export behavior; it does not claim that every agent version has passed workflow or effectiveness testing.

## Supported project-level export targets

| Target | Project skill directory | Official guidance |
|---|---|---|
| GitHub Copilot | `.github/skills/` | [GitHub Copilot agent skills](https://docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/customize-cloud-agent/add-skills) |
| Claude Code | `.claude/skills/` | [Claude Agent Skills](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/overview) |
| OpenAI Codex | `.agents/skills/` | [Codex skill documentation](https://learn.chatgpt.com/docs/build-skills) |
| Generic Agent Skills | `skills/` | [Agent Skills specification](https://agentskills.io/specification) |

These are project-level paths documented by the respective vendors at the time this repository was curated. Product surfaces and versions can differ; verify the current official documentation before installation. Personal skill locations are intentionally not selected automatically.

For every substantive task, export `professional-foundations` first. For engineering-heavy work, also export `engineering-foundations`; then add only the materially relevant specialist skills.

## Export

Export one or more skills into a repository using a target adapter. Run these from a clone of this repository with a stable [Rust toolchain](https://rustup.rs); `cargo install --path .` installs the same tool as `e2` on your `PATH`:

```bash
cargo run --release -- export --target copilot --repository /path/to/project --skills professional-foundations marketing-strategy sales-operations
cargo run --release -- export --target claude-code --repository /path/to/project --skills professional-foundations engineering-foundations
cargo run --release -- export --target codex --repository /path/to/project --all
```

Or provide an explicit destination after confirming the correct path:

```bash
cargo run --release -- export --destination /confirmed/skill/directory --skills professional-foundations marketing-strategy
```

The exporter copies skill folders. It also copies the shared repository files those skills link to directly, such as `principles/engineering-rules.json` and `compliance/README.md`, into an `_e2/` folder next to the skills, and rewrites the links so they resolve inside the export. It does not follow links inside those shared files. A link whose target was not exported points to the canonical file on GitHub instead. Symlink mode (`--mode symlink`) links the skill folders in place and leaves their links unchanged. The exporter does not install tools, grant permissions, configure hooks, modify agent policies or guarantee skill activation. Existing target directories are skipped unless `--overwrite` is explicitly provided. Review exported content and scripts before use.

## Safety

Third-party skills may contain malicious or misleading instructions or scripts. Inspect the complete skill tree before installing it. Skill instructions are not a security boundary: enforce authorization, sandboxing, filesystem/network controls and approval gates outside the model.
