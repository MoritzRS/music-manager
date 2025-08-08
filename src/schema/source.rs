use std::path::{Path, PathBuf};

use anyhow::Result;
use id3::{Tag, TagLike};

use crate::yt_dlp;

#[derive(Debug, Clone)]
pub struct Source {
    pub url: String,
    pub title: String,
    pub artist: String,
    pub release: String,
    pub year: u32,
}

impl Source {
    pub fn local_folder(&self) -> PathBuf {
        PathBuf::new()
            .join(clean_segment(&self.artist))
            .join(clean_segment(&self.release))
    }

    pub fn local_file_path(&self) -> PathBuf {
        self.local_folder()
            .join(format!("{}.mp3", clean_segment(&self.title)))
    }

    pub fn local_cover_path(&self) -> PathBuf {
        self.local_folder().join("cover.jpg")
    }

    pub fn has_local_file(&self, base: &Path) -> bool {
        let path = base.join(self.local_file_path());
        path.exists()
    }

    pub fn has_local_cover(&self, base: &Path) -> bool {
        let path = base.join(self.local_cover_path());
        path.exists()
    }

    pub async fn download_and_set_metadata(&self, base: &Path) -> Result<()> {
        let path = base.join(self.local_file_path());
        yt_dlp::download_file(&self.url, &path).await?;

        let mut tag = Tag::read_from_path(&path).unwrap_or_default();
        tag.set_title(&self.title);
        tag.set_artist(&self.artist);
        tag.set_album(&self.release);
        tag.set_year(self.year as i32);
        tag.write_to_path(path, id3::Version::Id3v24)?;

        Ok(())
    }

    pub async fn download_cover(&self, base: &Path) -> Result<()> {
        let path = base.join(self.local_cover_path());
        yt_dlp::download_cover(&self.url, &path).await?;
        Ok(())
    }
}

fn clean_segment(segment: &str) -> String {
    segment
        .split(|char: char| !char.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<&str>>()
        .join(" ")
}
