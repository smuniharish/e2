# Claude Code adapter

Project skills export to `.claude/skills/`; personal skills use a separate user-level location. Claude Code's filesystem skill support should not be conflated with Claude API or claude.ai skill execution environments. Review [Anthropic's current documentation](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/overview).

```bash
python scripts/export_skills.py --target claude-code --repository /path/to/repository --skills professional-foundations engineering-foundations performance-engineering
```

Install the repository instruction entry point and shared operating protocol alongside selected skills:

```bash
python scripts/export_skills.py --target claude-code --repository /path/to/repository --skills professional-foundations engineering-foundations agent-engineering --install-guidance
```

Existing instruction files are preserved by default. Review and merge guidance manually if a target file already exists.
