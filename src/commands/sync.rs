use std::{collections::HashSet, env, path::Path, sync::Arc, time::Duration};

use crate::schema::{COLLECTION_FILE, Collection, Source};
use anyhow::Result;
use clap::Parser;
use colored::Colorize;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use tokio::task::JoinSet;

#[derive(Debug, Parser)]
pub struct Args {
    /// Number of concurrent tasks to work on
    #[arg(short, long, default_value = "4")]
    threads: usize,
}

pub async fn run(args: &Args) -> Result<()> {
    let directory = env::current_dir()?;
    let tasks = collect_tasks(&directory)?;

    let mut join_set = JoinSet::new();

    let progress_container = Arc::new(MultiProgress::new());
    let progress = Arc::new(progress_container.add(ProgressBar::new(tasks.len() as u64)));
    let style = ProgressStyle::with_template("[{elapsed_precise}] {wide_bar} {pos:>4}/{len:4}")?;
    progress.set_style(style);
    progress.enable_steady_tick(Duration::from_millis(500));

    for task in tasks {
        while join_set.len() >= args.threads {
            join_set.join_next().await;
        }

        let directory = directory.clone();
        let progress = progress.clone();
        let progress_container = progress_container.clone();

        join_set.spawn(async move {
            let spinner = progress_container.insert_before(&progress, ProgressBar::new_spinner());
            spinner.set_style(ProgressStyle::with_template("{spinner} {prefix} {msg}").unwrap());
            spinner.set_prefix("[LOADING]".blue().to_string());
            spinner.enable_steady_tick(Duration::from_millis(100));
            spinner.set_message(task.title());

            match task.execute(&directory).await {
                Ok(_) => spinner.set_prefix("[FINISHED]".green().to_string()),
                Err(_) => spinner.set_prefix("[FAILED]".red().to_string()),
            }

            spinner.finish();
            progress.inc(1);
        });
    }

    join_set.join_all().await;
    progress.finish();
    Ok(())
}

enum SyncTask {
    Track(Source),
    Cover(Source),
}

impl SyncTask {
    fn title(&self) -> String {
        match self {
            Self::Track(source) => format!("{} (Track) - {}", source.title, source.artist),
            Self::Cover(source) => format!("{} (Cover) - {}", source.release, source.artist),
        }
    }

    async fn execute(&self, directory: &Path) -> Result<()> {
        match self {
            Self::Track(source) => source.download_and_set_metadata(directory).await,
            Self::Cover(source) => source.download_cover(directory).await,
        }
    }
}

fn collect_tasks(directory: &Path) -> Result<Vec<SyncTask>> {
    let collection_path = directory.join(COLLECTION_FILE);
    let collection = Collection::read_from_path(&collection_path)?;
    let sources = collection.compile_sources();

    let mut seen_releases = HashSet::new();
    let tasks = sources
        .iter()
        .flat_map(|source| -> Vec<SyncTask> {
            let mut tasks = match source.has_local_file(directory) {
                false => vec![SyncTask::Track(source.clone())],
                true => vec![],
            };

            let unknown_release =
                seen_releases.insert((source.artist.clone(), source.release.clone()));
            let has_cover = source.has_local_file(directory);

            if unknown_release && !has_cover {
                tasks.push(SyncTask::Cover(source.clone()));
            }

            tasks
        })
        .collect();

    Ok(tasks)
}
