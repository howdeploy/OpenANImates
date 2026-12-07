"""Local animation preview server. Pass --model and --three (or set env vars)."""
import argparse
import os
import shutil
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

here = Path(__file__).resolve().parent
repo = here.parent.parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument(
    "--model",
    type=Path,
    default=Path(os.environ["OPENANIMATES_PREVIEW_MODEL"]) if "OPENANIMATES_PREVIEW_MODEL" in os.environ else None,
    help="Path to primary humanoid .glb/.vrm model (or set OPENANIMATES_PREVIEW_MODEL)",
)
parser.add_argument(
    "--second-model",
    type=Path,
    default=Path(os.environ["OPENANIMATES_PREVIEW_SECOND_MODEL"]) if "OPENANIMATES_PREVIEW_SECOND_MODEL" in os.environ else None,
    help="Optional path to second humanoid .glb/.vrm model for avatar-change preview",
)
parser.add_argument(
    "--three",
    type=Path,
    default=Path(os.environ["OPENANIMATES_PREVIEW_THREE"]) if "OPENANIMATES_PREVIEW_THREE" in os.environ else None,
    help="Path to local Three.js r172 package directory (or set OPENANIMATES_PREVIEW_THREE)",
)
parser.add_argument("--port", type=int, default=8731)
args = parser.parse_args()
if args.model is None or args.three is None:
    parser.error("Provide --model and --three (or set OPENANIMATES_PREVIEW_MODEL and OPENANIMATES_PREVIEW_THREE)")
files = {
    "/": (here / "index.html", "text/html; charset=utf-8"),
    "/preview.js": (here / "preview.js", "text/javascript"),
    "/style.css": (here / "style.css", "text/css"),
    "/motion.json": (repo / "src/desktop/open_window.json", "application/json"),
    "/model.glb": (args.model, "model/gltf-binary"),
}
if args.second_model is not None and args.second_model.is_file():
    files["/second.glb"] = (args.second_model, "model/gltf-binary")
for module in ("build/three.module.js", "build/three.core.js", "examples/jsm/loaders/GLTFLoader.js",
               "examples/jsm/utils/BufferGeometryUtils.js", "examples/jsm/controls/OrbitControls.js"):
    files["/three/" + module] = (args.three / module, "text/javascript")
for path, _ in files.values():
    if not path.is_file():
        parser.error(f"Missing file: {path}")


class Preview(BaseHTTPRequestHandler):
    def do_GET(self):
        resource = files.get(urlsplit(self.path).path)
        if resource is None:
            self.send_error(404)
            return
        path, mime = resource
        with path.open("rb") as stream:
            self.send_response(200)
            self.send_header("Content-Type", mime)
            self.send_header("Content-Length", str(path.stat().st_size))
            self.end_headers()
            try:
                shutil.copyfileobj(stream, self.wfile)
            except (BrokenPipeError, ConnectionResetError):
                pass


with ThreadingHTTPServer(("127.0.0.1", args.port), Preview) as server:
    print(f"OpenANImates animation preview: http://127.0.0.1:{server.server_port}/", flush=True)
    server.serve_forever()
