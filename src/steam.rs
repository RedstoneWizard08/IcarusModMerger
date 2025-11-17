use crate::{
    config::{APP_ID, APP_NAME},
    models::LibraryFolder,
};
use anyhow::Result;
use owo_colors::OwoColorize;
use std::{collections::HashMap, env, fs, path::PathBuf};

pub fn get_lib_folders() -> Result<HashMap<String, LibraryFolder>> {
    let index_path =
        PathBuf::from(env::var("HOME")?).join(".local/share/Steam/steamapps/libraryfolders.vdf");

    let index = keyvalues_serde::from_str(&fs::read_to_string(index_path)?)?;

    Ok(index)
}

pub fn find_game() -> Result<PathBuf> {
    let index = get_lib_folders()?;

    let folder = PathBuf::from(
        index
            .into_values()
            .find(|it| it.apps.contains_key(APP_ID))
            .expect("Failed to find library folder for ICARUS!")
            .path,
    );

    let root = folder.join(format!("steamapps/common/{APP_NAME}"));

    if !root.exists() {
        error!("Game path ({}) does not exist!", root.display());
    } else {
        info!("Found {APP_NAME} at {}", root.display().bright_yellow());
    }

    Ok(root)
}
