use crate::{exmodz::merge_exmodz, mods::merge_mod, pak_mods::merge_pak_mod, util::bar};
use anyhow::Result;
use indicatif::MultiProgress;
use owo_colors::OwoColorize;
use std::{fs, path::PathBuf};

pub fn merge_mods(
    cache: &PathBuf,
    game_files: &PathBuf,
    multi: &MultiProgress,
    quiet: bool,
) -> Result<()> {
    let mods_dir = PathBuf::from("mods");
    let list_path = mods_dir.join("order.txt");

    if !list_path.exists() {
        error!("mods/order.txt does not exist!");
        return Ok(());
    }

    let list = fs::read_to_string(&list_path)?;

    let list = list
        .trim()
        .split("\n")
        .filter(|it| !it.starts_with('#'))
        .map(|it| it.to_string())
        .collect::<Vec<_>>();

    let pb = bar(multi, list.len(), "Merging mods");

    for name in &list {
        let path = mods_dir.join(name);
        let pak_path = mods_dir.join(format!("{name}_P.pak"));
        let ez_path = mods_dir.join(format!("{name}.EXMODZ"));

        pb.set_message(format!("Merging mods: {}", name.bright_purple()));

        if !path.exists() {
            if pak_path.exists() {
                merge_pak_mod(cache, game_files, &pak_path, multi, quiet)?;
                pb.inc(1);
                continue;
            } else if ez_path.exists() {
                merge_exmodz(cache, game_files, &ez_path, multi, quiet)?;
                pb.inc(1);
                continue;
            } else {
                warn!("Mod '{name}''s folder does not exist! Skipping...");
                pb.inc(1);
                continue;
            }
        }

        merge_mod(cache, game_files, &path, &Vec::new(), multi, quiet)?;
        pb.inc(1);
    }

    pb.finish();
    multi.remove(&pb);

    Ok(())
}
