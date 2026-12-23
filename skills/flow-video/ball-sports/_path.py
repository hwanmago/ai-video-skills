"""Lets the ball tools use the general scripts next door, from wherever they are run."""
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parents[1] / "scripts"))
