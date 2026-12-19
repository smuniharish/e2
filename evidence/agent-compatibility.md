# Agent Compatibility

# Agent compatibility and installation

Canonical skill content lives under `skills/<skill-name>/SKILL.md` using the Agent Skills directory convention. Host support varies by product and version.

## Compatibility levels
- **Format-valid:** frontmatter and directory structure pass repository validation.
- **Discovery-tested:** the target agent/version actually lists or loads the skill in a clean test repository.
- **Workflow-tested:** the agent follows the skill on representative scenarios.
- **Effectiveness-evaluated:** baseline-versus-skill trials show measured outcome differences under a documented protocol.

Do not describe a target as supported beyond the highest level actually achieved.

## Safe installation
1. Check current official docs for the target agent/version and discovery path.
2. Export only relevant skills to a user-confirmed directory.
3. Review scripts and permissions before enabling execution.
4. Run a discovery smoke test and inspect the loaded skill content.
5. Run representative workflow scenarios.
6. Record version, path, test date and result.

The exporter copies content only; it does not configure permissions, hooks, MCP servers or model behavior.
