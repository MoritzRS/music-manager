use std::{env, time::Duration};

use crate::{
    schema::{COLLECTION_FILE, Collection, Source},
    yt_dlp::get_meta_data,
};
use anyhow::Result;
use clap::Parser;
use indicatif::ProgressBar;

#[derive(Debug, Parser)]
pub struct Args {
    /// Overwrite title in meta data
    #[arg(long)]
    title: Option<String>,

    /// Overwrite artist in meta data
    #[arg(long)]
    artist: Option<String>,

    /// Overwrite release/album in meta data
    #[arg(long)]
    release: Option<String>,

    /// Overwrite year in meta data
    #[arg(long)]
    year: Option<u32>,

    /// URL to retrieve data from
    source: String,
}

pub async fn run(args: &Args) -> Result<()> {
    let path = env::current_dir()?.join(COLLECTION_FILE);
    let mut collection = Collection::read_from_path(&path)?;

    let bar = ProgressBar::new_spinner();
    bar.enable_steady_tick(Duration::from_secs_f64(0.1));
    bar.set_message("Fetching Metadata...");

    let meta = get_meta_data(&args.source).await?;
    bar.finish_and_clear();

    let source = Source {
        url: args.source.clone(),
        title: args
            .title
            .clone()
            .or(meta.title.clone())
            .or(meta.track.clone())
            .map(|title| title.trim().to_string())
            .unwrap_or("Unknown".to_string()),
        artist: args
            .artist
            .clone()
            .or(meta.artist)
            .or(meta.creator)
            .or(meta.uploader)
            .or(meta.channel)
            .unwrap_or("Unknown".to_string()),
        release: args
            .release
            .clone()
            .or(meta.album)
            .or(meta.title)
            .or(meta.track)
            .map(|album| album.trim().to_string())
            .unwrap_or("Unknonw".to_string()),
        year: args
            .year
            .or(meta.release_year)
            .or(match meta.upload_date {
                Some(date) => (date[0..4]).parse().ok(),
                _ => None,
            })
            .unwrap_or(1970),
    };

    collection.add_source(source);
    collection.write_to_path(&path)?;
    Ok(())
}
