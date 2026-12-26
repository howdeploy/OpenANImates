"""Restore the original game-room scene using only the Python standard library."""
import gzip
import hashlib
from pathlib import Path
import tempfile

ROOT = Path(__file__).resolve().parent
DEST = ROOT / "src/desktop/game/assets/studio.glb"
SIZE = 184332368
SHA = "f2c27047f916e16a8c1fdc063d5d0d28de763f29b2245f17979194f50c340bbd"


def verify(path):
    with path.open("rb") as source:
        digest = hashlib.sha256()
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
    if path.stat().st_size != SIZE or digest.hexdigest() != SHA:
        raise ValueError(f"Unexpected scene in {path}. Preserve local edits before retrying.")


def restore():
    if DEST.exists():
        verify(DEST)
        return
    with tempfile.TemporaryDirectory(dir=DEST.parent) as directory:
        tmp = Path(directory) / "studio.glb"
        with tmp.open("wb") as output:
            for index in range(4):
                with gzip.open(ROOT / "scene" / f"studio.{index}.gz", "rb") as source:
                    for block in iter(lambda: source.read(1024 * 1024), b""):
                        if output.tell() + len(block) > SIZE:
                            raise ValueError("Scene exceeds expected size")
                        output.write(block)
        verify(tmp)
        DEST.hardlink_to(tmp)


if __name__ == "__main__":
    restore()
    print("Verified studio.glb", SHA)

