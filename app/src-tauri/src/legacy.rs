//! Carries a desktop install over from the app's earlier name.
//!
//! Before 0.2.0 the app shipped under another name, and two things on a desktop
//! were named after it: the data directory, which takes its name from the
//! application identifier, and the default sync folder in the home directory.
//! The first start of this version moves both, so the device keeps its
//! identity, its pairings, its index and its files, and nobody has to pair
//! again.
//!
//! Android is not covered. The new identifier makes it a different app, and an
//! app cannot read another one's private storage, so a phone pairs again and
//! the old folder stays where it is for the person to move.
//!
//! The two constants below are the only place the earlier name appears in the
//! code, and they exist only to find an old install.

use std::path::{Path, PathBuf};

use crate::settings::Settings;

/// The application identifier before 0.2.0, which named the data directory.
const LEGACY_IDENTIFIER: &str = "com.owltransfer.app";

/// The default sync folder before 0.2.0, in the home directory.
const LEGACY_FOLDER: &str = "OwlTransfer";

/// The default sync folder now, in the home directory.
pub const FOLDER: &str = "Nestfolder";

/// Moves an old data directory and an old default folder into place.
///
/// Every step is skipped when its target already exists, so a second start,
/// or a machine that never had the old app, does nothing.
pub fn migrate(data_dir: &Path, home: &Path) {
    // A development instance points at its own directory and is left alone.
    if std::env::var_os("OWL_DATA_DIR").is_none() {
        if let Some(parent) = data_dir.parent() {
            move_data_dir(&parent.join(LEGACY_IDENTIFIER), data_dir);
        }
    }
    move_default_folder(data_dir, home, &crate::settings::default_device_name);
}

/// Moves the old data directory to `new`, entry by entry when `new` exists.
///
/// Nothing is moved over an identity that is already there: a device that has
/// started under the new name once keeps the identity it made then.
fn move_data_dir(old: &Path, new: &Path) -> bool {
    if old == new || !old.join("device.json").is_file() || new.join("device.json").exists() {
        return false;
    }
    let moved = if new.exists() {
        // The webview makes a few directories of its own in `new` before this
        // runs, so those names are taken and their old copies stay behind.
        // Everything left once the rest has moved is one of those, a cache the
        // new install has already made for itself, so the old directory goes.
        move_entries(old, new).and_then(|()| std::fs::remove_dir_all(old))
    } else {
        new.parent().map(std::fs::create_dir_all);
        rename_or_copy(old, new)
    };
    match moved {
        Ok(()) => {
            // Only goes when it is empty, which is when everything moved.
            let _ = std::fs::remove_dir(old);
            tracing::info!(from = %old.display(), to = %new.display(), "moved the data directory to the new name");
            true
        }
        Err(error) => {
            tracing::warn!(from = %old.display(), %error, "could not move the old data directory; starting fresh");
            false
        }
    }
}

/// Renames `home/OwlTransfer` to `home/Nestfolder` when the settings still
/// point at the old default, and stores the folder that ends up in use.
///
/// A folder the person chose themselves is theirs and is never touched. When
/// both folders exist the old one stays in use, because moving files into a
/// folder that already has some is a merge, not a rename.
///
/// The one thing this must never do is leave the index describing one folder
/// while the engine opens another: an index full of entries over an empty
/// folder reads as every file deleted, and the deletes would sync to the other
/// device. So whenever an old install is found, `settings.json` is written with
/// the folder that actually holds its files.
fn move_default_folder(
    data_dir: &Path,
    home: &Path,
    device_name: &dyn Fn() -> String,
) -> Option<PathBuf> {
    let old = home.join(LEGACY_FOLDER);
    let new = home.join(FOLDER);
    let (mut settings, unsaved) = match crate::settings::read(data_dir) {
        Some(settings) => (settings, false),
        // An earlier version could run without ever writing settings.json, and
        // its folder was then the default. Its index describes that folder.
        None if old.is_dir() && data_dir.join("index.json").is_file() => (
            Settings {
                folder: old.clone(),
                device_name: device_name(),
            },
            true,
        ),
        None => return None,
    };
    if settings.folder != old {
        return None;
    }
    if new.exists() {
        tracing::warn!(old = %old.display(), new = %new.display(), "both folders exist; still syncing the old one");
        if unsaved {
            save(&settings, data_dir);
        }
        return None;
    }
    if old.exists() {
        if let Err(error) = std::fs::rename(&old, &new) {
            tracing::warn!(from = %old.display(), %error, "could not rename the sync folder; still syncing the old one");
            if unsaved {
                save(&settings, data_dir);
            }
            return None;
        }
    }
    settings.folder = new.clone();
    save(&settings, data_dir);
    tracing::info!(folder = %new.display(), "the sync folder now has the new name");
    Some(new)
}

