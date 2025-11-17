use crate::{exmod::merge_exmod, jsons::merge_jsons, util::bar};
use anyhow::Result;
use indicatif::MultiProgress;
use owo_colors::OwoColorize;
use std::{fs, path::PathBuf};
use walkdir::WalkDir;

pub fn merge_mod(
    cache: &PathBuf,
    game_files: &PathBuf,
    path: &PathBuf,
    ignore: &Vec<String>,
    multi: &MultiProgress,
    quiet: bool,
) -> Result<()> {
    let name = path.file_name().unwrap().display();
    let mut jsons = Vec::new();
    let msg = format!("Merging: {}", name.bright_magenta());

    let files = WalkDir::new(&path)
        .into_iter()
        .filter_map(|it| it.ok())
        .filter_map(|it| {
            if it.metadata().ok()?.is_file() {
                Some(it.path().to_path_buf())
            } else {
                None
            }
        })
        .collect::<Vec<_>>();

    let pb = bar(multi, files.len(), msg);

    for file in files {
        if file.extension().unwrap().to_ascii_lowercase() == "exmod" {
            merge_exmod(cache, game_files, &file, multi)?;
        } else {
            let stripped = file.strip_prefix(&path)?;

            if ignore.contains(&stripped.display().to_string()) {
                pb.inc(1);
                continue;
            }

            if stripped.display().to_string().starts_with("data/")
                && stripped.extension().unwrap() == "json"
            {
                jsons.push(stripped.display().to_string());
                pb.inc(1);
                continue;
            }

            let new_path = cache.join("output").join(stripped);

            if let Some(parent) = new_path.parent() {
                if !parent.exists() {
                    fs::create_dir_all(parent)?;
                }
            }

            if new_path.exists() && !quiet {
                warn!(
                    "Conflict in files at '{}' - replacing with version from {name}!",
                    stripped.display()
                );
            }

            fs::copy(file, new_path)?;
        }

        pb.inc(1);
    }

    pb.finish();
    multi.remove(&pb);

    merge_jsons(cache, game_files, &path, &jsons, multi, quiet)?;

    Ok(())
}
