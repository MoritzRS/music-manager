use std::{env, fs::File, path::PathBuf, time::Duration};

use crate::schema::{COLLECTION_FILE, Collection};
use anyhow::Result;
use clap::Parser;
use flate2::{Compression, write::GzEncoder};
use indicatif::ProgressBar;

#[derive(Debug, Parser)]
pub struct Args {
    /// Path of the resulting archive
    output: PathBuf,
}

pub fn run(args: &Args) -> Result<()> {
    let directory = env::current_dir()?;
    let collection = Collection::read_from_path(&directory.join(COLLECTION_FILE))?;
    let sources = collection.compile_sources();

    let spinner = ProgressBar::new_spinner();
    spinner.enable_steady_tick(Duration::from_secs_f64(0.1));
    spinner.set_message("Creating File Bundle...");

    let file = File::create(&args.output)?;
    let encoder = GzEncoder::new(file, Compression::best());
    let mut archive = tar::Builder::new(encoder);

    for (index, source) in sources.iter().enumerate() {
        spinner.set_message(format!(
            "[{}/{}] {}",
            index + 1,
            sources.len(),
            source.title
        ));

        if source.has_local_file(&directory) {
            archive.append_path(source.local_file_path())?;
        }

        if source.has_local_cover(&directory) {
            archive.append_path(source.local_cover_path())?;
        }
    }

    archive.finish()?;
    spinner.finish_and_clear();
    Ok(())
}
