use std::cmp::Ordering;
use std::fs;
use std::path::{Component, Path, PathBuf};

use tempfile::{Builder, TempDir};
use yp_core::{GamePaths, IoOp};

use crate::bundled::sidecar_path;
use crate::fsx;
use crate::manifest::{self, nams_id};
use crate::model::{InstallFailure, InstalledMod, ManifestInfo, ModKind};
use crate::probe::{is_hidden_name, unwrap_single_child};
use crate::version;

const BACKUP_PREFIX: &str = "mod_update_";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionRelation {
    Newer,
    Same,
    Older,
    Unknown,
}

pub fn relation(incoming: Option<&str>, installed: Option<&str>) -> VersionRelation {
    match (incoming, installed) {
        (Some(incoming), Some(installed)) => match version::compare(incoming, installed) {
            Some(Ordering::Greater) => VersionRelation::Newer,
            Some(Ordering::Equal) => VersionRelation::Same,
            Some(Ordering::Less) => VersionRelation::Older,
            None => VersionRelation::Unknown,
        },
        (Some(_), None) => VersionRelation::Newer,
        _ => VersionRelation::Unknown,
    }
}

pub fn same_mod(installed: &InstalledMod, manifest_id: &str) -> bool {
    let declared = installed
        .manifest
        .as_ref()
        .and_then(|manifest| manifest.id.as_deref())
        .unwrap_or(&installed.id);
    nams_id(declared) == nams_id(manifest_id)
}

pub fn find_installed<'a>(
    mods: &'a [InstalledMod],
    manifest_id: Option<&str>,
    folder_id: &str,
) -> Option<&'a InstalledMod> {
    let by_manifest = manifest_id.and_then(|wanted| {
        mods.iter()
            .filter(|installed| same_mod(installed, wanted))
            .min_by_key(|installed| installed.id != folder_id)
    });
    by_manifest.or_else(|| mods.iter().find(|installed| installed.id == folder_id))
}

pub(crate) fn installed_on_disk(game: &GamePaths) -> Vec<InstalledMod> {
    fsx::child_dirs(&game.mods_dir())
        .into_iter()
        .filter(|dir| !is_hidden_name(&dir.name))
        .map(|dir| {
            let mut installed = InstalledMod::new(dir.name, dir.path.clone(), ModKind::Unknown);
            installed.manifest = manifest::load(&unwrap_single_child(&dir.path));
            installed
        })
        .collect()
}

pub(crate) fn decide(
    incoming: &ManifestInfo,
    installed: &InstalledMod,
) -> Result<String, InstallFailure> {
    let installed_version = installed.version();
    let id = installed.id.clone();
    match relation(incoming.version.as_deref(), installed_version) {
        VersionRelation::Newer => Ok(id),
        VersionRelation::Same => Err(InstallFailure::UpToDate {
            id,
            version: installed_version.unwrap_or_default().to_owned(),
        }),
        VersionRelation::Older => Err(InstallFailure::NewerInstalled {
            id,
            version: installed_version.unwrap_or_default().to_owned(),
        }),
        VersionRelation::Unknown => Err(InstallFailure::AlreadyInstalled { id }),
    }
}

pub(crate) fn is_plain_name(id: &str) -> bool {
    let mut parts = Path::new(id).components();
    matches!(parts.next(), Some(Component::Normal(_))) && parts.next().is_none()
}

pub(crate) struct Backup {
    holder: TempDir,
    path: PathBuf,
}

impl Backup {
    pub(crate) fn take(game: &GamePaths, mod_dir: &Path, id: &str) -> Result<Self, InstallFailure> {
        let root = game.scoped_temp_root();
        fs::create_dir_all(&root).map_err(|err| InstallFailure::io(IoOp::Create, &root, &err))?;
        let holder = Builder::new()
            .prefix(BACKUP_PREFIX)
            .tempdir_in(&root)
            .map_err(|err| InstallFailure::io(IoOp::Create, &root, &err))?;
        let path = holder.path().join(id);
        fs::rename(mod_dir, &path).map_err(|_| InstallFailure::InUse { id: id.to_owned() })?;
        Ok(Self { holder, path })
    }

    pub(crate) fn restore(self, mod_dir: &Path) {
        fsx::remove_dir_quiet(mod_dir);
        if fs::rename(&self.path, mod_dir).is_err() {
            let _ = self.holder.keep();
        }
    }

    pub(crate) fn finish(self, mod_dir: &Path) {
        let old_sidecar = sidecar_path(&self.path);
        let new_sidecar = sidecar_path(mod_dir);
        if old_sidecar.is_file() && !fsx::exists(&new_sidecar) {
            let _ = fs::copy(&old_sidecar, &new_sidecar);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed(folder: &str, manifest_id: Option<&str>) -> InstalledMod {
        let mut installed = InstalledMod::new(folder, folder, ModKind::Native);
        installed.manifest = manifest_id.map(|id| ManifestInfo {
            id: Some(id.to_owned()),
            ..ManifestInfo::default()
        });
        installed
    }

    #[test]
    fn versions_decide_the_relation() {
        assert_eq!(relation(Some("1.1"), Some("1.0")), VersionRelation::Newer);
        assert_eq!(relation(Some("1.0"), Some("v1.0.0")), VersionRelation::Same);
        assert_eq!(relation(Some("0.9"), Some("1.0")), VersionRelation::Older);
        assert_eq!(relation(Some("1.0"), None), VersionRelation::Newer);
        assert_eq!(relation(None, Some("1.0")), VersionRelation::Unknown);
        assert_eq!(relation(Some("beta"), Some("final")), VersionRelation::Unknown);
    }

    #[test]
    fn finds_the_same_mod_by_manifest_id_before_the_folder_name() {
        let mods = vec![
            installed("cool", None),
            installed("cool_mod_renamed", Some("Cool-Mod")),
            installed("other", Some("other")),
        ];
        let found = find_installed(&mods, Some("cool_mod"), "cool").unwrap();
        assert_eq!(found.id, "cool_mod_renamed");
        assert_eq!(find_installed(&mods, None, "cool").unwrap().id, "cool");
        assert_eq!(find_installed(&mods, Some("x"), "other").unwrap().id, "other");
        assert!(find_installed(&mods, Some("x"), "y").is_none());
        let folder_only = vec![installed("plain", None)];
        assert_eq!(find_installed(&folder_only, Some("plain"), "z").unwrap().id, "plain");
    }

    #[test]
    fn only_plain_folder_names_can_be_replaced() {
        assert!(is_plain_name("cool_mod"));
        assert!(!is_plain_name("../cool_mod"));
        assert!(!is_plain_name("a/b"));
        assert!(!is_plain_name(""));
        assert!(!is_plain_name(".."));
    }
}
