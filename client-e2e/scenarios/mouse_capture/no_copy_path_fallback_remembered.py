"""The no-copy-path notice shown in an earlier session stays hidden."""

from __future__ import annotations

import atexit
from pathlib import Path
import shutil
import tempfile

from e2e.app_server.config import MINIMAL_HOME_CONFIG
from e2e.app_server.scenario import Timeline

_home = tempfile.mkdtemp(prefix="e2e_no_copy_path_remembered_")
atexit.register(shutil.rmtree, _home, True)
Path(_home, "config.toml").write_text(MINIMAL_HOME_CONFIG)
Path(_home, "cache.toml").write_text("[clipboard_fallback_hint]\nshown = 1\n")

env = {"VTE_VERSION": "7600", "VIBE_HOME": _home}
mouse_tracking = False
timeline: Timeline = ["x"]
screen_contains = ("> x",)
screen_excludes = ("Mouse capture is off",)
