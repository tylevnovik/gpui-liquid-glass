"""Find a compiled GPUI example by intent, control or API. Standard library only."""

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GALLERY = ROOT / "playground" / "gallery"
STARTERS = {
    "workspace": {"Split", "Search", "Empty", "Shell", "Progress", "Image"},
    "settings": {"Switches", "Buttons", "Form"},
    "planner": {"Alerts", "Segments"},
    "files": {"Tree", "Grid", "Columns", "Bars"},
    "receipt_scanner": {"Drop", "Fields"},
    "ranked_bars": {"Ranking"},
}
# Point from a control to its state owner and a reproducible interaction.
# Resolve each symbol or action against source instead of storing line numbers.
FLOWS = {
    "Search": ("main", "new", "Search is not focused"),
    "Split": ("view", "directory", "Selected row {id} is clipped"),
    "Empty": ("main", "reset", 'click("reset", 0, cx)?'),
    "Progress": ("main", "load", 'click("retry", 0, cx)?'),
    "Segments": ("view", "filters", 'click("scope", 2, cx)?'),
    "Alerts": ("main", "toggle", "Conflict preview changed the plan"),
    "Buttons": ("main", "apply", "Disabled Apply fired"),
    "Switches": ("view", "render", 'click("location", 1, cx)?'),
    "Form": ("main", "discard", "Cancel changed the draft"),
}


def read(path):
    return path.read_text(encoding="utf-8")


def flow_location(starter, key):
    module, method, action = FLOWS[key]
    base = Path("examples") / starter
    source, replay = base / (module + ".rs"), base / "replay.rs"

    def line(path, needle):
        text = read(ROOT / path)
        if needle not in text:
            raise ValueError(f"Check {key} flow in {path} for {needle}")
        return text.count("\n", 0, text.index(needle)) + 1

    return {
        "template": starter, "source": source.as_posix(), "function": method,
        "line": line(source, f"fn {method}("), "replay": replay.as_posix(),
        "replay_line": line(replay, action),
    }


def catalog():
    """Join the same aliases as Ctrl+F with the guide and Rust dispatcher."""
    rows = [line.split("|")[1:-1] for line in read(ROOT / "docs/uikit.md").splitlines()
            if line.startswith("| [")]
    pages = re.findall(
        r'^    (\w+), "([^"]+)", \w+, "([^"]+)", "([^"]+)", "(.+)";$',
        read(GALLERY / "catalog.rs"), re.MULTILINE,
    )
    methods = dict(re.findall(r"Demo::(\w+) => self\.(\w+)\(", read(GALLERY.with_suffix(".rs"))))
    if not pages or len(rows) != len(pages) or len(methods) != len(rows):
        raise ValueError("Check the catalog, docs/uikit.md and Gallery::example page counts.")
    result = []
    files = {}
    for (key, title, group, aliases, exercise), row in zip(pages, rows):
        link, usage, api, note = (field.strip() for field in row)
        prefix = f"[{title}](../playground/gallery/"
        if not link.startswith(prefix) or key not in methods:
            raise ValueError(f"Missing or misordered page for {title}")
        file = GALLERY / link[len(prefix):-1]
        if file not in files:
            files[file] = read(file)
        method = methods[key]
        code = files[file]
        location = re.search(rf"\bfn {method}\s*\(", code)
        names = re.findall(r"\x60([^\x60]+)\x60", api)
        if not location or not names or not re.search("[一-鿿]", aliases):
            raise ValueError(f"Check demo function, API and Chinese aliases for {title}")
        record = {
            "page": title, "section": group, "api": names,
            "source": file.relative_to(ROOT).as_posix(),
            "line": code.count("\n", 0, location.start()) + 1, "function": method,
            "rule": note, "try": exercise,
        }
        for starter, keys in STARTERS.items():
            if key in keys:
                path = Path("examples") / starter
                path = path / "main.rs" if (ROOT / path).is_dir() else path.with_suffix(".rs")
                record["example"] = path.as_posix()
                if not (ROOT / record["example"]).is_file():
                    raise ValueError(f"Missing application example for {title}")
                if key in FLOWS:
                    record["flow"] = flow_location(starter, key)
        result.append((record, aliases + " " + usage.lower()))
    return result


