use std::fs;
use std::path::Path;

use serde_json::Value as Json;
use toml::{Table, Value};

use crate::fsx;
use crate::model::{EntityFileProblem, EntityProblemKind, NativeSummary};

pub const FILE_NAME_KINDS: [&str; 14] = [
    "accessory",
    "archive",
    "char_name",
    "entity",
    "item",
    "mail",
    "map",
    "novel",
    "outfit",
    "quest",
    "reward",
    "voice_bank",
    "weapon",
    "weapon_patch",
];

const BUNDLE_SUFFIX: &str = "_bundle";

#[derive(Clone, Copy)]
enum Format {
    Toml,
    Json,
}

#[derive(Default)]
struct FileScan {
    entities: Vec<(String, usize)>,
    problem: Option<EntityProblemKind>,
}

impl FileScan {
    fn problem(kind: EntityProblemKind) -> Self {
        Self {
            entities: Vec::new(),
            problem: Some(kind),
        }
    }

    fn entity(kind: &str, count: usize) -> Self {
        Self {
            entities: vec![(kind_label(kind).to_owned(), count)],
            problem: None,
        }
    }
}

pub fn scan_native(entities_dir: &Path) -> NativeSummary {
    let mut summary = NativeSummary::default();
    if !entities_dir.is_dir() {
        return summary;
    }
    for file in fsx::walk_files(entities_dir) {
        let Some((format, exact)) = format_of(&file) else {
            continue;
        };
        summary.total_entity_files += 1;
        let scan = match (exact, format) {
            (false, _) => FileScan::problem(EntityProblemKind::IgnoredExtension),
            (true, Format::Toml) => scan_toml(&file),
            (true, Format::Json) => scan_json(&file),
        };
        for (kind, count) in scan.entities {
            *summary.entities_by_kind.entry(kind).or_insert(0) += count;
        }
        if let Some(kind) = scan.problem {
            summary.problems.push(EntityFileProblem {
                file: relative_label(&file, entities_dir),
                kind,
            });
        }
    }
    summary
}

pub fn file_name_kind(path: &Path) -> Option<&'static str> {
    let stem = path.file_stem()?.to_str()?;
    stem.rmatch_indices('_')
        .map(|(at, _)| &stem[..at])
        .find_map(|prefix| FILE_NAME_KINDS.into_iter().find(|kind| *kind == prefix))
}

fn format_of(path: &Path) -> Option<(Format, bool)> {
    let extension = path.extension()?.to_str()?;
    let format = if extension.eq_ignore_ascii_case("toml") {
        Format::Toml
    } else if extension.eq_ignore_ascii_case("json") {
        Format::Json
    } else {
        return None;
    };
    Some((format, extension == "toml" || extension == "json"))
}

fn scan_toml(path: &Path) -> FileScan {
    let Some(table) = fs::read_to_string(path)
        .ok()
        .and_then(|text| text.parse::<Table>().ok())
    else {
        return FileScan::problem(EntityProblemKind::Unreadable);
    };
    if table.is_empty() {
        return FileScan::default();
    }
    if let Some(kind) = file_name_kind(path)
        && !table.contains_key(&format!("{kind}{BUNDLE_SUFFIX}"))
    {
        return FileScan::entity(kind, 1);
    }
    let mut scan = FileScan::default();
    let mut skipped = Vec::new();
    for (key, value) in &table {
        match entity_count(value) {
            Some(count) if is_kind_name(key) => {
                if count > 0 {
                    scan.entities.push((kind_label(key).to_owned(), count));
                }
            }
            _ => skipped.push(key.clone()),
        }
    }
    if !skipped.is_empty() {
        scan.problem = Some(EntityProblemKind::NotAKind(skipped));
    }
    scan
}

fn scan_json(path: &Path) -> FileScan {
    let Some(value) = fs::read_to_string(path)
        .ok()
        .and_then(|text| text.parse::<Json>().ok())
    else {
        return FileScan::problem(EntityProblemKind::Unreadable);
    };
    let (kind, count) = match &value {
        Json::Object(map) => (map.get("kind").and_then(Json::as_str), 1),
        Json::Array(items) => (
            items
                .first()
                .and_then(Json::as_object)
                .and_then(|first| first.get("kind"))
                .and_then(Json::as_str),
            items.len(),
        ),
        _ => (None, 0),
    };
    match kind {
        None => FileScan::problem(EntityProblemKind::NoKind),
        Some(kind) if !is_kind_name(kind) => {
            FileScan::problem(EntityProblemKind::NotAKind(vec![kind.to_owned()]))
        }
        Some(kind) => FileScan::entity(kind, count),
    }
}

