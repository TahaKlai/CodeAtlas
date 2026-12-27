"""Stage an allowlisted release bundle, extract it and test the installed copy."""
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile
import time
import urllib.request

windows = os.name == "nt"
binary = "codeatlas.exe" if windows else "codeatlas"
name = "CodeAtlas-" + platform.system().lower() + "-x86_64"
out = Path("target/bundles").resolve()
out.mkdir(parents=True, exist_ok=True)


def notices():
    result = []
    def collect(package, version, license_id, directory):
        result.append(f"\n{package} {version} ({license_id})\n")
        for path in sorted(directory.iterdir()):
            if path.is_file() and path.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "OFL")):
                result.append(path.read_text(encoding="utf8", errors="replace"))
    host = next(line.split(": ")[1] for line in subprocess.check_output(
        ["rustc", "-vV"], text=True).splitlines() if line.startswith("host:"))
    crates = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", host]))
    for crate in crates["packages"]:
        if crate["source"]:
            directory = Path(crate["manifest_path"]).parent
            collect(crate["name"], crate["version"], crate["license"], directory)
            if crate["name"] == "libgit2-sys" and (directory / "libgit2").is_dir():
                collect("libgit2", "bundled", "see below", directory / "libgit2")
    for key, package in json.loads(Path("frontend/package-lock.json").read_text())["packages"].items():
        if key and not package.get("dev") and (Path("frontend") / key).is_dir():
            collect(key.split("node_modules/")[-1], package["version"], package.get("license"), Path("frontend") / key)
    return "\n".join(result)


def request(path, post=False):
    req = urllib.request.Request("http://127.0.0.1:50909" + path,
        method="POST" if post else "GET", headers={"X-CodeAtlas": "local"})
    with urllib.request.urlopen(req, timeout=10) as response:
        return response.read()


def test(root):
    exe = root / "bin" / binary
    report = json.loads(subprocess.check_output([exe, "export", "examples/java-project"], cwd=root))
    assert report["metrics"]["dependencies"] == 10
    assert len(report["cycles"]) == 1
    proc = subprocess.Popen([exe, "serve", "examples/Orbit", "--port", "50909"], cwd=root)
    try:
        for _ in range(40):
            try:
                assert json.loads(request("/api/health"))["pid"] == proc.pid
                break
            except OSError:
                time.sleep(0.25)
        else:
            raise RuntimeError("server failed to start")
        assert b"CodeAtlas" in request("/")
        for index, count in enumerate([12, 9, 5]):
            data = json.loads(request("/api/analyze/" + str(index), True))
            assert len(data["graph"]["nodes"]) == count
    finally:
        proc.terminate()
        proc.wait(timeout=10)
    if windows:
        for action in ["start", "stop"]:
            cmd = ["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass",
                   "-File", "scripts/" + action + ".ps1", "-Port", "50909"]
            subprocess.run(cmd + (["-NoBrowser"] if action == "start" else []), check=True, cwd=root)


with tempfile.TemporaryDirectory() as temp:
    stage = Path(temp) / "build" / name
    (stage / "bin").mkdir(parents=True)
    shutil.copy2(Path("target/release") / binary, stage / "bin")
    shutil.copytree("frontend/dist", stage / "frontend/dist")
    for folder in ("Orbit", "java-project", "Dispatch"):
        shutil.copytree(Path("examples") / folder, stage / "examples" / folder)
    if windows:
        (stage / "scripts").mkdir()
        for file in ["CodeAtlas.cmd", "Stop CodeAtlas.cmd", "scripts/start.ps1", "scripts/stop.ps1"]:
            shutil.copy2(file, stage / file)
    (stage / "THIRD-PARTY.txt").write_text(notices(), encoding="utf8")
    shutil.copy2("docs/INSTALL.md", stage / "INSTALL.md")
    archive = Path(shutil.make_archive(str(out / name), "zip" if windows else "gztar", stage.parent, name))
    installed = Path(temp) / "clean install"
    shutil.unpack_archive(archive, installed)
    test(installed / name)
    sha = hashlib.sha256(archive.read_bytes()).hexdigest()
    (out / (archive.name + ".sha256")).write_text(sha + "  " + archive.name + "\n", encoding="ascii")
    print("Verified", archive.name, sha)