fn save(settings: &Settings, dir: &Path) {
    if let Err(error) = settings.save(dir) {
        tracing::warn!(dir = %dir.display(), %error, "could not store the new folder in settings.json");
    }
}

fn move_entries(old: &Path, new: &Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(old)? {
        let entry = entry?;
        let target = new.join(entry.file_name());
        if !target.exists() {
            rename_or_copy(&entry.path(), &target)?;
        }
    }
    Ok(())
}

/// A rename, or a copy and delete where a rename cannot cross devices.
fn rename_or_copy(from: &Path, to: &Path) -> std::io::Result<()> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    copy(from, to)?;
    if from.is_dir() {
        std::fs::remove_dir_all(from)
    } else {
        std::fs::remove_file(from)
    }
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            copy(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(from, to).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "nestfolder-legacy-{name}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            std::fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn laptop() -> String {
        "laptop".to_string()
    }

    fn settings(folder: &Path) -> Settings {
        Settings {
            folder: folder.to_path_buf(),
            device_name: "laptop".to_string(),
        }
    }

    #[test]
    fn an_old_install_moves_whole() {
        let root = Scratch::new("whole");
        let home = root.0.join("home");
        let share = root.0.join("share");
        let old = share.join(LEGACY_IDENTIFIER);
        let new = share.join("com.danieltyukov.nestfolder");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("device.json"), b"identity").unwrap();
        std::fs::write(old.join("peers.json"), b"[]").unwrap();
        settings(&home.join(LEGACY_FOLDER)).save(&old).unwrap();
        std::fs::create_dir_all(home.join(LEGACY_FOLDER)).unwrap();
        std::fs::write(home.join(LEGACY_FOLDER).join("note.txt"), b"kept").unwrap();

        assert!(move_data_dir(&old, &new));
        let folder = move_default_folder(&new, &home, &laptop).expect("the default folder moves");

        assert_eq!(std::fs::read(new.join("device.json")).unwrap(), b"identity");
        assert!(new.join("peers.json").is_file());
        assert!(!old.exists());
        assert_eq!(folder, home.join(FOLDER));
        assert_eq!(std::fs::read(folder.join("note.txt")).unwrap(), b"kept");
        assert!(!home.join(LEGACY_FOLDER).exists());
        assert_eq!(
            crate::settings::read(&new).unwrap().folder,
            home.join(FOLDER)
        );
    }

    #[test]
    fn an_existing_identity_is_never_replaced() {
        let root = Scratch::new("identity");
        let old = root.0.join(LEGACY_IDENTIFIER);
        let new = root.0.join("new");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join("device.json"), b"old").unwrap();
        std::fs::write(new.join("device.json"), b"new").unwrap();

        assert!(!move_data_dir(&old, &new));
        assert_eq!(std::fs::read(new.join("device.json")).unwrap(), b"new");
        assert!(old.join("device.json").exists());
    }

    #[test]
    fn a_new_directory_with_no_identity_takes_the_old_files() {
        let root = Scratch::new("partial");
        let old = root.0.join(LEGACY_IDENTIFIER);
        let new = root.0.join("new");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::create_dir_all(&new).unwrap();
        std::fs::write(old.join("device.json"), b"identity").unwrap();
        std::fs::create_dir_all(old.join("mediakeys/v1")).unwrap();
        std::fs::write(old.join("mediakeys/v1/salt"), b"old").unwrap();
        std::fs::create_dir_all(new.join("mediakeys/v1")).unwrap();
        std::fs::write(new.join("mediakeys/v1/salt"), b"new").unwrap();

        assert!(move_data_dir(&old, &new));
        assert_eq!(std::fs::read(new.join("device.json")).unwrap(), b"identity");
        assert_eq!(
            std::fs::read(new.join("mediakeys/v1/salt")).unwrap(),
            b"new"
        );
        assert!(
            !old.exists(),
            "the webview's leftovers go with the old directory"
        );
    }

    #[test]
    fn a_chosen_folder_is_left_alone() {
        let root = Scratch::new("chosen");
        let data = root.0.join("data");
        let home = root.0.join("home");
        let chosen = root.0.join("Documents/Shared");
        settings(&chosen).save(&data).unwrap();

        assert_eq!(move_default_folder(&data, &home, &laptop), None);
        assert_eq!(crate::settings::read(&data).unwrap().folder, chosen);
    }

    #[test]
    fn both_folders_existing_keeps_the_old_one() {
        let root = Scratch::new("both");
        let data = root.0.join("data");
        let home = root.0.join("home");
        std::fs::create_dir_all(home.join(LEGACY_FOLDER)).unwrap();
        std::fs::create_dir_all(home.join(FOLDER)).unwrap();
        settings(&home.join(LEGACY_FOLDER)).save(&data).unwrap();

        assert_eq!(move_default_folder(&data, &home, &laptop), None);
        assert_eq!(
            crate::settings::read(&data).unwrap().folder,
            home.join(LEGACY_FOLDER)
        );
    }

    #[test]
    fn an_old_default_that_was_never_created_points_at_the_new_one() {
        let root = Scratch::new("never");
        let data = root.0.join("data");
        let home = root.0.join("home");
        settings(&home.join(LEGACY_FOLDER)).save(&data).unwrap();

        assert_eq!(
            move_default_folder(&data, &home, &laptop),
            Some(home.join(FOLDER))
        );
        assert!(!home.join(FOLDER).exists());
    }

    #[test]
    fn an_install_that_never_wrote_settings_keeps_its_files_under_its_index() {
        // What 0.1.x left on a real machine: an identity and an index, no
        // settings.json, and the files in the old default folder.
        let root = Scratch::new("unsaved");
        let home = root.0.join("home");
        let share = root.0.join("share");
        let old = share.join(LEGACY_IDENTIFIER);
        let new = share.join("com.danieltyukov.nestfolder");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("device.json"), b"identity").unwrap();
        std::fs::write(old.join("index.json"), b"{}").unwrap();
        std::fs::create_dir_all(home.join(LEGACY_FOLDER)).unwrap();
        std::fs::write(home.join(LEGACY_FOLDER).join("photo.jpg"), b"jpg").unwrap();

        assert!(move_data_dir(&old, &new));
        assert_eq!(
            move_default_folder(&new, &home, &laptop),
            Some(home.join(FOLDER))
        );

        let stored = crate::settings::read(&new).expect("settings.json is written");
        assert_eq!(stored.folder, home.join(FOLDER));
        assert_eq!(stored.device_name, "laptop");
        assert!(home.join(FOLDER).join("photo.jpg").is_file());
    }

    #[test]
    fn an_unsaved_install_with_both_folders_is_pinned_to_the_old_one() {
        let root = Scratch::new("unsaved-both");
        let data = root.0.join("data");
        let home = root.0.join("home");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("index.json"), b"{}").unwrap();
        std::fs::create_dir_all(home.join(LEGACY_FOLDER)).unwrap();
        std::fs::create_dir_all(home.join(FOLDER)).unwrap();

        assert_eq!(move_default_folder(&data, &home, &laptop), None);
        assert_eq!(
            crate::settings::read(&data)
                .expect("settings.json is written")
                .folder,
            home.join(LEGACY_FOLDER)
        );
    }

    #[test]
    fn nothing_to_move_does_nothing() {
        let root = Scratch::new("nothing");
        let new = root.0.join("new");
        assert!(!move_data_dir(&root.0.join(LEGACY_IDENTIFIER), &new));
        assert!(!new.exists());
        assert_eq!(move_default_folder(&new, &root.0, &laptop), None);
    }
}
