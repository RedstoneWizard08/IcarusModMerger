use crate::{merge::merge_values, models::RowStruct, util::bar};
use anyhow::Result;
use indicatif::{MultiProgress, ProgressIterator};
use owo_colors::OwoColorize;
use rayon::iter::{ParallelBridge, ParallelIterator};
use std::{fs, path::PathBuf};

pub fn merge_jsons(
    cache: &PathBuf,
    game_files: &PathBuf,
    mod_folder: &PathBuf,
    jsons: &Vec<String>,
    multi: &MultiProgress,
    _quiet: bool,
) -> Result<()> {
    let parent_pb = bar(multi, jsons.len(), "Merging JSONs");

    jsons
        .iter()
        .progress_with(parent_pb.clone())
        .par_bridge()
        .try_for_each(|json| -> Result<()> {
            let file = json.strip_prefix("data/").unwrap();
            let path = mod_folder.join(&json);
            let cache_path = cache.join("output").join(&format!("data/{file}"));

            let file_path = if cache_path.exists() {
                cache_path.clone()
            } else {
                game_files.join(&file)
            };

            if !file_path.exists() {
                fs::copy(path, cache_path)?;
                return Ok(());
            }

            let source = serde_json::from_str::<RowStruct>(&fs::read_to_string(&path)?)?;
            let mut target = serde_json::from_str::<RowStruct>(&fs::read_to_string(&file_path)?)?;

            let msg = format!("Merging {}", file.bright_cyan());
            let fpb = bar(multi, source.rows.len() + source.values.len(), msg);

            for item in source.rows {
                if let Some(existing) = target.rows.iter_mut().find(|it| it.name == item.name) {
                    for (k, v) in item.values {
                        if let Some(t) = existing.values.get_mut(&k) {
                            merge_values(t, v);
                        } else {
                            existing.values.insert(k, v);
                        }
                    }
                } else {
                    target.rows.push(item);
                }

                fpb.inc(1);
            }

            for (k, v) in source.values {
                if let Some(t) = target.values.get_mut(&k) {
                    merge_values(t, v);
                } else {
                    target.values.insert(k, v);
                }

                fpb.inc(1);
            }

            if let Some(parent) = cache_path.parent() {
                if !parent.exists() {
                    fs::create_dir_all(parent)?;
                }
            }

            fpb.finish();
            multi.remove(&fpb);

            fs::write(&cache_path, serde_json::to_string_pretty(&target)?)?;

            Ok(())
        })?;

    parent_pb.finish();
    multi.remove(&parent_pb);

    Ok(())
}
