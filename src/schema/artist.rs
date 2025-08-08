use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::schema::{Release, Source};

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct Artist {
    #[serde(flatten)]
    pub albums: BTreeMap<String, Release>,
}

impl Artist {
    pub fn add_source(&mut self, source: Source) {
        if !self.albums.contains_key(&source.release) {
            self.albums
                .insert(source.release.clone(), source.clone().into());
        }

        self.albums
            .get_mut(&source.release)
            .expect("Could not access album")
            .add_source(source);
    }
}
