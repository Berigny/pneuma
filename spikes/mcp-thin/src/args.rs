//! The command line: `--vault DIR`, required; `--keys DIR`, the key store's
//! folder, by default the vault folder's sibling `<name>.keys`;
//! `--client NAME`, the client the server serves, `desktop` by default or
//! `claude-code` or `codex-cli`; `--shared`, for open chats of any client to
//! take turns with the vault; and `--log LEVEL`, by default `warn`. `hook --vault DIR`
//! is read by [`crate::hook`].

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use pneuma_capture::Client;
use tracing::Level;

use crate::held::CLIENT;

/// What the server is told to open, and how much it logs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Args {
    /// The vault folder and its key store's folder.
    pub paths: Paths,
    /// The most verbose level written to standard error.
    pub level: Level,
    /// The client whose read scope recall and `get` use, and whose
    /// records `capture_answer` writes.
    pub client: Client,
    /// Whether open chats take turns with one vault, whichever client each
    /// is in (`--shared`).
    pub shared: bool,
}

/// The vault folder and the key store's folder, which lies outside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paths {
    /// The vault folder.
    pub vault: PathBuf,
    /// The key store's folder.
    pub keys: PathBuf,
}

/// How the command line was read: the arguments, a request for the usage
/// line, or what is wrong with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read {
    /// Run with these.
    Run(Args),
    /// `--help` or `-h`.
    Help,
    /// A usage error, with its reason.
    Usage(String),
}

/// The usage line.
pub const USAGE: &str = "usage: pneuma-mcp-thin --vault DIR [--keys DIR] [--client desktop|claude-code|codex-cli] [--shared] [--log error|warn|info|debug|trace]\n       pneuma-mcp-thin hook [--client codex-cli] --vault DIR";

/// The level a name gives.
pub fn level_of(name: &str) -> Option<Level> {
    match name {
        "error" => Some(Level::ERROR),
        "warn" => Some(Level::WARN),
        "info" => Some(Level::INFO),
        "debug" => Some(Level::DEBUG),
        "trace" => Some(Level::TRACE),
        _ => None,
    }
}

/// The key store's folder when none is given: `<vault>.keys` beside the
/// vault folder, never inside it. None for a vault path with no last name.
pub fn default_keys(vault: &Path) -> Option<PathBuf> {
    let name = vault.file_name()?;
    let mut keys = name.to_os_string();
    keys.push(".keys");
    Some(vault.with_file_name(keys))
}

/// Read the arguments after the program's name.
pub fn read(args: impl IntoIterator<Item = OsString>) -> Read {
    let mut vault = None;
    let mut keys = None;
    let mut level = Level::WARN;
    let mut client = None;
    let mut shared = false;
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        let flag = arg.to_string_lossy().into_owned();
        if flag == "--help" || flag == "-h" {
            return Read::Help;
        }
        if flag == "--shared" {
            shared = true;
            continue;
        }
        let Some(value) = it.next() else {
            return Read::Usage(format!("{flag} needs a value"));
        };
        match flag.as_str() {
            "--vault" if vault.is_none() => vault = Some(PathBuf::from(value)),
            "--keys" if keys.is_none() => keys = Some(PathBuf::from(value)),
            "--log" => match level_of(&value.to_string_lossy()) {
                Some(l) => level = l,
                None => return Read::Usage("--log takes error, warn, info, debug or trace".into()),
            },
            "--client" if client.is_none() => match value.to_str() {
                Some("desktop") => client = Some(Client::Desktop),
                Some("codex-cli") => client = Some(Client::CodexCli),
                Some("claude-code") => client = Some(Client::ClaudeCode),
                _ => return Read::Usage("--client takes desktop, claude-code or codex-cli".into()),
            },
            "--vault" | "--keys" | "--client" => return Read::Usage(format!("{flag} given twice")),
            _ => return Read::Usage(format!("unknown argument {flag}")),
        }
    }
    let Some(vault) = vault.filter(|v| !v.as_os_str().is_empty()) else {
        return Read::Usage("--vault DIR is required; the server never picks a folder".into());
    };
    let Some(keys) = keys.or_else(|| default_keys(&vault)) else {
        return Read::Usage("--vault names no folder".into());
    };
    Read::Run(Args {
        paths: Paths { vault, keys },
        level,
        client: client.unwrap_or(CLIENT),
        shared,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(args: &[&str]) -> Read {
        read(args.iter().map(OsString::from))
    }

    #[test]
    fn a_vault_is_required_and_the_keys_default_beside_it() {
        assert!(matches!(of(&[]), Read::Usage(_)));
        assert!(matches!(of(&["--vault", ""]), Read::Usage(_)));
        assert!(matches!(of(&["--log", "trace"]), Read::Usage(_)));
        let Read::Run(a) = of(&["--vault", "/x/trial"]) else {
            panic!("not run");
        };
        assert_eq!(a.paths.keys, PathBuf::from("/x/trial.keys"));
        assert_eq!(a.level, Level::WARN);
        assert_eq!(a.client, Client::Desktop);
        assert!(matches!(of(&["--vault", "/"]), Read::Usage(_)));
    }

    #[test]
    fn each_flag_is_read_once() {
        let Read::Run(a) = of(&["--log", "trace", "--keys", "/k", "--vault", "/v"]) else {
            panic!("not run");
        };
        assert_eq!(a.paths.keys, PathBuf::from("/k"));
        assert_eq!(a.paths.vault, PathBuf::from("/v"));
        assert_eq!(a.level, Level::TRACE);
        for twice in [
            &["--vault", "/v", "--vault", "/w"][..],
            &["--vault", "/v", "--keys", "/k", "--keys", "/l"][..],
        ] {
            let Read::Usage(why) = of(twice) else {
                panic!("not refused: {twice:?}");
            };
            assert!(why.ends_with("given twice"), "{why}");
        }
        assert!(matches!(
            of(&["--vault", "/v", "--log", "loud"]),
            Read::Usage(_)
        ));
        let Read::Run(a) = of(&["--client", "claude-code", "--vault", "/v"]) else {
            panic!("not run");
        };
        assert_eq!(a.client, Client::ClaudeCode);
        assert!(!a.shared);
        let Read::Run(a) = of(&["--shared", "--vault", "/v"]) else {
            panic!("not run");
        };
        assert!(a.shared);
        for bad in [
            &["--vault", "/v", "--client", "cursor"][..],
            &[
                "--vault", "/v", "--client", "desktop", "--client", "desktop",
            ][..],
        ] {
            assert!(matches!(of(bad), Read::Usage(_)), "{bad:?}");
        }
        assert!(matches!(
            of(&["--vault", "/v", "--other", "x"]),
            Read::Usage(_)
        ));
        assert!(matches!(of(&["--vault"]), Read::Usage(_)));
        assert_eq!(of(&["--vault", "/v", "-h"]), Read::Help);
        assert_eq!(of(&["--help"]), Read::Help);
    }

    #[test]
    fn levels_by_name() {
        for (name, level) in [
            ("error", Level::ERROR),
            ("warn", Level::WARN),
            ("info", Level::INFO),
            ("debug", Level::DEBUG),
            ("trace", Level::TRACE),
        ] {
            assert_eq!(level_of(name), Some(level));
        }
        assert_eq!(level_of("TRACE"), None);
    }
}
