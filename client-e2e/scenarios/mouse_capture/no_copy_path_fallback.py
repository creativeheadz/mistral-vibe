"""A terminal that ignores OSC 52 with no copy path left turns mouse capture off, with a one-time notice."""

from __future__ import annotations

from e2e.app_server.scenario import Timeline, take_snapshot

# VTE-based terminals ignore OSC 52; the harness's SSH_TTY leaves no native tool either.
env = {"VTE_VERSION": "7600"}

mouse_tracking = False
timeline: Timeline = [take_snapshot()]
screen_contains = ("Mouse capture is off", "Ctrl+Shift+C", "Ctrl+Shift+V")
