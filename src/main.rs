#[macro_use]
extern crate log;

pub mod cli;
pub mod config;
pub mod exmod;
pub mod exmodz;
pub mod files;
pub mod jsons;
pub mod merge;
pub mod merger;
pub mod models;
pub mod mods;
pub mod pak;
pub mod pak_mods;
pub mod repos;
pub mod steam;
pub mod util;

use crate::cli::Cli;
use anyhow::Result;
use clap::Parser;

pub fn main() -> Result<()> {
    Cli::parse().run()
}
