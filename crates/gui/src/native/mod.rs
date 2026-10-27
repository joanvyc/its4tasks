//! The native app's own parts. The first time it starts it asks where the
//! board is (`shell`): on a server, signed in through the browser
//! (`oauth`), or a local board, served in-process from a SQLite file
//! (`local`). The answer is remembered (`config`). `its4tasks --get-board`
//! prints that board instead of showing it (`cli`). `its4tasks
//! --install-desktop` adds it to the user's menu (`desktop`).

pub mod cli;
pub mod config;
pub mod desktop;
pub mod local;
pub mod oauth;
pub mod shell;
