use crate::model::Profile;
use anyhow::{Context, Result};
use std::{fs, path::Path};

pub fn load_profile(path: impl AsRef<Path>) -> Result<Profile> {
    let path = path.as_ref();

    let content = fs::read_to_string(path)
        .with_context(|| format!("failed to read profile file: {}", path.display()))?;

    let profile: Profile = toml::from_str(&content)
        .with_context(|| format!("failed to parse TOML profile: {}", path.display()))?;

    Ok(profile)
}