//! What the window may ask of the engine. Each command is a thin call; errors come back as
//! text the window shows.

pub mod controllers;
pub mod settings;
pub mod system;

/// A command's error, as the window receives it.
pub type CommandResult<T> = Result<T, String>;

pub fn text(err: anyhow::Error) -> String {
    format!("{err:#}")
}
