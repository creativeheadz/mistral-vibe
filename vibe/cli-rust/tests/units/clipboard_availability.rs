//! The no-copy-path verdict: capture falls back only when no copy path survives it.

use vibe_rs::clipboard::availability::capture_breaks_copy;

const TOOLS: &[&str] = &["wl-copy", "xclip", "xsel"];

#[test]
fn osc52_terminal_keeps_capture() {
    assert!(!capture_breaks_copy(TOOLS, &[], true, false, false));
    assert!(!capture_breaks_copy(TOOLS, &[], true, true, false));
}

#[test]
fn tmux_keeps_capture() {
    assert!(!capture_breaks_copy(TOOLS, &[], false, false, true));
    assert!(!capture_breaks_copy(TOOLS, &[], false, true, true));
}

#[test]
fn ssh_without_osc52_falls_back() {
    assert!(capture_breaks_copy(TOOLS, &[], false, true, false));
}

#[test]
fn local_with_a_tool_keeps_capture() {
    assert!(!capture_breaks_copy(TOOLS, &["xclip"], false, false, false));
    assert!(!capture_breaks_copy(
        TOOLS,
        &["wl-copy", "xsel"],
        false,
        false,
        false
    ));
}

#[test]
fn local_without_tools_or_osc52_falls_back() {
    assert!(capture_breaks_copy(TOOLS, &[], false, false, false));
}

#[test]
fn no_native_tools_on_the_platform_falls_back_without_osc52() {
    assert!(capture_breaks_copy(&[], &[], false, false, false));
    assert!(!capture_breaks_copy(&[], &[], true, false, false));
}
