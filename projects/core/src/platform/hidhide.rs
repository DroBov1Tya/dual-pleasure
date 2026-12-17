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
        let roots = [
            std::env::var_os("ProgramFiles").map(PathBuf::from),
            Some(PathBuf::from(r"C:\Program Files")),
        ];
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

    pub fn is_available(&self) -> bool {
        self.cli.is_some()
    }

    /// Lets this app see hidden pads and turns hiding on.
    pub fn prepare(&self) -> Result<()> {
        let exe = std::env::current_exe().context("finding our own executable")?;
        self.run(&["--app-reg", &exe.to_string_lossy()])?;
        self.run(&["--cloak-on"])
    }

    pub fn set_hidden(&self, instance_id: &str, hidden: bool) -> Result<()> {
        self.run(&[if hidden { "--dev-hide" } else { "--dev-unhide" }, instance_id])
    }

    fn run(&self, args: &[&str]) -> Result<()> {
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
        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            bail!("HidHideCLI {} failed: {}", args.join(" "), err.trim());
        }
        Ok(())
    }
}
