# SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
# Fork-specific original verification code; see LICENSE-FORK.md.
"""Verify a packed stock Quick Look archive, optionally against its previous contents."""
import argparse
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZIP_STORED, ZipFile


def verify(path: Path, reference: Path | None) -> None:
    with ZipFile(path) as archive:
        entries = archive.infolist()
        names = [entry.filename for entry in entries]
        if not names or names[0] != "preview-key" or len(names) != len(set(names)):
            raise ValueError("missing preview key or duplicate entries")
        if len(names) < 2 or any(not name.endswith("/QuickLook/Thumbnail.png") for name in names[1:]):
            raise ValueError("invalid preview names")
        if any(entry.compress_type not in (ZIP_STORED, ZIP_DEFLATED) for entry in entries):
            raise ValueError("compression not supported by the app")
        for entry in entries:
            if entry.compress_size > entry.file_size:
                raise ValueError(f"{entry.filename} is larger after compression")
        if not any(entry.compress_type == ZIP_DEFLATED for entry in entries[1:]):
            raise ValueError("no compressed Quick Look previews")
        bad_entry = archive.testzip()
        if bad_entry is not None:
            raise ValueError(f"invalid payload: {bad_entry}")
        if reference is not None:
            with ZipFile(reference) as original:
                if names != original.namelist():
                    raise ValueError("entry names or order changed")
                for entry, old in zip(entries, original.infolist()):
                    if archive.read(entry) != original.read(old):
                        raise ValueError(f"payload changed: {entry.filename}")
            if path.stat().st_size >= reference.stat().st_size:
                raise ValueError("the archive did not shrink")
        print(f"{len(entries)} entries, {sum(e.file_size for e in entries):,} payload bytes, "
              f"{path.stat().st_size:,} archive bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--reference", type=Path)
    args = parser.parse_args()
    verify(args.archive, args.reference)
