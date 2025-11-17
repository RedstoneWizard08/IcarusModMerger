use crate::{
    merge::merge_values,
    models::{ExMod, RowStruct},
    util::bar,
};
use anyhow::Result;
use indicatif::{MultiProgress, ProgressIterator};
use owo_colors::OwoColorize;
use rayon::iter::{ParallelBridge, ParallelIterator};
use std::{fs, path::PathBuf};

pub fn merge_exmod(
    cache: &PathBuf,
    game_files: &PathBuf,
    exmod: &PathBuf,
    multi: &MultiProgress,
) -> Result<()> {
    let exmod_info = serde_json::from_str::<ExMod>(&fs::read_to_string(&exmod)?)?;
    let msg = format!("Merging EXMOD {}", exmod_info.name.bright_magenta());
    let rpb = bar(multi, exmod_info.rows.len(), msg);

    exmod_info
        .rows
        .into_iter()
        .progress_with(rpb.clone())
        .par_bridge()
        .try_for_each(|row| -> Result<()> {
            let file = row.current_file.replace("-", "/");

            if file == "EndOfMod" {
                // Ignore it
                return Ok(());
            }

            let cache_path = cache.join("output").join(&format!("data/{file}"));

            let file_path = if cache_path.exists() {
                cache_path.clone()
            } else {
                game_files.join(&file)
            };

            if !file_path.exists() {
                warn!(
                    "Cannot merge into non-existent file {}! Skipping...",
                    file_path.display()
                );

                rpb.inc(1);
                return Ok(());
            }

            let mut content = serde_json::from_str::<RowStruct>(&fs::read_to_string(&file_path)?)?;
            let msg = format!("Merging {}", file.bright_cyan());
            let fpb = bar(multi, row.file_items.len(), msg);

            for item in row.file_items {
                if let Some(existing) = content.rows.iter_mut().find(|it| it.name == item.name) {
                    for (k, v) in item.values {
                        if let Some(t) = existing.values.get_mut(&k) {
                            merge_values(t, v);
                        } else {
                            existing.values.insert(k, v);
                        }
                    }
                } else {
                    content.rows.push(item);
                }

                fpb.inc(1);
            }

            fpb.finish();
            multi.remove(&fpb);

            if let Some(parent) = cache_path.parent() {
                if !parent.exists() {
                    fs::create_dir_all(parent)?;
                }
            }

            fs::write(&cache_path, serde_json::to_string_pretty(&content)?)?;

            Ok(())
        })?;

    rpb.finish();
    multi.remove(&rpb);

    Ok(())
}
