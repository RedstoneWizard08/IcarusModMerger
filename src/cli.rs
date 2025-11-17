use crate::{
    config::APP_NAME,
    files::{extract_game_files, flush_cache},
    merger::merge_mods,
    pak::build_final_pak,
    steam::find_game,
    util::setup_logging,
};
use anyhow::Result;
use clap::{Args, Parser, Subcommand};

#[derive(Debug, Clone, Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Clone, Subcommand)]
pub enum Commands {
    /// Install your mods into the game.
    Install(InstallCommand),

    /// Browse for new mods!
    Browse,
}

#[derive(Debug, Clone, Args)]
pub struct InstallCommand {
    /// The name of the final PAK file to generate (in the game's mods folder).
    #[arg(default_value = "Merged_Mod_P.pak")]
    pub pak_name: String,

    /// Whether to suppress warning messages.
    #[arg(short, long)]
    pub quiet: bool,

    /// Whether to forcefully rebuild the game files cache.
    #[arg(short, long)]
    pub rebuild: bool,
}

pub trait CommandExec {
    fn run(self) -> Result<()>;
}

impl CommandExec for InstallCommand {
    fn run(self) -> Result<()> {
        let multi = setup_logging();
        let root = find_game()?;
        let game_files = extract_game_files(&root, &multi, self.rebuild)?;
        let cache = flush_cache()?;
        let output_dir = root.join(format!("{APP_NAME}/Content/Paks/mods"));

        merge_mods(&cache, &game_files, &multi, self.quiet)?;
        build_final_pak(&cache, &output_dir, self.pak_name, &multi)?;

        info!("All done!");

        Ok(())
    }
}

impl Cli {
    pub fn run(self) -> Result<()> {
        match self.command {
            Commands::Install(cmd) => cmd.run(),
            Commands::Browse => crate::repos::browse(),
        }
    }
}
