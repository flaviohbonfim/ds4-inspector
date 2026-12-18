#!/usr/bin/env python3
"""Updates CHANGELOG.md and docs/releases.json for an automated release."""

from __future__ import annotations

import argparse
import datetime as dt
import json
from pathlib import Path


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("--version", required=True, help="Version without leading v, e.g. 0.1.0")
    parser.add_argument("--repo", required=True, help="owner/repo")
    parser.add_argument("--dmg-name", required=True)
    parser.add_argument("--zip-name", required=True)
    parser.add_argument("--notes-file", required=True)
    parser.add_argument("--date", default=dt.date.today().isoformat())
    return parser.parse_args()


def update_changelog(changelog_path: Path, version: str, date_str: str, notes: str) -> None:
    heading = f"## [{version}] - {date_str}"
    existing = changelog_path.read_text(encoding="utf-8") if changelog_path.exists() else "# Changelog\n\n"
    if heading in existing:
        return

    entry = f"{heading}\n\n{notes.strip()}\n\n"
    lines = existing.splitlines(keepends=True)
    insert_at = 0
    for idx, line in enumerate(lines):
        if line.startswith("## ["):
            insert_at = idx
            break
    else:
        insert_at = len(lines)
        if insert_at > 0 and not lines[-1].endswith("\n\n"):
            if not lines[-1].endswith("\n"):
                lines.append("\n")
            lines.append("\n")

    updated = "".join(lines[:insert_at]) + entry + "".join(lines[insert_at:])
    changelog_path.write_text(updated, encoding="utf-8")


def update_releases_json(
    json_path: Path,
    version: str,
    date_str: str,
    repo: str,
    dmg_name: str,
    zip_name: str,
    notes: str,
) -> None:
    json_path.parent.mkdir(parents=True, exist_ok=True)
    if json_path.exists():
        data = json.loads(json_path.read_text(encoding="utf-8"))
    else:
        data = {"repo": repo, "latest": None, "releases": []}

    tag = f"v{version}"
    base_url = f"https://github.com/{repo}/releases/download/{tag}"
    release_page = f"https://github.com/{repo}/releases/tag/{tag}"

    item = {
        "version": version,
        "tag": tag,
        "date": date_str,
        "releaseUrl": release_page,
        "dmgName": dmg_name,
        "dmgUrl": f"{base_url}/{dmg_name}",
        "zipName": zip_name,
        "zipUrl": f"{base_url}/{zip_name}",
        "notes": [line.strip().lstrip("-* ").strip() for line in notes.splitlines() if line.strip()],
    }

    releases = [r for r in data.get("releases", []) if r.get("tag") != tag]
    releases.insert(0, item)
    data["repo"] = repo
    data["latest"] = item
    data["releases"] = releases[:20]
    json_path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def main() -> None:
    args = parse_args()
    root = Path(__file__).resolve().parent.parent
    notes = Path(args.notes_file).read_text(encoding="utf-8").strip()
    if not notes:
        notes = "- Melhorias e correções gerais."

    update_changelog(root / "CHANGELOG.md", args.version, args.date, notes)
    update_releases_json(
        root / "docs" / "releases.json",
        args.version,
        args.date,
        args.repo,
        args.dmg_name,
        args.zip_name,
        notes,
    )


if __name__ == "__main__":
    main()
