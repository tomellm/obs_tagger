mod tags;

use std::io;

use clap::{arg, command, Parser};
use clap_derive::Subcommand;
use tracing::Level;
use walkdir::DirEntry;

use crate::{
    args::tags::{mut_excali_tags, mut_mrkd_tags, TagAction},
    EXCALIDRAW_EXT, MARKDOWN_EXT,
};

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct ExternalArgs {
    #[arg(short, long)]
    log: Option<Level>,

    #[command(subcommand)]
    file_type: FileType,

    /// A String that should be contained in name. If it starts with * then the
    /// string will be expected on the back. If the * is on the back the string
    /// will be expected on the front. If they are on both sides the pattern will
    /// be expected to be contained in the name. With no * it should be an exact
    /// match
    #[arg(short, long)]
    pattern: Option<String>,
}

impl ExternalArgs {
    pub fn into_args(self) -> Args {
        Args::new(
            self.log,
            self.file_type,
            self.pattern.map(Pattern::from_patt),
        )
    }
}

#[derive(Debug, Subcommand)]
enum FileType {
    Excalidraw {
        #[command(subcommand)]
        action: Action,
    },
    Markdown {
        #[command(subcommand)]
        action: Action,
    },
}

#[derive(Debug, Subcommand)]
enum Action {
    Add {
        #[arg(short, long)]
        tags: Option<String>,
    },
    Del {
        #[arg(short, long)]
        tags: Option<String>,
    },
}

impl Action {
    pub fn tags(&self) -> Option<Vec<String>> {
        match &self {
            Action::Add { tags } => tags,
            Action::Del { tags } => tags,
        }
        .clone()
        .map(|tags| tags.split(",").map(String::from).collect())
    }

    pub fn into_tag_action(&self) -> Option<TagAction> {
        TagAction::from_action(self)
    }
}

impl FileType {
    pub fn is_type(&self, str: &str) -> bool {
        match self {
            FileType::Excalidraw { .. } => str.ends_with(EXCALIDRAW_EXT),
            FileType::Markdown { .. } => {
                str.ends_with(MARKDOWN_EXT) && !str.ends_with(EXCALIDRAW_EXT)
            }
        }
    }
}

#[derive(Debug)]
pub struct Args {
    pub log: Level,
    file_type: FileType,
    pattern: Option<Pattern>,
}

impl Args {
    fn new(log: Option<Level>, file_type: FileType, pattern: Option<Pattern>) -> Self {
        Self {
            log: log.unwrap_or(Level::INFO),
            file_type,
            pattern,
        }
    }

    pub fn matches(&self, entry: &DirEntry) -> bool {
        let str = entry.file_name().to_string_lossy().to_string();
        self.file_type.is_type(&str)
            && self
                .pattern
                .as_ref()
                .map(|p| p.matches(&str))
                .unwrap_or(true)
    }

    pub fn tags_action(&self, entry: &DirEntry) -> io::Result<()> {
        let val: (
            Option<TagAction>,
            fn(&DirEntry, TagAction) -> io::Result<()>,
        ) = match &self.file_type {
            FileType::Excalidraw { action } => (action.into_tag_action(), mut_excali_tags),
            FileType::Markdown { action } => (action.into_tag_action(), mut_mrkd_tags),
        };

        match val.0 {
            Some(tag_action) => Ok(val.1(entry, tag_action)?),
            None => Ok(()),
        }
    }
}

#[derive(Debug)]
pub struct Pattern {
    patt: String,
    p_type: PatternType,
}

impl Pattern {
    fn from_patt(value: String) -> Self {
        let (p_type, patt) = PatternType::from_patt(value);
        Self { patt, p_type }
    }

    fn matches(&self, entry: &str) -> bool {
        self.p_type.apply(entry, self.patt.as_str())
    }
}

#[derive(Debug)]
enum PatternType {
    Front,
    Back,
    Contains,
    Full,
}

impl PatternType {
    fn from_patt(str: String) -> (Self, String) {
        let start_with = str.starts_with("*");
        let ends_with = str.ends_with("*");
        match (start_with, ends_with) {
            (true, true) => (Self::Contains, str[1..(str.len() - 1)].to_string()),
            (true, false) => (Self::Back, str[1..].to_string()),
            (false, true) => (Self::Front, str[..(str.len() - 1)].to_string()),
            (false, false) => (Self::Full, str),
        }
    }

    fn apply(&self, name: &str, patt: &str) -> bool {
        match self {
            PatternType::Front => name.starts_with(patt),
            PatternType::Back => name.ends_with(patt),
            PatternType::Contains => name.contains(patt),
            PatternType::Full => name.eq(patt),
        }
    }
}
