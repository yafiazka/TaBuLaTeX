#!/usr/bin/env python3
"""Generate THIRD_PARTY_LICENSES.md: the full license texts of every third-party
component that ships inside TaBuLaTeX.

Sources:
  - Rust crates linked into the app (from `cargo metadata`, normal dependencies only)
  - npm packages bundled into the UI (production dependencies only)
  - Static C/C++ libraries built by vcpkg (ICU, FreeType, HarfBuzz, ...), when
    --vcpkg-installed points at a vcpkg `installed/<triplet>` folder (CI release builds)

Usage:
  python3 scripts/third_party_licenses.py [--vcpkg-installed PATH] [--out FILE]
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LICENSE_PREFIXES = ("license", "licence", "copying", "notice", "copyright", "unlicense", "authors")
SKIP_SUFFIXES = (".rs", ".js", ".ts", ".mjs", ".cjs", ".json", ".toml", ".html", ".py", ".sh")


def license_files(directory: Path) -> list[Path]:
    if not directory.is_dir():
        return []
    found = []
    for entry in sorted(directory.iterdir()):
        name = entry.name.lower()
        if entry.is_file() and name.startswith(LICENSE_PREFIXES) and not name.endswith(SKIP_SUFFIXES):
            found.append(entry)
    return found


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8", errors="replace").strip()


def rust_packages(target: str | None) -> list[dict]:
    cmd = ["cargo", "metadata", "--format-version", "1", "--locked"]
    if target:
        cmd += ["--filter-platform", target]
    meta = json.loads(subprocess.check_output(cmd, cwd=ROOT, text=True, encoding="utf-8"))
    packages = {p["id"]: p for p in meta["packages"]}
    workspace = set(meta["workspace_members"])
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}

    # Walk normal (non-dev, non-build) dependencies from the workspace members.
    seen: set[str] = set()
    stack = list(workspace)
    while stack:
        pid = stack.pop()
        if pid in seen:
            continue
        seen.add(pid)
        for dep in nodes[pid]["deps"]:
            kinds = {k["kind"] for k in dep["dep_kinds"]}
            if None in kinds or "build" in kinds:
                stack.append(dep["pkg"])

    result = []
    for pid in sorted(seen - workspace, key=lambda i: (packages[i]["name"], packages[i]["version"])):
        p = packages[pid]
        directory = Path(p["manifest_path"]).parent
        files = license_files(directory)
        if p.get("license_file"):
            extra = directory / p["license_file"]
            if extra.is_file() and extra not in files:
                files.append(extra)
        result.append(
            {
                "name": p["name"],
                "version": p["version"],
                "license": p.get("license") or "see license file",
                "authors": ", ".join(p.get("authors") or []),
                "url": p.get("repository") or p.get("homepage") or f"https://crates.io/crates/{p['name']}",
                "files": files,
            }
        )
    return result


def npm_packages() -> list[dict]:
    app = ROOT / "app"
    out = subprocess.run(
        ["npm", "ls", "--omit=dev", "--all", "--json", "--long"],
        cwd=app, text=True, encoding="utf-8", capture_output=True, shell=(os.name == "nt"),
    ).stdout
    tree = json.loads(out)

    found: dict[tuple[str, str], dict] = {}

    def walk(deps: dict) -> None:
        for name, info in (deps or {}).items():
            version = info.get("version", "")
            key = (name, version)
            if key in found or not info.get("path"):
                continue
            directory = Path(info["path"])
            pkg = json.loads((directory / "package.json").read_text(encoding="utf-8"))
            lic = pkg.get("license")
            if isinstance(lic, dict):
                lic = lic.get("type")
            repo = pkg.get("repository")
            if isinstance(repo, dict):
                repo = repo.get("url")
            author = pkg.get("author")
            if isinstance(author, dict):
                author = author.get("name")
            found[key] = {
                "authors": author or "",
                "name": name,
                "version": version,
                "license": lic or "see license file",
                "url": repo or pkg.get("homepage") or f"https://www.npmjs.com/package/{name}",
                "files": license_files(directory),
            }
            walk(info.get("dependencies"))

    walk(tree.get("dependencies"))
    return sorted(found.values(), key=lambda p: (p["name"], p["version"]))


def vcpkg_packages(installed: Path) -> list[dict]:
    result = []
    share = installed / "share"
    for directory in sorted(share.iterdir() if share.is_dir() else []):
        copyright_file = directory / "copyright"
        if not copyright_file.is_file() or directory.name.startswith("vcpkg"):
            continue
        version = ""
        spdx = directory / "vcpkg.spdx.json"
        if spdx.is_file():
            try:
                doc = json.loads(spdx.read_text(encoding="utf-8"))
                version = next(
                    (p.get("versionInfo", "") for p in doc.get("packages", []) if p.get("name") == directory.name),
                    "",
                )
            except (ValueError, StopIteration):
                version = ""
        result.append(
            {
                "authors": "",
                "name": directory.name,
                "version": version,
                "license": "see license text",
                "url": f"https://vcpkg.io/en/package/{directory.name}",
                "files": [copyright_file],
            }
        )
    return result


def section(title: str, intro: str, packages: list[dict], texts: dict[str, list[str]]) -> list[str]:
    """Package table; license texts are collected into `texts` (text -> packages) to print once."""
    lines = [f"## {title}", "", intro, ""]
    lines += ["| Component | Version | License | Authors |", "|---|---|---|---|"]
    for p in packages:
        label = f"{p['name']} {p['version']}".strip()
        authors = p["authors"].replace("|", "/").replace("<", "(").replace(">", ")")
        lines.append(f"| [{p['name']}]({p['url']}) | {p['version']} | {p['license']} | {authors} |")
        for f in p["files"]:
            texts.setdefault(read_text(f), []).append(label)
    lines.append("")
    return lines


def texts_section(texts: dict[str, list[str]]) -> list[str]:
    lines = [
        "## License texts",
        "",
        "Each distinct license text appears once, followed by the components it applies to.",
        "Components without a license file use the standard text of the SPDX license named in the tables above (https://spdx.org/licenses/).",
        "",
    ]
    for n, (text, owners) in enumerate(sorted(texts.items(), key=lambda kv: kv[1][0].lower()), 1):
        lines.append(f"### Text {n}")
        lines.append("")
        lines.append("Applies to: " + ", ".join(sorted(set(owners))))
        lines.append("")
        lines.append("```text")
        lines.append(text.replace("```", "\'\'\'"))
        lines.append("```")
        lines.append("")
    return lines


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--vcpkg-installed", type=Path)
    parser.add_argument("--target", help="Rust target triple, e.g. aarch64-apple-darwin (default: all platforms)")
    parser.add_argument("--out", type=Path, default=ROOT / "THIRD_PARTY_LICENSES.md")
    args = parser.parse_args()

    lines = [
        "# Third-party licenses",
        "",
        "TaBuLaTeX includes the components below. Each keeps its own license; the full texts follow.",
        "For credits and the LaTeX/TeX ecosystem, see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).",
        "",
        "This file is generated by `scripts/third_party_licenses.py`; do not edit it by hand.",
        "",
    ]
    texts: dict[str, list[str]] = {}
    scope = f" for `{args.target}`" if args.target else ""
    lines += section(
        "Rust crates",
        f"Crates compiled into the TaBuLaTeX application{scope}.",
        rust_packages(args.target),
        texts,
    )
    lines += section(
        "npm packages",
        "JavaScript packages bundled into the TaBuLaTeX user interface (including the Bodoni Moda, DM Sans and JetBrains Mono fonts from Fontsource, and KaTeX).",
        npm_packages(),
        texts,
    )
    if args.vcpkg_installed:
        lines += section(
            "Native libraries (vcpkg)",
            "C/C++ libraries linked statically into the release builds for the Tectonic engine.",
            vcpkg_packages(args.vcpkg_installed),
            texts,
        )
    else:
        lines += [
            "## Native libraries",
            "",
            "Release builds also link ICU, FreeType, HarfBuzz, Graphite2, Fontconfig, libpng, zlib and their dependencies statically (built with vcpkg).",
            "Their full license texts are added to the copy of this file shipped with each installer and attached to each GitHub Release.",
            "",
        ]
    lines += texts_section(texts)
    args.out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {args.out}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
