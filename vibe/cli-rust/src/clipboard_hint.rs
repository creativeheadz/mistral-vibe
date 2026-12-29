//! The one-time notice when the no-copy-path fallback turned mouse capture off.

use crate::app::App;
use crate::hints::key;
use crate::utils::cache_store;

const CACHE_SECTION: &str = "clipboard_fallback_hint";
const CACHE_KEY: &str = "shown";

/// The notice as markdown: why capture is off, the native workflow, and how to get Vibe's back.
pub fn text(ssh: bool) -> String {
    let restore = if ssh {
        "A terminal with OSC 52 support (Ghostty, kitty, WezTerm, ...) restores in-app selection and copy."
    } else {
        "Install `wl-clipboard` (Wayland) or `xclip` (X11) and restart Vibe to get in-app selection and `Ctrl+V` paste back."
    };
    format!(
        "**Mouse capture is off: this session had no way to copy to your clipboard.**  \nThis terminal ignores OSC 52 and Vibe has no clipboard tool to copy through, so in-app selection could not reach your clipboard. Vibe leaves selection to your terminal instead: select with the mouse, copy with `{}` and paste with `{}`.  \n{restore}",
        key::CTRL_SHIFT_C,
        key::CTRL_SHIFT_V
    )
}

/// Show the notice once, while the startup box is open, when the fallback turned capture off.
pub fn show(app: &mut App) {
    if !app.session.mouse_capture_fallback
        || !app.session.startup_config.enable_mouse_capture
        || !crate::notices::startup_open(app)
        || cache_store::read_int(CACHE_SECTION, CACHE_KEY).is_some()
    {
        return;
    }
    let ssh = crate::terminal_detect::is_ssh(&crate::terminal_detect::Env);
    crate::notices::warn_markdown(app, &text(ssh));
    cache_store::write_int(CACHE_SECTION, CACHE_KEY, 1);
}