fn entity_count(value: &Value) -> Option<usize> {
    match value {
        Value::Table(_) => Some(1),
        Value::Array(items) => items.iter().all(Value::is_table).then_some(items.len()),
        _ => None,
    }
}

fn is_kind_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'))
}

fn kind_label(kind: &str) -> &str {
    kind.strip_suffix(BUNDLE_SUFFIX)
        .filter(|base| !base.is_empty())
        .unwrap_or(kind)
}

fn relative_label(file: &Path, root: &Path) -> String {
    let relative = file.strip_prefix(root).unwrap_or(file);
    relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn entities(files: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("entities");
        for (name, text) in files {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        (dir, root)
    }

    #[test]
    fn file_names_pick_the_longest_bundle_kind() {
        let kind = |name: &str| file_name_kind(Path::new(name));
        assert_eq!(kind("quest_01.toml"), Some("quest"));
        assert_eq!(kind("weapon_patch_sword.toml"), Some("weapon_patch"));
        assert_eq!(kind("voice_bank_pod.toml"), Some("voice_bank"));
        assert_eq!(kind("item_icon_3.toml"), Some("item"));
        assert_eq!(kind("entity_crate.toml"), Some("entity"));
        assert_eq!(kind("Quest_01.toml"), None);
        assert_eq!(kind("quest.toml"), None);
        assert_eq!(kind("music.toml"), None);
    }

    #[test]
    fn every_top_level_table_is_a_kind_nams_reads() {
        let (_dir, root) = entities(&[
            ("music.toml", "[[music]]\nname = \"a\"\n[[music]]\nname = \"b\"\n"),
            ("hap.toml", "[hap_overlay]\nx = 1\n[[phase]]\ny = 2\n"),
            ("quest_01.toml", "name = \"q\"\n"),
            ("novel_intro.toml", "[novel_bundle]\nname = \"n\"\n[[localized_string]]\nkey = \"k\"\n"),
            ("sub/a.json", r#"{"kind":"quest_bundle"}"#),
            ("sub/b.json", r#"[{"kind":"mail"},{"kind":"mail"}]"#),
            ("readme.txt", "x"),
            ("empty.toml", ""),
        ]);
        let summary = scan_native(&root);
        assert_eq!(summary.total_entity_files, 7);
        assert_eq!(summary.entities_by_kind.get("music"), Some(&2));
        assert_eq!(summary.entities_by_kind.get("hap_overlay"), Some(&1));
        assert_eq!(summary.entities_by_kind.get("phase"), Some(&1));
        assert_eq!(summary.entities_by_kind.get("quest"), Some(&2));
        assert_eq!(summary.entities_by_kind.get("novel"), Some(&1));
        assert_eq!(summary.entities_by_kind.get("localized_string"), Some(&1));
        assert_eq!(summary.entities_by_kind.get("mail"), Some(&2));
        assert!(!summary.entities_by_kind.contains_key("unknown"));
        assert!(summary.problems.is_empty());
    }

    #[test]
    fn reports_what_nams_skips() {
        let (_dir, root) = entities(&[
            ("broken.toml", "[[quest]\n"),
            ("loose.toml", "kind = \"x\"\n[[phase]]\na = 1\n"),
            ("nokind.json", r#"{"name":"x"}"#),
            ("caps.json", r#"{"kind":"Quest_Bundle"}"#),
            ("LOUD.TOML", "[[phase]]\na = 1\n"),
        ]);
        let summary = scan_native(&root);
        assert_eq!(summary.total_entity_files, 5);
        assert_eq!(summary.entities_by_kind.get("phase"), Some(&1));
        let problem = |file: &str| {
            summary
                .problems
                .iter()
                .find(|problem| problem.file == file)
                .map(|problem| problem.kind.clone())
        };
        assert_eq!(problem("broken.toml"), Some(EntityProblemKind::Unreadable));
        assert_eq!(
            problem("loose.toml"),
            Some(EntityProblemKind::NotAKind(vec!["kind".to_owned()]))
        );
        assert_eq!(problem("nokind.json"), Some(EntityProblemKind::NoKind));
        assert_eq!(
            problem("caps.json"),
            Some(EntityProblemKind::NotAKind(vec!["Quest_Bundle".to_owned()]))
        );
        assert_eq!(problem("LOUD.TOML"), Some(EntityProblemKind::IgnoredExtension));
    }
}
