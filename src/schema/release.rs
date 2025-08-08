use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::schema::Source;

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct Release {
    pub year: u32,
    pub tracks: BTreeMap<String, String>,
}

impl Release {
    pub fn add_source(&mut self, source: Source) {
        self.tracks.insert(source.title, source.url);
    }
}

impl From<Source> for Release {
    fn from(value: Source) -> Release {
        Release {
            year: value.year,
            ..Default::default()
        }
    }
}
