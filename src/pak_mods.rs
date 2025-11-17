use crate::{jsons::merge_jsons, mods::merge_mod, util::bar};
use anyhow::Result;
use indicatif::{MultiProgress, ProgressIterator};
use owo_colors::OwoColorize;
use repak::PakBuilder;
use std::{
    fs::{self, File},
    path::PathBuf,
};

pub fn merge_pak_mod(
    cache: &PathBuf,
    game_files: &PathBuf,
    path: &PathBuf,
    multi: &MultiProgress,
    quiet: bool,
) -> Result<()> {
    let name = path.file_name().unwrap().display().to_string();
    let msg = format!("Extracting PAK mod {}", name.bright_magenta());
    let out = cache.join("extracted").join(&name);

    if out.exists() {
        fs::remove_dir_all(&out)?;
    }

    fs::create_dir_all(&out)?;

    let mut file = File::open(path)?;
    let pak = PakBuilder::new().reader(&mut file)?;
    let mut jsons = Vec::new();
    let files = pak.files();
    let pb = bar(multi, files.len(), msg);

    for item in pak.files().into_iter().progress_with(pb.clone()) {
        let out_path = out.join(&item);

        if let Some(parent) = out_path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)?;
            }
        }

        let mut out_file = File::create(out_path)?;

        pak.read_file(&item, &mut file, &mut out_file)?;

        if item.ends_with(".json") && item.starts_with("data/") {
            jsons.push(item);
        }
    }

    pb.finish();
    multi.remove(&pb);

    merge_mod(cache, game_files, &out, &jsons, multi, quiet)?;
    merge_jsons(cache, game_files, &out, &jsons, multi, quiet)?;

    Ok(())
}
