use std::env;

use crate::schema::{COLLECTION_FILE, Collection};
use anyhow::Result;

pub fn run() -> Result<()> {
    let directory = env::current_dir()?;
    let path = directory.join(COLLECTION_FILE);

    Collection::default().write_to_path(&path)?;
    Ok(())
}
