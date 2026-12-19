# OpenAI Codex adapter

Project skills export to `.agents/skills/`. Codex also supports user, admin and system skill scopes; this adapter deliberately targets only the selected project. Consult the [current Codex skill documentation](https://learn.chatgpt.com/docs/build-skills).

```bash
python scripts/export_skills.py --target codex --repository /path/to/repository --skills professional-foundations engineering-foundations agent-engineering
```

Install the repository instruction entry point and shared operating protocol alongside selected skills:

```bash
python scripts/export_skills.py --target codex --repository /path/to/repository --skills professional-foundations engineering-foundations agent-engineering --install-guidance
```

Existing instruction files are preserved by default. Review and merge guidance manually if a target file already exists.
