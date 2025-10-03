mod args;

use std::env::current_dir;
use std::path::PathBuf;

use clap::Parser;
use tracing::{debug, error, info};
use walkdir::WalkDir;

use crate::args::{Args, ExternalArgs};

const EXCALIDRAW_EXT: &str = ".excalidraw.md";
const MARKDOWN_EXT: &str = ".md";

fn main() {
    let args = dbg!(ExternalArgs::parse().into_args());

    tracing_subscriber::fmt()
        .without_time()
        .with_target(false)
        .with_max_level(args.log)
        .init();

    let dir = dbg!(current_dir().unwrap());
    let files = find_files(&dir, &args);

    for file in files {
        match args.tags_action(&file) {
            Ok(()) => debug!("{:?} successfuly edited", file.path()),
            Err(err) => error!("error reading tags: {err}"),
        }
    }
}

// one possible implementation of walking a directory only visiting files
fn find_files(dir: &PathBuf, args: &Args) -> Vec<walkdir::DirEntry> {
    WalkDir::new(dir)
        .into_iter()
        .filter_map(|res| res.ok())
        .filter(|file| file.metadata().unwrap().is_file() && args.matches(file))
        .collect::<Vec<_>>()
}