def score(entry, query):
    page, aliases = entry
    names = [page["page"].lower(), *(a.lower() for a in page["api"])]
    if query in names:
        return 1000
    if query.replace(" ", "") in [s.replace(" ", "") for s in names]:
        return 900
    if query == names[0].split()[0]:
        return 875
    if query in aliases.split():
        return 800
    # Match a qualified Rust method to its owning control. An exact
    # catalog entry still wins, especially where types share a prefix.
    if "::" in query and query.split("::")[0] in names[1:]:
        return 750
    text = " ".join([*names, aliases])
    if query in text:
        return 500
    # Handle phrases such as "能排序的表格" and "table sort" without treating
    # every one-character substring of an API name as a match.
    words = re.findall(r"[a-z0-9_:]+", query)
    tokens = set(re.findall(r"[a-z0-9_:]+", text))
    hits = sum(3 if word in tokens else 1 for word in words if word in text and len(word) > 1)
    hits += sum(len(tag) for tag in set(aliases.split())
                if tag in query and re.fullmatch("[一-鿿]{2,}", tag))
    return hits


def search(entries, query):
    query = query.strip().lower()
    if not query:
        return []
    ranked = [(score(e, query), e[0]) for e in entries]
    return [page for n, page in sorted(ranked, key=lambda pair: -pair[0]) if n]


def method_source(page):
    """A rustfmt-formatted Gallery method, with the surrounding host omitted."""
    lines = read(ROOT / page["source"]).splitlines()
    start = page["line"] - 1
    indent = lines[start][:len(lines[start]) - len(lines[start].lstrip())]
    for end in range(start + 1, len(lines)):
        if lines[end] == indent + "}":
            return "\n".join(lines[start:end + 1])
    raise ValueError(f"Cannot locate end of {page['function']} in {page['source']}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("query", nargs="*", help="e.g. DataTable, sortable table, 分页")
    parser.add_argument("--json", action="store_true", help="Return an array of compact records")
    parser.add_argument("--all", action="store_true", help="List the complete index")
    parser.add_argument("--code", action="store_true", help="Include the first matching Gallery method")
    parser.add_argument("--limit", type=int, default=3, help="Maximum search hits (default 3)")
    args = parser.parse_args()
    query = " ".join(args.query).strip()
    if args.limit < 1 or bool(query) == args.all:
        parser.error("Supply one query or --all, and a positive limit.")
    if args.all and args.code:
        parser.error("Use --code with one query to keep the result focused.")
    try:
        entries = catalog()
    except (OSError, ValueError) as error:
        parser.error(str(error))
    matches = [e[0] for e in entries] if args.all else search(entries, query)[:args.limit]
    if args.code and matches:
        first = matches[0]
        matches = [{**first, "code": method_source(first)}]
    if args.json:
        print(json.dumps(matches, separators=(",", ":")))
    elif not matches:
        print("No match. Try a control name, a shorter phrase or --all.", file=sys.stderr)
    else:
        for page in matches:
            print(f"{page['page']} | {', '.join(page['api'])}")
            print(f"  {page['source']}:{page['line']}  fn {page['function']}")
            if "flow" in page:
                f = page["flow"]
                print(f"  -Template {f['template']} | {f['source']}:{f['line']}  fn {f['function']}")
                print(f"  Replay {f['replay']}:{f['replay_line']}")
            elif "example" in page:
                print(f"  App flow in {page['example']}")
            print(f"  {page['rule']}\n  {page['try']}")
            if args.code:
                print(page["code"])
    return 0 if matches else 1


if __name__ == "__main__":
    # On Windows a redirected Python process can default to the local ANSI
    # code page. Keep snippets, Chinese labels and arrow keys intact in pipes.
    sys.stdout.reconfigure(encoding="utf-8")
    raise SystemExit(main())
