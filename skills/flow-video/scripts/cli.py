"""Shared command line behaviour: plain messages instead of tracebacks."""
import sys
from pathlib import Path


class InputError(Exception):
    """Something the user gave is missing or wrong. The message says what."""


def new_file(out, *inputs):
    """Refuse to write over something being read, or into a folder that is not there."""
    if not Path(out).resolve().parent.is_dir():
        raise InputError(f"cannot write {out}: its folder does not exist")
    for path in inputs:
        if Path(out).resolve() == Path(path).resolve():
            raise InputError(f"write to a new file; {path} is one of the inputs")


def run(main):
    try:
        sys.exit(main() or 0)
    except InputError as e:
        print(f"error: {e}", file=sys.stderr)
        sys.exit(2)
