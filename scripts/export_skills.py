#!/usr/bin/env python3
"""Export selected canonical skills to a confirmed Agent Skills directory."""
from pathlib import Path
import argparse
import shutil
import sys
import re

ROOT = Path(__file__).resolve().parents[1]
SKILLS = ROOT / "skills"
TARGETS = {
    "copilot": Path(".github/skills"),
    "claude-code": Path(".claude/skills"),
    "codex": Path(".agents/skills"),
    "generic": Path("skills"),
}
GUIDANCE = {
    "copilot": [
        (Path("AGENTS.md"), ROOT / "adapters/instructions/AGENTS.md"),
        (Path("AGENT_OPERATING_PROTOCOL.md"), ROOT / "AGENT_OPERATING_PROTOCOL.md"),
        (Path(".github/copilot-instructions.md"), ROOT / "adapters/instructions/copilot-instructions.md"),
    ],
    "claude-code": [
        (Path("AGENTS.md"), ROOT / "adapters/instructions/AGENTS.md"),
        (Path("AGENT_OPERATING_PROTOCOL.md"), ROOT / "AGENT_OPERATING_PROTOCOL.md"),
        (Path("CLAUDE.md"), ROOT / "adapters/instructions/CLAUDE.md"),
    ],
    "codex": [
        (Path("AGENTS.md"), ROOT / "adapters/instructions/AGENTS.md"),
        (Path("AGENT_OPERATING_PROTOCOL.md"), ROOT / "AGENT_OPERATING_PROTOCOL.md"),
    ],
    "generic": [
        (Path("AGENTS.md"), ROOT / "adapters/instructions/AGENTS.md"),
        (Path("AGENT_OPERATING_PROTOCOL.md"), ROOT / "AGENT_OPERATING_PROTOCOL.md"),
    ],
}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    destination = parser.add_mutually_exclusive_group(required=True)
    destination.add_argument("--destination", help="Explicit skill directory confirmed from target documentation")
    destination.add_argument("--target", choices=sorted(TARGETS), help="Known project-level adapter")
    parser.add_argument("--repository", default=".", help="Target repository for --target (default: current directory)")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--skills", nargs="+", help="One or more skill directory names")
    group.add_argument("--all", action="store_true", help="Export every skill (usually not recommended)")
    parser.add_argument("--mode", choices=["copy", "symlink"], default="copy")
    parser.add_argument("--overwrite", action="store_true", help="Replace existing target skill directories")
    parser.add_argument("--install-guidance", action="store_true", help="Install a target-specific repository instruction entry point")
    parser.add_argument("--overwrite-guidance", action="store_true", help="Replace an existing instruction entry point (requires --install-guidance)")
    args = parser.parse_args()

    names = sorted(p.name for p in SKILLS.iterdir() if p.is_dir() and not p.is_symlink()) if args.all else args.skills
    if len(names) != len(set(names)):
        parser.error("duplicate skill names supplied")
    unsafe = [n for n in names if not isinstance(n, str) or not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", n)]
    if unsafe:
        parser.error("invalid skill name(s): " + ", ".join(map(str, unsafe)))
    unknown = [n for n in names if not (SKILLS / n / "SKILL.md").is_file() or (SKILLS / n).is_symlink() or (SKILLS / n).resolve().parent != SKILLS.resolve()]
    if unknown:
        parser.error("unknown skill(s): " + ", ".join(unknown))

    if args.overwrite_guidance and not args.install_guidance:
        parser.error("--overwrite-guidance requires --install-guidance")

    if args.target:
        repo = Path(args.repository).expanduser().resolve()
        if not repo.is_dir():
            parser.error(f"target repository does not exist or is not a directory: {repo}")
        dest = repo / TARGETS[args.target]
        if not dest.resolve().is_relative_to(repo):
            parser.error(f"target skill directory resolves outside repository: {dest}")
    else:
        dest = Path(args.destination).expanduser().resolve()
    dest.mkdir(parents=True, exist_ok=True)
    dest = dest.resolve()

    for name in names:
        target = dest / name
        source = SKILLS / name
        if target.is_symlink():
            parser.error(f"refusing to replace symlink target: {target}")
        if target.exists() and not target.resolve().is_relative_to(dest):
            parser.error(f"target resolves outside destination: {target}")
        if target.exists():
            if not args.overwrite:
                print(f"SKIP existing: {target}")
                continue
            if target.is_dir() and not target.is_symlink():
                shutil.rmtree(target)
            else:
                target.unlink()
        if args.mode == "symlink":
            target.symlink_to(source.resolve(), target_is_directory=True)
        else:
            shutil.copytree(source, target)
        print(f"EXPORTED {name} -> {target}")

    if args.install_guidance:
        if not args.target:
            parser.error("--install-guidance requires a named --target")
        for relative_path, guidance_source in GUIDANCE[args.target]:
            guidance_target = repo / relative_path
            guidance_target.parent.mkdir(parents=True, exist_ok=True)
            if guidance_target.is_symlink() or not guidance_target.resolve().is_relative_to(repo):
                parser.error(f"refusing unsafe guidance target path: {guidance_target}")
            if guidance_target.exists() and not args.overwrite_guidance:
                print(f"SKIP existing guidance (preserved): {guidance_target}")
            else:
                shutil.copy2(guidance_source, guidance_target)
                print(f"INSTALLED guidance -> {guidance_target}")

    print("\nExport copies skill content only. Optional guidance installs a concise entry point; it does not install tools, grant permissions, configure hooks or guarantee skill activation. Review the result and verify discovery in the target agent/version.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
