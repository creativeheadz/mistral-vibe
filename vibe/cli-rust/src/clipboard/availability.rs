//! Whether mouse capture would leave this session no working copy path.

use crate::terminal_detect::{self, EnvSource};

/// The native clipboard tools this platform copies through, in try order.
#[cfg(target_os = "macos")]
pub const NATIVE_TOOLS: &[&str] = &["pbcopy"];
#[cfg(windows)]
pub const NATIVE_TOOLS: &[&str] = &["clip"];
#[cfg(all(unix, not(target_os = "macos")))]
pub const NATIVE_TOOLS: &[&str] = &["wl-copy", "xclip", "xsel"];
#[cfg(not(any(target_os = "macos", windows, unix)))]
pub const NATIVE_TOOLS: &[&str] = &[];

/// Whether capture leaves no copy path: the terminal takes no OSC 52 and no native tool this session would use.
/// Pure over its inputs; `probe` reads the process environment.
pub fn capture_breaks_copy(
    native_tools: &[&str],
    tools_found: &[&str],
    osc52: bool,
    ssh: bool,
    tmux: bool,
) -> bool {
    // tmux forwards copies itself; its own hints cover a broken forward.
    if tmux || osc52 {
        return false;
    }
    // Over SSH the native tools are skipped; OSC 52 was the only copy path.
    if ssh {
        return true;
    }
    native_tools.iter().all(|tool| !tools_found.contains(tool))
}

/// The process-environment verdict, read once at startup.
pub fn probe() -> bool {
    let env = terminal_detect::Env;
    capture_breaks_copy(
        NATIVE_TOOLS,
        &found_tools(),
        !vte(&env),
        terminal_detect::is_ssh(&env),
        crate::tmux::inside(),
    )
}

/// VTE-based terminals (GNOME Terminal and friends) ignore OSC 52.
fn vte(env: &dyn EnvSource) -> bool {
    env.present("VTE_VERSION")
}

/// The native tools present on `PATH`.
fn found_tools() -> Vec<&'static str> {
    let Some(path) = std::env::var_os("PATH") else {
        return Vec::new();
    };
    std::env::split_paths(&path)
        .flat_map(|dir| {
            NATIVE_TOOLS
                .iter()
                .filter_map(move |tool| dir.join(tool).is_file().then_some(*tool))
        })
        .collect()
}
