use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};
use yp_core::fs::read_text_opt;

use crate::model::{ManifestInfo, ManifestProblem};
use crate::text::dart_trim;

pub const MANIFEST_FILE_NAME: &str = "mod.toml";

const TEXT_KEYS: [&str; 8] = [
    "id",
    "display_name",
    "author",
    "issues_url",
    "support_url",
    "version",
    "nams_min_version",
    "plugin",
];

const LIST_KEYS: [&str; 3] = ["requires_plugins", "requires", "replaces"];

const NESTED_SECTION: &str = "mod";

pub fn load(content_root: &Path) -> Option<ManifestInfo> {
    let file = content_root.join(MANIFEST_FILE_NAME);
    if !file.is_file() {
        return None;
    }
    let raw = read_text_opt(&file).ok().flatten()?;
    let Ok(parsed) = raw.parse::<Table>() else {
        return Some(ManifestInfo {
            problem: Some(ManifestProblem::Unreadable),
            ..ManifestInfo::default()
        });
    };
    let section = match parsed.get(NESTED_SECTION) {
        Some(Value::Table(nested)) => nested,
        _ => &parsed,
    };
    Some(ManifestInfo {
        id: trimmed_string(section.get("id")),
        display_name: trimmed_string(section.get("display_name")),
        author: trimmed_string(section.get("author")),
        version: trimmed_string(section.get("version")),
        plugin: trimmed_string(section.get("plugin")),
        nams_min_version: trimmed_string(section.get("nams_min_version")),
        issues_url: trimmed_string(section.get("issues_url")),
        support_url: trimmed_string(section.get("support_url")),
        requires: trimmed_list(section.get("requires")),
        requires_plugins: trimmed_list(section.get("requires_plugins")),
        replaces: trimmed_list(section.get("replaces")),
        problem: problem_of(&parsed),
    })
}

fn problem_of(table: &Table) -> Option<ManifestProblem> {
    for (key, value) in table {
        let fits = if TEXT_KEYS.contains(&key.as_str()) {
            value.is_str()
        } else if LIST_KEYS.contains(&key.as_str()) {
            value
                .as_array()
                .is_some_and(|items| items.iter().all(Value::is_str))
        } else if key == NESTED_SECTION && value.is_table() {
            return Some(ManifestProblem::NestedTable);
        } else {
            return Some(ManifestProblem::UnknownKey(key.clone()));
        };
        if !fits {
            return Some(ManifestProblem::WrongType(key.clone()));
        }
    }
    match table.get("id").and_then(Value::as_str) {
        Some(id) if !id.is_empty() => None,
        _ => Some(ManifestProblem::MissingId),
    }
}

pub fn plugin_file(content_root: &Path, plugin: &str) -> Option<PathBuf> {
    let root = fs::canonicalize(content_root).ok()?;
    let path = fs::canonicalize(content_root.join(plugin)).ok()?;
    (path.starts_with(&root) && path.is_file()).then_some(path)
}

pub fn plugin_of(content_root: &Path) -> Option<PathBuf> {
    let plugin = load(content_root)?.plugin?;
    plugin_file(content_root, &plugin)
}

pub fn plugin_name(plugin: &str) -> Option<String> {
    let file = plugin.rsplit(['/', '\\']).next()?;
    let stem = Path::new(file).file_stem()?.to_string_lossy().to_lowercase();
    (!stem.is_empty()).then_some(stem)
}

pub fn plugin_names(dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("dll"))
        })
        .filter_map(|path| plugin_name(&path.to_string_lossy()))
        .collect()
}

pub fn nams_id(raw: &str) -> String {
    let id: String = raw
        .chars()
        .map(|c| match c {
            'a'..='z' | '0'..='9' | '_' => c,
            'A'..='Z' => c.to_ascii_lowercase(),
            _ => '_',
        })
        .collect();
    if !id.chars().all(|c| c == '_') {
        return id;
    }
    let hash = raw.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("mod_{hash:016x}")
}

