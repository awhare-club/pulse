//! Self-update on open: the newest GitHub release, checked against pulse's built-in Ed25519 key
//! before it replaces this exe. Any problem (offline, rate limit, bad signature) skips the update
//! and the test runs on the version already here.

mod download;
mod install;
mod release;
mod signature;
mod version;

pub use install::{clean_up, restart};

use version::Version;

/// What the check found.
pub enum Outcome {
    /// This is the newest version.
    Current(String),
    /// A newer, verified exe is in place; run it instead.
    Installed(String),
    /// Kept this version, and why.
    Skipped(String),
}

/// `progress` gets the share of the download done, from 0 to 1.
pub fn check(current: &str, progress: impl FnMut(f64)) -> Outcome {
    let Some(current) = Version::parse(current) else {
        return Outcome::Skipped("development build".into());
    };
    match update(&current, progress) {
        Ok(Some(version)) => Outcome::Installed(version.to_string()),
        Ok(None) => Outcome::Current(current.to_string()),
        Err(reason) => Outcome::Skipped(reason),
    }
}

fn update(current: &Version, progress: impl FnMut(f64)) -> Result<Option<Version>, String> {
    let latest = release::latest()?;
    if latest.version <= *current {
        return Ok(None);
    }
    let signature = download::small(&latest.signature_url)?;
    let exe = download::exe(&latest.exe_url, progress)?;
    signature::verify(&exe, &signature)?;
    install::replace(&exe)?;
    Ok(Some(latest.version))
}
