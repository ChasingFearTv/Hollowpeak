"""Find existing Hollowpeak work without switching branches or sending search terms to GitHub."""
import argparse
import json
import subprocess
import sys
from urllib.request import Request, urlopen

API = "https://api.github.com/repos/ChasingFearTv/Hollowpeak/pulls"


def git(*args):
    return subprocess.check_output(["git", *args], encoding="utf-8", errors="replace")


def pulls():
    page = 1
    while True:
        request = Request(f"{API}?state=all&per_page=100&page={page}",
                          headers={"User-Agent": "Hollowpeak-work-search"})
        with urlopen(request, timeout=20) as response:
            rows = json.load(response)
        yield from rows
        if len(rows) < 100:
            return
        page += 1


def search(remote, terms):
    def matches(text):
        return any(term.casefold() in text.casefold() for term in terms)

    if git("rev-parse", "--is-shallow-repository").strip() == "true":
        sys.exit("Shallow history. Fetch full history or inspect GitHub before starting work.")
    # Only read live remote heads. A stale tracking ref can point to abandoned work.
    git("fetch", "--no-tags", remote)
    refs = {ref.removeprefix("refs/heads/"): sha for sha, ref in
            (line.split() for line in git("ls-remote", "--heads", remote).splitlines())}
    if "main" not in refs:
        sys.exit("No main branch. Check the canonical remote.")
    for branch, sha in sorted(refs.items()):
        ref = remote + "/" + branch
        if git("rev-parse", "--verify", "refs/remotes/" + ref).strip() != sha:
            sys.exit(f"Fetch the current {ref} and rerun the search.")
        revision = sha if branch == "main" else refs["main"] + ".." + sha
        entries = git("log", "--format=%x1e%h %s", "--name-only", revision).split("\x1e")
        found = [entry.splitlines()[0] for entry in entries if entry and matches(entry)]
        if matches(branch) or found:
            print(f"{ref} at {sha[:10]} ({len(found)} matching commits)")
            for title in found[:8]:
                print("  " + title)

    count = 0
    for pr in pulls():
        count += 1
        status = "merged" if pr["merged_at"] else pr["state"]
        branch = pr["head"]["label"] or pr["head"]["ref"]
        hit = matches(" ".join((pr["title"], pr["body"] or "", branch, str(pr["number"]))))
        if hit or status == "open":
            title = " ".join(pr["title"].split())
            print(f"{'*' if hit else '-'} #{pr['number']} {status} {branch} | {title} | {pr['html_url']}")
    print(f"Checked {len(refs)} live branches and {count} PRs. * = keyword match. Inspect diffs before reuse.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--remote", choices=["origin", "upstream"], default="origin")
    parser.add_argument("terms", nargs="+", help="Local keywords or paths, matched as alternatives")
    args = parser.parse_args()
    try:
        search(args.remote, args.terms)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(f"Incomplete search ({error}). Check branches and all PR states manually.")
