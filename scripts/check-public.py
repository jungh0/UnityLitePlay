"""Inspect Git candidates and optional release ZIPs without printing matched values."""
import hashlib
from pathlib import Path
import re
import subprocess
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[1]
RULES = {
    "user path": rb"(?i)(?:[a-z]:[\\/]+users|/(?:users|home))[\\/]+[^/\\\x00\s]+[\\/]",
    "private key": rb"-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY-----",
    "access key": rb"(?:gh[pousr]_[A-Za-z0-9]{24,}|github_pat_[A-Za-z0-9_]{30,}|AKIA[A-Z0-9]{16}|\bsk-[A-Za-z0-9_-]{36,})",
    "URL credentials": rb"(?i)https?://[^\s/@:]+:[^\s/@]+@",
    "secret assignment": rb"""(?i)(?<!publicKey)(?:password|api[_-]?key|token|secret)\s*[:=]\s*['"][A-Za-z0-9._+/=-]{12,}['"]""",
}
EMAIL = re.compile(rb"[\w.+-]+@[\w.-]+\.[a-zA-Z]{2,}\b")
NOTICE = {"ThirdParty.txt", "Lucide-LICENSE.txt", "LICENSE", "LICENSE.md"}


def inspect(name, raw):
    hits = set()
    path = Path(name)
    if path.name.startswith(".env") or path.suffix.lower() in {
        ".pem", ".pfx", ".key", ".p12", ".pdb", ".dmp", ".log"
    }:
        hits.add("sensitive filename")
    views = [raw]
    if b"\0" in raw:
        wide = re.findall(rb"(?:[ -~]\x00){5,}", raw)
        views.append(b"\n".join(part[::2] for part in wide))
    for data in views:
        for rule, pattern in RULES.items():
            if re.search(pattern, data):
                hits.add(rule)
        if path.name not in NOTICE and EMAIL.search(data):
            hits.add("email")
        for folder in (Path.home(), ROOT):
            for spelling in (str(folder), folder.as_posix()):
                if len(spelling) > 3 and spelling.encode().lower() in data.lower():
                    hits.add("local directory")
    return hits


def main():
    files = subprocess.check_output(
        ["git", "ls-files", "-co", "--exclude-standard", "-z"], cwd=ROOT
    ).decode().split("\0")
    problems = []
    checked = 0

    def check(name, data):
        nonlocal checked
        checked += 1
        for rule in sorted(inspect(name, data)):
            problems.append(f"{name}: review {rule}")

    for name in filter(None, files):
        path = ROOT / name
        if path.is_symlink():
            problems.append(f"{name}: unexpected symbolic link")
        elif path.is_file():
            check(name, path.read_bytes())

    for directory in sys.argv[1:]:
        archives = list(Path(directory).glob("*.zip"))
        if not archives:
            raise SystemExit("Expected a release ZIP")
        for archive in archives:
            expected = Path(str(archive) + ".sha256").read_text().split()[0]
            if hashlib.sha256(archive.read_bytes()).hexdigest() != expected:
                raise SystemExit("Archive checksum mismatch")
            with zipfile.ZipFile(archive) as bundle:
                for item in bundle.infolist():
                    if not item.is_dir():
                        check(item.filename, bundle.read(item))
        notes = Path(directory) / "release.md"
        if notes.exists():
            check(notes.name, notes.read_bytes())
    print(f"Checked {checked} files, {len(problems)} findings")
    if problems:
        raise SystemExit("\n".join(problems))


if __name__ == "__main__":
    main()
