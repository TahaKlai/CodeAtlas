"""Build an offline viewer for the bundled shop example. No web server required."""
import json
from pathlib import Path
import subprocess
import webbrowser
import sys

here = Path(__file__).resolve().parent
root = here.parent
result = subprocess.check_output(
    ["cargo", "run", "--offline", "--quiet", "--locked", "--", "export",
     "examples/java-project", "--format", "json"], cwd=root)
data = json.loads(result)
template = (here / "viewer.html").read_text(encoding="utf-8-sig")
output = root / "target" / "codeatlas-preview.html"
output.parent.mkdir(exist_ok=True)
output.write_text(template.replace("__REPORT__", json.dumps(data).replace("<", r"\u003c")), encoding="utf-8")
print(output)
if "--no-open" not in sys.argv:
    webbrowser.open(output.as_uri())
