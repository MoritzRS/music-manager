use std::{collections::BTreeMap, fs, path::Path};

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::schema::{Artist, Source};

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct Collection {
    #[serde(flatten)]
    artists: BTreeMap<String, Artist>,
}

impl Collection {
    pub fn read_from_path(path: &Path) -> Result<Collection> {
        let file = fs::File::open(path)?;
        let collection = serde_json::from_reader(file)?;
        Ok(collection)
    }

    pub fn write_to_path(&self, path: &Path) -> Result<()> {
        let file = fs::File::create(path)?;
        serde_json::to_writer_pretty(file, self)?;
        Ok(())
    }

    pub fn add_source(&mut self, source: Source) {
        if !self.artists.contains_key(&source.artist) {
            self.artists
                .insert(source.artist.clone(), Artist::default());
        }

        let artist = self.artists.get_mut(&source.artist).unwrap();
        artist.add_source(source);
    }

    pub fn compile_sources(self) -> Vec<Source> {
        let mut sources: Vec<Source> = vec![];
        self.artists.iter().for_each(|(artist, artist_data)| {
            artist_data.albums.iter().for_each(|(album, album_data)| {
                album_data.tracks.iter().for_each(|(track, track_data)| {
                    sources.push(Source {
                        url: track_data.to_string(),
                        title: track.to_string(),
                        artist: artist.to_string(),
                        release: album.to_string(),
                        year: album_data.year,
                    });
                });
            });
        });
        sources
    }
}
