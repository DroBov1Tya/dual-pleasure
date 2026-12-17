//! HidHide, driven through its command-line tool.
//!
//! Hiding a pad makes games see only its virtual mirror, which avoids double input. The app
//! registers itself as allowed, so it still sees the pad. HidHide's configuration needs the
//! app to run as administrator.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, bail};
use dp_protocol::system::DriverState;

pub struct HidHide {
    cli: Option<PathBuf>,
}

impl HidHide {
    pub fn detect() -> Self {
        if !cfg!(windows) {
            return Self { cli: None };
        }
        let roots = [std::env::var_os("ProgramFiles").map(PathBuf::from), Some(PathBuf::from(r"C:\Program Files"))];
        let cli = roots
            .into_iter()
            .flatten()
            .map(|root| root.join(r"Nefarius Software Solutions\HidHide\x64\HidHideCLI.exe"))
            .find(|p| p.exists());
        Self { cli }
    }

    pub fn status(&self) -> DriverState {
        match (&self.cli, cfg!(windows)) {
            (_, false) => DriverState::Unsupported,
            (Some(_), true) => DriverState::Ready,
            (None, true) => DriverState::Missing,
        }
    }

    /// Read back the committed driver configuration, not the CLI's pending changes.
    fn state(&self) -> Result<String> {
        self.run(&["--cloak-state", "--dev-list", "--inv-state"])
    }

    /// Only remove entries we added ourselves. Windows may assign a different
    /// instance to the same controller when it moves between USB ports.
    pub fn hide(&self, instance: &str, owned: &mut std::collections::HashSet<String>) -> Result<()> {
        let before = self.state()?;
        if !before.lines().any(|l| l.trim() == "--inv-off") {
            bail!("Disable inverse application mode in HidHide first");
        }
        let exe = std::env::current_exe().context("finding our own executable")?;
        self.run(&["--app-reg", &exe.to_string_lossy(), "--cloak-on", "--dev-hide", instance])?;
        if !listed(&before, instance) {
            owned.insert(instance.to_owned());
        }
        let after = self.state()?;
        if !after.lines().any(|l| l.trim() == "--cloak-on") || !listed(&after, instance) {
            bail!("HidHide did not confirm device hiding. Check permissions and restart the game");
        }
        Ok(())
    }

    pub fn check_native_access(&self, instance: &str) -> Result<()> {
        if self.cli.is_some() {
            let state = self.state()?;
            if listed(&state, instance) && state.lines().any(|l| l.trim() == "--cloak-on") {
                bail!("This controller is still listed in HidHide. Check its visibility before starting the game");
            }
        }
        Ok(())
    }

    pub fn unhide(&self, instance: &str) -> Result<()> {
        self.run(&["--dev-unhide", instance])?;
        if listed(&self.state()?, instance) {
            bail!("HidHide still lists this controller");
        }
        Ok(())
    }

    fn run(&self, args: &[&str]) -> Result<String> {
        let Some(cli) = &self.cli else { bail!("HidHide is not installed") };
        let mut command = Command::new(cli);
        command.args(args);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let output = command.output().context("running HidHideCLI")?;
        // The CLI can report a rejected command on stderr with a zero exit status.
        if !output.status.success() || !output.stderr.is_empty() {
            let err = String::from_utf8_lossy(&output.stderr).replace('\0', "");
            bail!("HidHideCLI {} failed: {}", args.join(" "), err.trim());
        }
        Ok(String::from_utf8_lossy(&output.stdout).replace('\0', ""))
    }
}

fn listed(state: &str, instance: &str) -> bool {
    state.lines().any(|line| {
        line.trim()
            .strip_prefix("--dev-hide ")
            .is_some_and(|id| id.trim().trim_matches('"').eq_ignore_ascii_case(instance))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usb_port_change_requires_a_new_hide() {
        let state = r#"--cloak-on
--dev-hide "HID\VID_054C&PID_0CE6&MI_03\7&123&0&0000"
--inv-off"#;
        assert!(listed(state, r"hid\vid_054c&pid_0ce6&mi_03\7&123&0&0000"));
        assert!(!listed(state, r"HID\VID_054C&PID_0CE6&MI_03\7&124&0&0000"));
        assert!(!listed(state, r"HID\VID_054C&PID_0CE6&MI_03\7&123"));
    }
}
