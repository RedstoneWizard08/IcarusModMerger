use crate::{config::{APP_NAME, PAK_VERSION}, util::bar};
use anyhow::Result;
use indicatif::{MultiProgress, ProgressIterator};
use rayon::iter::{ParallelBridge, ParallelIterator};
use repak::PakBuilder;
use std::{
    fs::{self, File},
    path::PathBuf,
    sync::mpsc::sync_channel,
};
use walkdir::WalkDir;

pub fn build_final_pak(
    cache: &PathBuf,
    mods_dir: &PathBuf,
    name: impl AsRef<str>,
    multi: &MultiProgress,
) -> Result<()> {
    let name = name.as_ref();
    let mut file = File::create(mods_dir.join(name))?;

    let mut pak = PakBuilder::new().writer(
        &mut file,
        PAK_VERSION,
        format!("../../../{APP_NAME}/Content/"),
        None,
    );

    let dir = cache.join("output");

    let files = WalkDir::new(&dir)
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

    let iter = files.iter();
    let mut result = None;
    let result_ref = &mut result;

    rayon::in_place_scope(|s| -> Result<()> {
        let (tx, rx) = sync_channel(0);
        let eb = pak.entry_builder();
        let pb = bar(multi, files.len(), "Packing files");
        let pbc = pb.clone();

        s.spawn(move |_| {
            *result_ref = Some(iter.progress_with(pbc).par_bridge().try_for_each(
                |p| -> Result<()> {
                    let name = p.strip_prefix(&dir)?;
                    let name = name.display().to_string();

                    let entry = eb.build_entry(true, fs::read(&p)?)?;

                    tx.send((name, entry)).unwrap();
                    Ok(())
                },
            ));
        });

        pb.finish();
        multi.remove(&pb);

        let pb = bar(multi, files.len(), "Writing PAK");

        for (path, entry) in rx {
            pak.write_entry(path, entry)?;
            pb.inc(1);
        }

        pb.finish();
        multi.remove(&pb);

        Ok(())
    })?;

    info!("Writing merged PAK index...");

    pak.write_index()?;

    Ok(())
}
