use anyhow::Result;
use indicatif::MultiProgress;
use std::{fs::File, path::PathBuf};
use zip::{ZipArchive, read::root_dir_common_filter};

use crate::mods::merge_mod;

pub fn merge_exmodz(
    cache: &PathBuf,
    game_files: &PathBuf,
    path: &PathBuf,
    multi: &MultiProgress,
    quiet: bool,
) -> Result<()> {
    let name = path.file_name().unwrap().display().to_string();
    let file = File::open(path)?;
    let mut arc = ZipArchive::new(file)?;
    let ext = cache.join("extracted").join(name);

    arc.extract_unwrapped_root_dir(&ext, root_dir_common_filter)?;

    merge_mod(cache, game_files, &ext, &Vec::new(), multi, quiet)?;

    Ok(())
}
