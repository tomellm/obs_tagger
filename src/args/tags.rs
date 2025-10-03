use std::{
    cmp::Ordering,
    fs::{self, read_to_string},
    io,
};

use tracing::{error, info};
use walkdir::DirEntry;

use crate::args::Action;

pub(super) enum TagAction {
    Add(Vec<String>),
    Del(Vec<String>),
}

impl TagAction {
    pub fn from_action(value: &Action) -> Option<Self> {
        match value {
            Action::Add { tags: Some(tags) } => Some(Self::Add(split_tags(tags))),
            Action::Del { tags: Some(tags) } => Some(Self::Del(split_tags(tags))),
            _ => None,
        }
    }
}

fn split_tags(str: &String) -> Vec<String> {
    str.split(",").map(String::from).collect()
}

pub(super) fn mut_mrkd_tags(dir: &DirEntry, tag_action: TagAction) -> io::Result<()> {
    let contents = read_to_string(dir.path())?;
    let (mut tags, lines) =
        contents
            .lines()
            .fold((vec![], vec![]), |(mut tags, mut lines), line| {
                if line.trim().starts_with("#") {
                    let split = line.split(" ").collect::<Vec<_>>();
                    if split.iter().any(|t| !t.starts_with("#")) {
                        lines.push(line);
                    } else {
                        let new_tags = split
                            .into_iter()
                            .map(String::from)
                            .map(|s| s.chars().skip(1).collect::<String>());
                        tags.extend(new_tags);
                    }
                } else {
                    lines.push(line);
                }
                (tags, lines)
            });
    let mut original_tags = tags.clone();

    perform_action(&mut tags, tag_action);

    original_tags.sort();
    tags.sort();

    if !original_tags.eq(&tags) {
        let tag_line = tags
            .into_iter()
            .map(|t| format!("#{t}"))
            .collect::<Vec<_>>()
            .join(" ");

        fs::write(dir.path(), format!("{tag_line}\n{}", lines.join("\n")))?;
    }

    Ok(())
}

pub(super) fn mut_excali_tags(dir: &DirEntry, tag_action: TagAction) -> io::Result<()> {
    const TAGS: &str = "tags:";
    const TAG_PREFIX: &str = "  - ";

    let str = read_to_string(dir.path())?;

    let (mut tags, lines, _) = str.lines().fold(
        (vec![], vec![], Ordering::Less),
        |(mut tags, mut lines, mut ord), line| {
            if line.contains(TAGS) && ord.eq(&Ordering::Less) {
                info!("line {} contains tags", line);
                ord = Ordering::Equal
            }

            if line.starts_with(TAG_PREFIX) && ord.eq(&Ordering::Equal) {
                info!("line {} sttarts with {}", line, TAG_PREFIX);
                let str_line = line
                    .chars()
                    .skip(TAG_PREFIX.len())
                    .collect::<String>()
                    .trim()
                    .to_string();
                tags.push(str_line);
                return (tags, lines, ord);
            } else if !line.contains(TAGS) && ord.eq(&Ordering::Equal) {
                ord = Ordering::Greater;
            }
            lines.push(line);
            (tags, lines, ord)
        },
    );
    info!("found {:?} tags for dir: {:?}", tags, dir.file_name());

    let mut original_tags = tags.clone();

    perform_action(&mut tags, tag_action);

    original_tags.sort();
    tags.sort();

    if !original_tags.eq(&tags) {
        let mut tag_line = tags
            .into_iter()
            .map(|t| format!("{TAG_PREFIX}{t}"))
            .collect::<Vec<_>>();

        let Some((tags_i, _)) = lines
            .iter()
            .enumerate()
            .find(|l| l.1.starts_with(TAGS))
            .or_else(|| {
                const DASH: &str = "---";
                lines
                    .iter()
                    .enumerate()
                    .filter(|l| l.1.starts_with(DASH))
                    .nth(1)
                    .map(|(i, v)| {
                        tag_line.insert(0, TAGS.to_string());
                        (i - 2, v)
                    })
            })
        else {
            error!(
                "could not find where to place tags for this file: {:?}",
                dir.path()
            );
            return Ok(());
        };

        let all_lines = [
            lines[0..tags_i + 1].to_vec(),
            tag_line.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
            lines[tags_i + 1..].to_vec(),
        ]
        .concat();

        fs::write(dir.path(), all_lines.join("\n"))?;
    }

    Ok(())
}

fn perform_action(tags: &mut Vec<String>, tag_action: TagAction) {
    match tag_action {
        TagAction::Add(new_tags) => {
            let new_tags = new_tags
                .into_iter()
                .filter(|t| !tags.contains(t))
                .collect::<Vec<_>>();
            tags.extend(new_tags);
        }
        TagAction::Del(del_tags) => {
            let _ = tags
                .extract_if(.., |t| del_tags.contains(t))
                .collect::<Vec<_>>();
        }
    }
}
