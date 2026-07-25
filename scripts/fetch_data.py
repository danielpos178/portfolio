#!/usr/bin/env python3
import json
import os
import sys
import time
import urllib.request

GITHUB_USER = "danielpos178"
CODEBERG_USER = "danielpos178"

def fetch_json(url):
    req = urllib.request.Request(
        url,
        headers={"User-Agent": "Portfolio-Aggregator-BuildScript/1.0"}
    )
    try:
        with urllib.request.urlopen(req) as resp:
            return json.loads(resp.read().decode('utf-8'))
    except Exception as e:
        print(f"Warning: Failed to fetch {url}: {e}", file=sys.stderr)
        return []

def main():
    print(f"Fetching GitHub repos for {GITHUB_USER}...")
    gh_repos_raw = fetch_json(f"https://api.github.com/users/{GITHUB_USER}/repos?per_page=100&sort=updated")

    print(f"Fetching Codeberg repos for {CODEBERG_USER}...")
    cb_repos_raw = fetch_json(f"https://codeberg.org/api/v1/users/{CODEBERG_USER}/repos?limit=100")

    normalized_repos = []
    github_count = 0
    codeberg_count = 0
    total_stars = 0

    if isinstance(gh_repos_raw, list):
        for r in gh_repos_raw:
            if r.get("fork"):
                continue
            stars = r.get("stargazers_count", 0)
            total_stars += stars
            github_count += 1

            lic_obj = r.get("license") or {}
            lic_name = lic_obj.get("spdx_id") or lic_obj.get("name") if isinstance(lic_obj, dict) else None

            normalized_repos.append({
                "name": r.get("name"),
                "description": r.get("description"),
                "html_url": r.get("html_url"),
                "stars": stars,
                "forks": r.get("forks_count", 0),
                "language": r.get("language"),
                "license": lic_name or "MIT",
                "platform": "GitHub",
                "updated_at": r.get("updated_at", "")
            })

    if isinstance(cb_repos_raw, list):
        for r in cb_repos_raw:
            if r.get("fork"):
                continue
            stars = r.get("stars_count", 0)
            total_stars += stars
            codeberg_count += 1

            lic_name = r.get("license")

            normalized_repos.append({
                "name": r.get("name"),
                "description": r.get("description"),
                "html_url": r.get("html_url"),
                "stars": stars,
                "forks": r.get("forks_count", 0),
                "language": r.get("language"),
                "license": lic_name or "GPL-3.0",
                "platform": "Codeberg",
                "updated_at": r.get("updated_at", "")
            })

    # Sort repos by stars
    normalized_repos.sort(key=lambda r: r.get("stars", 0), reverse=True)

    payload = {
        "stats": {
            "username": GITHUB_USER,
            "total_repos": len(normalized_repos),
            "total_stars": total_stars,
            "github_repos": github_count,
            "codeberg_repos": codeberg_count
        },
        "repos": normalized_repos,
        "fetched_at": int(time.time())
    }

    out_dir = os.path.join(os.path.dirname(__file__), "..", "static")
    os.makedirs(out_dir, exist_ok=True)
    out_path = os.path.join(out_dir, "data.json")

    with open(out_path, "w", encoding="utf-8") as f:
        json.dump(payload, f, indent=2)

    print(f"Successfully generated {out_path} with {len(normalized_repos)} repositories.")

if __name__ == "__main__":
    main()
