pub mod add;
pub mod bundle;
pub mod init;
pub mod sync;

use clap::Subcommand;

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Initialize a new collection
    Init,

    /// Add track to collection
    Add(add::Args),

    /// Sync local file structure with collection
    Sync(sync::Args),

    /// Bundle local collection for quick transfer
    Bundle(bundle::Args),
}
