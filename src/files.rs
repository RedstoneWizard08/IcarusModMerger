use crate::{config::APP_NAME, util::bar};
use anyhow::Result;
use indicatif::{MultiProgress, ProgressIterator};
use owo_colors::OwoColorize;
use rayon::iter::{ParallelBridge, ParallelIterator};
use repak::PakBuilder;
use std::{
    fs::{self, File},
    path::PathBuf,
};

pub fn extract_game_files(root: &PathBuf, multi: &MultiProgress, rebuild: bool) -> Result<PathBuf> {
    let out_path = PathBuf::from("game_files");

    if out_path.exists() {
        if rebuild {
            fs::remove_dir_all(&out_path)?;
        } else {
            return Ok(out_path);
        }
    }

    let pak_path = root.join(format!("{APP_NAME}/Content/Paks"));
    let pak_path_alt = root.join(format!("{APP_NAME}/Content/Data"));

    let mut paks = fs::read_dir(&pak_path)
        .map(|it| {
            it.filter_map(|it| it.ok())
                .filter_map(|it| {
                    if it.metadata().ok()?.is_file() {
                        Some(it.path())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    paks.extend(
        fs::read_dir(&pak_path_alt)
            .map(|it| {
                it.filter_map(|it| it.ok())
                    .filter_map(|it| {
                        if it.metadata().ok()?.is_file() {
                            Some(it.path())
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default(),
    );

    let pb = bar(multi, paks.len(), "Extracting game data");

    paks.into_iter()
        .progress_with(pb.clone())
        .par_bridge()
        .try_for_each(|path| -> Result<()> {
            let name = path.file_name().unwrap().display();
            let msg = format!("Extracting game data: {}", name.bright_magenta());

            pb.set_message(msg);

            let mut file = File::open(path)?;
            let pak = PakBuilder::new().reader(&mut file)?;

            for item in pak.files() {
                if item.ends_with(".json") {
                    let output = out_path.join(&item);

                    if let Some(parent) = output.parent() {
                        if !parent.exists() {
                            fs::create_dir_all(parent)?;
                        }
                    }

                    let mut target = File::create(&output)?;

                    pak.read_file(&item, &mut file, &mut target)?;
                }
            }

            Ok(())
        })?;

    pb.finish();
    multi.remove(&pb);

    Ok(out_path)
}

pub fn flush_cache() -> Result<PathBuf> {
    let cache_dir = PathBuf::from("merge_cache");

    if cache_dir.exists() {
        fs::remove_dir_all(&cache_dir)?;
    }

    fs::create_dir_all(&cache_dir)?;

    Ok(cache_dir)
}
