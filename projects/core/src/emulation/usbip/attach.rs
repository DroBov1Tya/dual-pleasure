//! usbip-win2, driven through its command-line tool: attach our local server's device to
//! Windows, and detach it again.

use std::path::PathBuf;
use std::process::Command;

pub const DOWNLOAD: &str = "https://github.com/vadimgrn/usbip-win2/releases";

pub struct Usbip {
    exe: PathBuf,
}

impl Usbip {
    pub fn detect() -> Option<Self> {
        if !cfg!(windows) {
            return None;
        }
        let roots = [std::env::var_os("ProgramFiles").map(PathBuf::from), Some(PathBuf::from(r"C:\Program Files"))];
        roots
            .into_iter()
            .flatten()
            .map(|root| root.join(r"USBip\usbip.exe"))
            .find(|p| p.exists())
            .map(|exe| Self { exe })
    }

    /// Attaches the device `busid` served on `tcp_port`; returns the virtual port it got.
    pub fn attach(&self, tcp_port: u16, busid: &str) -> Result<u32, String> {
        let port = tcp_port.to_string();
        // The TCP port is a global option, before the command; --terse prints only the port.
        let out = self.run(&["-t", &port, "attach", "-r", "127.0.0.1", "-b", busid, "--once", "--terse"])?;
        out.split_whitespace()
            .find_map(|w| w.parse::<u32>().ok())
            .ok_or_else(|| format!("usbip не сообщил номер порта: {}", out.trim()))
    }

    pub fn detach(&self, port: u32) {
        if let Err(err) = self.run(&["detach", "-p", &port.to_string()]) {
            tracing::warn!(%err, port, "could not detach the virtual DualSense");
        }
    }

    fn run(&self, args: &[&str]) -> Result<String, String> {
        let mut command = Command::new(&self.exe);
        command.args(args);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let output = command.output().map_err(|e| format!("usbip не запустился: {e}"))?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        if output.status.success() {
            Ok(stdout)
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(format!("usbip {}: {}", args.join(" "), if stderr.trim().is_empty() { stdout.trim() } else { stderr.trim() }))
        }
    }
}
