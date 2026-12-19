# GitHub Copilot adapter

Project skills export to `.github/skills/`. GitHub documents Agent Skills support across Copilot cloud agent, code review, CLI, app and VS Code agent mode, but feature availability can vary by surface and release. Verify the exact environment before relying on a skill. See the [official instructions](https://docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/customize-cloud-agent/add-skills).

```bash
python scripts/export_skills.py --target copilot --repository /path/to/repository --skills professional-foundations engineering-foundations code-review
```

Do not assume a skill's presence authorizes a tool. Permissions remain governed by the host's permission system.

Install the repository instruction entry point and shared operating protocol alongside selected skills:

```bash
python scripts/export_skills.py --target copilot --repository /path/to/repository --skills professional-foundations engineering-foundations agent-engineering --install-guidance
```

Existing instruction files are preserved by default. Review and merge guidance manually if a target file already exists.
