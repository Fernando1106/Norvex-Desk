//! What makes this edition Norvex Desk and not RustDesk: name, version, server and updates. It is all kept here, so that taking a
//! new version of the original touches as little code as possible.

use hbb_common::{bail, config, log, ResultType};
use std::time::Duration;

#[cfg(windows)]
pub mod autostart;
#[cfg(windows)]
pub mod update_splash;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub mod wallpaper;

/// The name Windows knows it by: program, service, folders, registry and `norvexdesk://` links. Without a space: the original
/// builds commands, pipes and links from it.
pub const APP_NAME: &str = "NorvexDesk";

/// The name people read.
pub const DISPLAY_NAME: &str = "Norvex Desk";

/// This edition's own version, which `.github/workflows/norvex-release.yml` takes from the tag. Not `crate::VERSION`: that one is
/// the original's, and it is what the other computer is told, to know which functions both of them have.
pub const VERSION: &str = match option_env!("NORVEX_DESK_VERSION") {
    Some(version) => version,
    None => crate::VERSION,
};

/// Where this edition's releases are, and so the only place an update may come from: one from the original's releases would replace
/// Norvex Desk with RustDesk. The release workflow refuses to publish anywhere else.
pub const RELEASES: &str = "https://github.com/Fernando1106/Norvex-Desk";

/// What the tags of our releases start with. The plain ones (`1.5.5`) are the original's.
pub const TAG_PREFIX: &str = "norvex-";

/// The updater. Off in every build but the ones the release workflow publishes, which sets the variable: a copy built by hand has
/// no release behind it.
pub const UPDATES: bool = option_env!("NORVEX_DESK_UPDATES").is_some();

/// How often an installed copy looks for a new version (the first time, shortly after it starts).
pub const UPDATE_INTERVAL: Duration = Duration::from_secs(60 * 60 * 2);

/// Our own server: address and public key (the content of its `id_ed25519.pub`). Empty: RustDesk's public ones.
pub const SERVER: &str = "";
pub const SERVER_KEY: &str = "";

/// Accounts. RustDesk's public servers refuse a connection from someone who has not signed in; with a server of our own they are not
/// needed.
pub const ACCOUNTS: bool = SERVER.is_empty();

/// What an account keeps on its server: the address book, the accessible devices and the notes of a connection.
pub const ADDRESS_BOOK: bool = false;

/// To be called before anything reads the configuration, whose folder is named after the app.
pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();
    let mut defaults = config::DEFAULT_SETTINGS.write().unwrap();
    // Only defaults: each of them can be changed in Settings.
    defaults.insert("allow-auto-update".to_owned(), "Y".to_owned());
    if !SERVER.is_empty() {
        defaults.insert("custom-rendezvous-server".to_owned(), SERVER.to_owned());
        defaults.insert("key".to_owned(), SERVER_KEY.to_owned());
    }
    if !ACCOUNTS {
        config::HARD_SETTINGS
            .write()
            .unwrap()
            .insert("disable-account".to_owned(), "Y".to_owned());
    }
    if !ADDRESS_BOOK {
        config::HARD_SETTINGS
            .write()
            .unwrap()
            .insert("disable-ab".to_owned(), "Y".to_owned());
        config::OVERWRITE_LOCAL_SETTINGS
            .write()
            .unwrap()
            .insert("disable-group-panel".to_owned(), "Y".to_owned());
        config::BUILTIN_SETTINGS
            .write()
            .unwrap()
            .insert("norvex-hide-notes".to_owned(), "Y".to_owned());
    }
    if SERVER.is_empty() {
        // The public servers only take Google, GitHub and Microsoft: asking for a name and a password would lead nowhere
        config::BUILTIN_SETTINGS.write().unwrap().insert(
            "hide-account-password-login".to_owned(),
            "Y".to_owned(),
        );
    }
}

/// GitHub answers this address with a redirect to the page of the latest release (betas and drafts are left out).
pub fn latest_release_url() -> String {
    format!("{RELEASES}/releases/latest")
}

/// For the button in Settings: the page of the new version, nothing if there is none, or `error:` and why. It waits for the network.
/// Unlike the automatic checks it also works in a copy built by hand, as it is the user who asks.
pub fn check_for_update() -> String {
    match crate::common::do_check_software_update() {
        Ok(()) => crate::common::SOFTWARE_UPDATE_URL
            .lock()
            .unwrap()
            .clone(),
        Err(err) => {
            log::error!("Could not check for updates: {err}");
            format!("error:{err}")
        }
    }
}

/// Where the files of a release are, with the final slash.
pub fn release_files_url(tag: &str) -> String {
    format!("{RELEASES}/releases/download/{tag}/")
}

/// Whether these are the first two parts of the path of `RELEASES`.
pub fn is_our_repo(owner: &str, repo: &str) -> bool {
    RELEASES.strip_prefix("https://github.com/") == Some(format!("{owner}/{repo}").as_str())
}

/// `norvex-1.5.6` -> `1.5.6`. The tags of the original are refused.
pub fn version_of_tag(tag: &str) -> ResultType<&str> {
    match tag.strip_prefix(TAG_PREFIX) {
        Some(version) => Ok(version),
        None => bail!("Not a {DISPLAY_NAME} release: {tag}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_only_come_from_our_repository() {
        assert!(RELEASES.starts_with("https://github.com/"));
        assert!(!RELEASES.ends_with('/'));
        assert!(!is_our_repo("rustdesk", "rustdesk"));
        assert!(!is_our_repo("Fernando1106", "Norvex-Files"));
        assert!(is_our_repo("Fernando1106", "Norvex-Desk"));
    }

    #[test]
    fn only_our_tags_have_a_version() {
        assert_eq!(version_of_tag("norvex-1.5.6").ok(), Some("1.5.6"));
        assert!(version_of_tag("1.5.6").is_err());
        assert!(version_of_tag("v1.5.6").is_err());
    }

    #[test]
    fn a_server_comes_with_its_key() {
        assert_eq!(SERVER.is_empty(), SERVER_KEY.is_empty());
    }
}
