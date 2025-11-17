use crate::{
    models::{RepoIndex, RepoMod},
    util::{bar, setup_logging, spin},
};
use anyhow::Result;
use indicatif::{MultiProgress, ProgressIterator};
use inquire::MultiSelect;
use rayon::iter::{ParallelBridge, ParallelIterator};
use std::{collections::HashMap, fs, path::PathBuf, sync::mpsc::sync_channel, time::Duration};

pub const REPO_CACHE: &str = "repos_cache.json";

pub fn load_repos() -> Vec<String> {
    serde_json::from_str(&fs::read_to_string("repos.json").unwrap_or("[]".into()))
        .unwrap_or_default()
}

pub fn load_all_repos(multi: &MultiProgress) -> Result<HashMap<String, RepoIndex>> {
    let cache = PathBuf::from(REPO_CACHE);

    if cache.exists() {
        return Ok(serde_json::from_str(&fs::read_to_string(cache)?)?);
    }

    let repos = load_repos();
    let mut result = None;
    let result_ref = &mut result;

    let data = rayon::in_place_scope(|s| -> Result<_> {
        let (tx, rx) = sync_channel(0);
        let pb = bar(multi, repos.len(), "Fetching indexes");
        let iter = repos.iter();
        let pbc = pb.clone();

        s.spawn(move |_| {
            *result_ref = Some(iter.progress_with(pbc).par_bridge().try_for_each(
                |repo| -> Result<()> {
                    let url = format!("{repo}/raw/main/modinfo.json");
                    let res = reqwest::blocking::get(url)?;
                    let data = res.json::<RepoIndex>()?;

                    tx.send((repo.clone(), data)).unwrap();
                    Ok(())
                },
            ));
        });

        pb.finish();
        multi.remove(&pb);

        let pb = bar(multi, repos.len(), "Organizing indexes");
        let mut data = HashMap::new();

        for (repo, index) in rx {
            data.insert(repo, index);
            pb.inc(1);
        }

        pb.finish();
        multi.remove(&pb);

        Ok(data)
    })?;

    fs::write(cache, serde_json::to_string(&data)?)?;

    Ok(data)
}

pub fn install_mods(mods: &Vec<RepoMod>, multi: &MultiProgress) -> Result<()> {
    if mods.is_empty() {
        info!("No mods to install!");

        return Ok(());
    }

    let mods_dir = PathBuf::from("mods");
    let list_path = mods_dir.join("order.txt");
    let mut list = String::new();

    if list_path.exists() {
        list = fs::read_to_string(&list_path)?;
    }

    let mut result = None;
    let result_ref = &mut result;

    rayon::in_place_scope(|s| -> Result<()> {
        // Do this with a tx/rx system to avoid saturating disk IO capacity!

        let (tx, rx) = sync_channel(0);
        let pb = bar(multi, mods.len(), "Downloading mods");
        let iter = mods.iter();
        let pbc = pb.clone();

        s.spawn(move |_| {
            *result_ref = Some(iter.progress_with(pbc).par_bridge().try_for_each(
                |m| -> Result<()> {
                    let url = if let Some(url) = &m.files.exmodz {
                        url
                    } else {
                        m.files
                            .pak
                            .as_ref()
                            .expect("Expected at least one file for mod!")
                    };

                    let name = url
                        .split("/")
                        .last()
                        .expect("Expected a last component of a URL!");

                    let res = reqwest::blocking::get(url)?;
                    let pb = spin(multi, name);

                    pb.enable_steady_tick(Duration::from_millis(200));

                    let data = res.bytes()?;

                    tx.send((name, data)).unwrap();

                    Ok(())
                },
            ));
        });

        pb.finish();
        multi.remove(&pb);

        let pb = bar(multi, mods.len(), "Saving mod files");

        for (name, data) in rx {
            let id = name.trim_end_matches("_P.pak").trim_end_matches(".EXMODZ");
            let path = mods_dir.join(name);

            fs::write(path, &data)?;
            list.push_str(&format!("\n{id}"));
            pb.inc(1);
        }

        pb.finish();
        multi.remove(&pb);

        Ok(())
    })?;

    fs::write(list_path, &list.trim())?;

    Ok(())
}

pub fn browse() -> Result<()> {
    let multi = setup_logging();
    let repos = load_all_repos(&multi)?;

    let avail = repos
        .into_values()
        .flat_map(|it| it.mods)
        .collect::<Vec<_>>();

    let mods = MultiSelect::new("Select mods to install:", avail).prompt()?;

    install_mods(&mods, &multi)?;

    Ok(())
}
