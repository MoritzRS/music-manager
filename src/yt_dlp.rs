use std::{path::Path, process::Stdio};

use anyhow::Result;
use serde::{Deserialize, Serialize};
use tokio::process::Command;

#[derive(Debug, Serialize, Deserialize)]
pub struct MetaData {
    pub id: Option<String>,

    pub title: Option<String>,
    pub track: Option<String>,

    pub artist: Option<String>,
    pub creator: Option<String>,
    pub uploader: Option<String>,
    pub channel: Option<String>,

    pub album: Option<String>,

    pub release_year: Option<u32>,
    pub upload_date: Option<String>,
}

pub async fn get_meta_data(url: &str) -> Result<MetaData> {
    let output = Command::new("yt-dlp")
        .arg("-J")
        .args(["--default-search", "auto"])
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .await?;

    let json = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let data = serde_json::from_str::<MetaData>(&json)?;
    Ok(data)
}

pub async fn download_file(url: &str, path: &Path) -> Result<()> {
    Command::new("yt-dlp")
        .arg("--quiet")
        .args(["--default-search", "auto_warning"])
        .args(["-f", "bestaudio"])
        .arg("--extract-audio")
        .args(["--audio-format", "mp3"])
        .arg("--no-embed-metadata")
        .arg("--no-embed-thumbnail")
        .args(["--output", path.to_str().unwrap()])
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?
        .wait()
        .await?;
    Ok(())
}

pub async fn download_cover(url: &str, path: &Path) -> Result<()> {
    let extension = path.extension().unwrap();
    let output = path.with_extension("");

    Command::new("yt-dlp")
        .arg("--quiet")
        .arg("--skip-download")
        .arg("--write-thumbnail")
        .args(["--convert-thumbnails", extension.to_str().unwrap()])
        .args(["--output", output.to_str().unwrap()])
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?
        .wait()
        .await?;
    Ok(())
}