fn trimmed_string(value: Option<&Value>) -> Option<String> {
    let trimmed = dart_trim(value?.as_str()?);
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn trimmed_list(value: Option<&Value>) -> Vec<String> {
    let Some(array) = value.and_then(Value::as_array) else {
        return Vec::new();
    };
    array
        .iter()
        .filter_map(Value::as_str)
        .map(dart_trim)
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, text: &str) -> ManifestInfo {
        fs::write(dir.join(MANIFEST_FILE_NAME), text).unwrap();
        load(dir).unwrap()
    }

    #[test]
    fn reads_every_field_nams_knows() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = write(
            dir.path(),
            "id = \"lifesteal\"\ndisplay_name = \"Lifesteal\"\nauthor = \"A\"\nversion = \"1.2.0\"\n\
             plugin = \"lifesteal.dll\"\nnams_min_version = \"4.1.0\"\n\
             issues_url = \"https://example.com/issues\"\nsupport_url = \"https://example.com/help\"\n\
             requires = [\"base\"]\nrequires_plugins = [\"yorha_protocol\"]\nreplaces = [\"old\"]\n",
        );
        assert_eq!(manifest.id.as_deref(), Some("lifesteal"));
        assert_eq!(manifest.plugin.as_deref(), Some("lifesteal.dll"));
        assert_eq!(manifest.nams_min_version.as_deref(), Some("4.1.0"));
        assert_eq!(
            manifest.issues_url.as_deref(),
            Some("https://example.com/issues")
        );
        assert_eq!(manifest.support_url.as_deref(), Some("https://example.com/help"));
        assert_eq!(manifest.requires_plugins, vec!["yorha_protocol".to_owned()]);
        assert_eq!(manifest.replaces, vec!["old".to_owned()]);
        assert_eq!(manifest.problem, None);
    }

    #[test]
    fn flags_what_makes_nams_skip_the_mod() {
        let dir = tempfile::tempdir().unwrap();
        let nested = write(dir.path(), "[mod]\nid = \"cool\"\n");
        assert_eq!(nested.id.as_deref(), Some("cool"));
        assert_eq!(nested.problem, Some(ManifestProblem::NestedTable));
        assert_eq!(
            write(dir.path(), "id = \"a\"\nmod = \"x\"\n").problem,
            Some(ManifestProblem::UnknownKey("mod".to_owned()))
        );
        assert_eq!(
            write(dir.path(), "id = \"a\"\ndescription = \"x\"\n").problem,
            Some(ManifestProblem::UnknownKey("description".to_owned()))
        );
        assert_eq!(
            write(dir.path(), "id = \"a\"\nversion = 1.0\n").problem,
            Some(ManifestProblem::WrongType("version".to_owned()))
        );
        assert_eq!(
            write(dir.path(), "id = \"a\"\nrequires = \"b\"\n").problem,
            Some(ManifestProblem::WrongType("requires".to_owned()))
        );
        assert_eq!(
            write(dir.path(), "display_name = \"x\"\n").problem,
            Some(ManifestProblem::MissingId)
        );
        assert_eq!(
            write(dir.path(), "id = \"\"\n").problem,
            Some(ManifestProblem::MissingId)
        );
        assert_eq!(
            write(dir.path(), "  \n").problem,
            Some(ManifestProblem::MissingId)
        );
        assert_eq!(
            write(dir.path(), "id = = 1").problem,
            Some(ManifestProblem::Unreadable)
        );
    }

    #[test]
    fn lists_keep_trimmed_text_items_only() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = write(dir.path(), "id = \" cool \"\nrequires = [\"a\", \" \", 3]\n");
        assert_eq!(manifest.id.as_deref(), Some("cool"));
        assert_eq!(manifest.requires, vec!["a".to_owned()]);
        assert_eq!(
            manifest.problem,
            Some(ManifestProblem::WrongType("requires".to_owned()))
        );
        fs::remove_file(dir.path().join(MANIFEST_FILE_NAME)).unwrap();
        assert_eq!(load(dir.path()), None);
    }

    #[test]
    fn plugin_names_are_lower_case_file_stems() {
        assert_eq!(plugin_name("bin\\LifeSteal.dll").as_deref(), Some("lifesteal"));
        assert_eq!(plugin_name("bin/x.dll").as_deref(), Some("x"));
        assert_eq!(plugin_name("").as_deref(), None);
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("YoRHa_Protocol.DLL"), b"MZ").unwrap();
        fs::write(dir.path().join("notes.txt"), b"x").unwrap();
        assert_eq!(plugin_names(dir.path()), vec!["yorha_protocol".to_owned()]);
    }

    #[test]
    fn ids_are_sanitised_like_nams_does() {
        assert_eq!(nams_id("My-Cool Mod"), "my_cool_mod");
        assert_eq!(nams_id("Ünï"), "_n_");
        assert!(nams_id("--").starts_with("mod_"));
        assert_eq!(nams_id("--").len(), 20);
        assert_ne!(nams_id("--"), nams_id("++"));
    }

    #[test]
    fn the_plugin_must_be_a_file_inside_the_mod_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("lifesteal");
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::write(root.join("bin").join("lifesteal.dll"), b"MZ").unwrap();
        fs::write(dir.path().join("outside.dll"), b"MZ").unwrap();
        assert!(plugin_file(&root, "bin/lifesteal.dll").is_some());
        assert!(plugin_file(&root, "lifesteal.dll").is_none());
        assert!(plugin_file(&root, "../outside.dll").is_none());
        assert!(plugin_file(&root, "bin").is_none());
        fs::write(root.join(MANIFEST_FILE_NAME), "id = \"x\"\nplugin = \"bin/lifesteal.dll\"\n").unwrap();
        assert!(plugin_of(&root).is_some());
    }
}
