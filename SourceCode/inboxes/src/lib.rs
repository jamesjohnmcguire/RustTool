use anyhow::Context;
use anyhow::Result;
use fs_extra::dir::CopyOptions;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::path::PathBuf;

/// Names of items that belong to programs, or need their own handling, and
/// so should not be moved. Matched ignoring case.
///
/// Temporary: to be read from a config file later.
const EXCLUDED_NAMES: [&str; 7] = [
    "BiglyBT Downloads",
    "Custom Office Templates",
    "Default Project",
    "desktop.ini",
    "IISExpress",
    "My Web Sites",
    "Outlook Files",
];

/// Name prefixes of items that should not be moved. Matched ignoring case.
const EXCLUDED_NAME_PREFIXES: [&str; 1] = ["Visual Studio"];

/// Returns true if the item's name is on the exclude list, or starts with
/// one of the excluded prefixes.
fn is_excluded_name(path: &Path) -> bool
{
    let file_name = path.file_name();
    let name = match file_name
    {
        Some(name) => name.to_string_lossy(),
        None => return false,
    };

    let is_listed = EXCLUDED_NAMES
        .iter()
        .any(|excluded_name| name.eq_ignore_ascii_case(excluded_name));
    if is_listed
    {
        return true;
    }

    let lower_case_name = name.to_lowercase();
    EXCLUDED_NAME_PREFIXES.iter().any(|prefix| {
        let lower_case_prefix = prefix.to_lowercase();
        lower_case_name.starts_with(&lower_case_prefix)
    })
}

/// Returns true for items that belong to the system or to programs, rather
/// than to the user, and so should not be moved.
///
/// On all platforms, this is any name starting with a dot. On Windows, it
/// also includes anything with the Hidden or System attribute, such as
/// desktop.ini.
fn is_hidden_or_system(path: &Path, metadata: &fs::Metadata) -> bool
{
    let is_dot_name = is_dot_name(path);
    if is_dot_name
    {
        return true;
    }

    has_hidden_or_system_attributes(metadata)
}

fn is_dot_name(path: &Path) -> bool
{
    let file_name = path.file_name();
    match file_name
    {
        Some(name) =>
        {
            let name = name.to_string_lossy();
            name.starts_with('.')
        }
        None => false,
    }
}

/// Returns true for Windows thumbnail cache files. These are hidden system
/// files, but only caches that Windows rebuilds as needed, so they are
/// moved like any other file.
fn is_thumbnail_cache_file(path: &Path) -> bool
{
    const THUMBNAIL_CACHE_FILES: [&str; 2] = ["Thumbs.db", "ehthumbs.db"];

    let file_name = path.file_name();
    match file_name
    {
        Some(name) =>
        {
            let name = name.to_string_lossy();
            THUMBNAIL_CACHE_FILES
                .iter()
                .any(|cache_name| name.eq_ignore_ascii_case(cache_name))
        }
        None => false,
    }
}

#[cfg(windows)]
fn has_hidden_or_system_attributes(metadata: &fs::Metadata) -> bool
{
    use std::os::windows::fs::MetadataExt;

    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;

    let attributes = metadata.file_attributes();
    let is_hidden = attributes & FILE_ATTRIBUTE_HIDDEN != 0;
    let is_system = attributes & FILE_ATTRIBUTE_SYSTEM != 0;

    is_hidden || is_system
}

#[cfg(not(windows))]
fn has_hidden_or_system_attributes(_metadata: &fs::Metadata) -> bool
{
    // Other platforms have no such attributes; dot names cover hidden items.
    false
}

fn process_entry(
    entry: fs::DirEntry,
    destination: &Path,
    ignore_errors: bool,
) -> Result<()>
{
    let path = entry.path();
    println!("Checking: {}", path.display());

    // Skip junctions, symlinks, and anything that isn't a real file/dir
    let metadata = match fs::symlink_metadata(&path)
    {
        Ok(m) => m,
        Err(e) =>
        {
            if e.kind() == ErrorKind::PermissionDenied
            {
                eprintln!(
                    "  Warning: permission denied accessing {}: {}",
                    path.display(),
                    e
                );
                if ignore_errors
                {
                    return Ok(());
                }
                else
                {
                    return Err(anyhow::anyhow!(
                        "Failed to read metadata {:?}: {}",
                        path,
                        e
                    ));
                }
            }
            else
            {
                if ignore_errors
                {
                    eprintln!(
                        "  Warning: failed to read metadata {:?}: {}",
                        path, e
                    );
                    return Ok(());
                }
                return Err(anyhow::anyhow!(
                    "Failed to read metadata {:?}: {}",
                    path,
                    e
                ));
            }
        }
    };

    if metadata.file_type().is_symlink()
    {
        eprintln!("  Warning: skipping symlink/junction: {}", path.display());
        return Ok(());
    }

    let is_hidden = is_hidden_or_system(&path, &metadata);
    let is_thumbnail_cache = is_thumbnail_cache_file(&path);
    if is_hidden && !is_thumbnail_cache
    {
        println!("  Skipping hidden or system item: {}", path.display());
        return Ok(());
    }

    let is_excluded = is_excluded_name(&path);
    if is_excluded
    {
        println!("  Skipping excluded item: {}", path.display());
        return Ok(());
    }

    // Default options: won't overwrite existing files
    let move_options = CopyOptions::new();

    if path.is_dir()
    {
        // Prefer atomic rename when possible so we can inspect
        // std::io::ErrorKind.
        let file_name = match path.file_name()
        {
            Some(n) => n,
            None =>
            {
                eprintln!(
                    "  Warning: skipping path without file name: {}",
                    path.display()
                );
                return Ok(());
            }
        };
        let target = destination.join(file_name);

        if target.exists()
        {
            eprintln!("  Warning: destination exists for {:?}, skipping", path);
            if ignore_errors
            {
                return Ok(());
            }
            else
            {
                return Err(anyhow::anyhow!("Destination exists: {:?}", path));
            }
        }

        match fs::rename(&path, &target)
        {
            Ok(_) => (),
            Err(e) => match e.kind()
            {
                ErrorKind::AlreadyExists =>
                {
                    eprintln!(
                        "  Warning: destination exists for {:?}, skipping",
                        path
                    );
                    if ignore_errors
                    {
                        return Ok(());
                    }
                    else
                    {
                        return Err(anyhow::anyhow!(
                            "Destination exists: {:?}",
                            path
                        ));
                    }
                }
                ErrorKind::PermissionDenied =>
                {
                    eprintln!(
                        "  Warning: permission denied moving {:?}: {}",
                        path, e
                    );
                    if ignore_errors
                    {
                        return Ok(());
                    }
                    else
                    {
                        return Err(anyhow::anyhow!(
                            "Permission denied moving: {:?}",
                            path
                        ));
                    }
                }
                _ =>
                {
                    // Fall back to fs_extra which can handle cross-volume
                    // moves.
                    match fs_extra::dir::move_dir(
                        &path,
                        destination,
                        &move_options,
                    )
                    {
                        Ok(_) => (),
                        Err(e2) =>
                        {
                            eprintln!(
                                "  Warning: failed to move dir {:?}: {}",
                                path, e2
                            );
                            if ignore_errors
                            {
                                return Ok(());
                            }
                            else
                            {
                                return Err(anyhow::anyhow!(
                                    "Failed to move dir {:?}: {}",
                                    path,
                                    e2
                                ));
                            }
                        }
                    }
                }
            },
        }
    }
    else
    {
        let file_name = match path.file_name()
        {
            Some(n) => n,
            None =>
            {
                eprintln!(
                    "  Warning: skipping file without name: {}",
                    path.display()
                );
                return Ok(());
            }
        };
        let target = destination.join(file_name);
        if target.exists()
        {
            eprintln!("  Warning: destination exists for {:?}, skipping", path);
            if ignore_errors
            {
                return Ok(());
            }
            else
            {
                return Err(anyhow::anyhow!("Destination exists: {:?}", path));
            }
        }

        match fs::rename(&path, &target)
        {
            Ok(_) => (),
            Err(e) => match e.kind()
            {
                ErrorKind::AlreadyExists =>
                {
                    eprintln!(
                        "  Warning: destination exists for {:?}, skipping",
                        path
                    );
                    if ignore_errors
                    {
                        return Ok(());
                    }
                    else
                    {
                        return Err(anyhow::anyhow!(
                            "Destination exists: {:?}",
                            path
                        ));
                    }
                }
                ErrorKind::PermissionDenied =>
                {
                    eprintln!(
                        "  Warning: permission denied moving {:?}: {}",
                        path, e
                    );
                    if ignore_errors
                    {
                        return Ok(());
                    }
                    else
                    {
                        return Err(anyhow::anyhow!(
                            "Permission denied moving: {:?}",
                            path
                        ));
                    }
                }
                _ =>
                {
                    match fs_extra::file::move_file(
                        &path,
                        &target,
                        &fs_extra::file::CopyOptions::new(),
                    )
                    {
                        Ok(_) => (),
                        Err(e2) =>
                        {
                            eprintln!(
                                "  Warning: failed to move file {:?}: {}",
                                path, e2
                            );
                            if ignore_errors
                            {
                                return Ok(());
                            }
                            else
                            {
                                return Err(anyhow::anyhow!(
                                    "Failed to move file {:?}: {}",
                                    path,
                                    e2
                                ));
                            }
                        }
                    }
                }
            },
        }
    }
    Ok(())
}

pub fn process_with_profile(
    ignore_errors: bool,
    user_profile: &Path,
) -> Result<()>
{
    println!("Processing inboxes...");

    let sources = vec![
        "/Documents",
        "/Downloads",
        "/OneDrive/Documents",
        "/OneDrive/Pictures",
    ];

    let destination = user_profile.join("Data").join("Inbox");
    fs::create_dir_all(&destination)?;

    for base_source in &sources
    {
        let source = user_profile.join(base_source.trim_start_matches('/'));
        println!("Processing: {}", source.display());

        if !source.exists()
        {
            println!("  Skipping: not found");
            continue;
        }

        let paths = match fs::read_dir(&source)
        {
            Ok(iter) => iter,
            Err(e) =>
            {
                if e.kind() == ErrorKind::PermissionDenied
                {
                    eprintln!(
                        "  Warning: permission denied reading {}: {}",
                        source.display(),
                        e
                    );
                    continue;
                }
                else
                {
                    return Err(e)
                        .context(format!("Failed to read dir {:?}", source));
                }
            }
        };

        for entry in paths
        {
            let entry = match entry
            {
                Ok(ent) => ent,
                Err(e) =>
                {
                    eprintln!(
                        "  Warning: failed to read entry in {}: {}",
                        source.display(),
                        e
                    );
                    continue;
                }
            };

            let entry_path = entry.path();

            match process_entry(entry, &destination, ignore_errors)
            {
                Ok(_) => (),
                Err(e) =>
                {
                    if ignore_errors
                    {
                        eprintln!(
                            "  Warning: failed to process {}: {}",
                            entry_path.display(),
                            e
                        );
                        continue;
                    }
                    else
                    {
                        return Err(e);
                    }
                }
            }
        }
    }

    Ok(())
}

pub fn process(ignore_errors: bool) -> Result<()>
{
    let key = if cfg!(windows)
    {
        "USERPROFILE"
    }
    else if cfg!(unix)
    {
        "HOME"
    }
    else
    {
        anyhow::bail!("This OS is not supported yet");
    };
    let user_profile = PathBuf::from(env::var(key)?);
    process_with_profile(ignore_errors, &user_profile)
}

pub fn inbox(directory: &str) -> bool
{
    println!("Processing inbox in directory: {}", directory);

    true
}

#[cfg(test)]
fn is_skip_error(e: &std::io::Error) -> bool
{
    matches!(
        e.kind(),
        ErrorKind::PermissionDenied | ErrorKind::AlreadyExists
    )
}

#[cfg(test)]
mod tests
{
    use super::*;
    use std::io;

    #[test]
    fn it_works()
    {
        let result = 4;
        assert_eq!(result, 4);
    }

    #[test]
    fn it_works_again()
    {
        let check = inbox("test_inbox");
        assert!(check);
    }

    #[test]
    fn skip_errors_recognized()
    {
        let perm = io::Error::from(io::ErrorKind::PermissionDenied);
        let exists = io::Error::from(io::ErrorKind::AlreadyExists);
        let other = io::Error::from(io::ErrorKind::NotFound);

        assert!(is_skip_error(&perm));
        assert!(is_skip_error(&exists));
        assert!(!is_skip_error(&other));
    }

    #[test]
    fn integration_skip_on_destination_exists()
    {
        use std::time::{SystemTime, UNIX_EPOCH};

        let base = std::env::temp_dir();
        let t = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();
        let profile = base.join(format!("rusttool_integration_{}", t));

        // Call the processing function with the explicit test profile
        // instead of setting env vars.

        let source_docs = profile.join("Documents");
        fs::create_dir_all(&source_docs).unwrap();
        let src_file = source_docs.join("hello.txt");
        fs::write(&src_file, "hello").unwrap();

        let dest = profile.join("Data").join("Inbox");
        fs::create_dir_all(&dest).unwrap();
        let dest_file = dest.join("hello.txt");
        fs::write(&dest_file, "existing").unwrap();

        assert!(process_with_profile(true, &profile).is_ok());
        assert!(src_file.exists());
        let dest_contents = fs::read_to_string(&dest_file).unwrap();
        assert_eq!(dest_contents, "existing");
    }

    #[cfg(unix)]
    #[test]
    fn integration_permission_denied_unix()
    {
        use std::os::unix::fs::PermissionsExt;
        use std::time::{SystemTime, UNIX_EPOCH};

        let base = std::env::temp_dir();
        let t = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();
        let profile = base.join(format!("rusttool_integration_{}", t));
        // Call processing against the explicit test profile rather than
        // setting HOME.

        let source_docs = profile.join("Documents");
        fs::create_dir_all(&source_docs).unwrap();
        let protected = source_docs.join("protected_dir");
        fs::create_dir_all(&protected).unwrap();

        fs::set_permissions(&protected, fs::Permissions::from_mode(0)).unwrap();

        assert!(process_with_profile(true, &profile).is_ok());

        fs::set_permissions(&protected, fs::Permissions::from_mode(0o755))
            .unwrap();
    }

    #[test]
    fn dot_name_is_detected()
    {
        let dot_file = Path::new("Documents/.config");
        let dot_folder = Path::new("Documents/.vscode");

        let is_dot_file = is_dot_name(dot_file);
        let is_dot_folder = is_dot_name(dot_folder);

        assert!(is_dot_file);
        assert!(is_dot_folder);
    }

    #[test]
    fn normal_name_is_not_dot_name()
    {
        let normal_file = Path::new("Documents/notes.txt");
        let dot_inside_name = Path::new("Documents/version.1.txt");

        let is_normal_file = is_dot_name(normal_file);
        let is_dot_inside_name = is_dot_name(dot_inside_name);

        assert!(!is_normal_file);
        assert!(!is_dot_inside_name);
    }

    #[test]
    fn thumbnail_cache_files_matched_ignoring_case()
    {
        let thumbs = Path::new("Documents/Thumbs.db");
        let upper_case_thumbs = Path::new("Documents/THUMBS.DB");
        let media_center_thumbs = Path::new("Documents/ehthumbs.db");

        let is_thumbs = is_thumbnail_cache_file(thumbs);
        let is_upper_case_thumbs = is_thumbnail_cache_file(upper_case_thumbs);
        let is_media_center_thumbs =
            is_thumbnail_cache_file(media_center_thumbs);

        assert!(is_thumbs);
        assert!(is_upper_case_thumbs);
        assert!(is_media_center_thumbs);
    }

    #[test]
    fn similar_names_are_not_thumbnail_cache_files()
    {
        let backup = Path::new("Documents/Thumbs.db.bak");
        let other_database = Path::new("Documents/data.db");

        let is_backup = is_thumbnail_cache_file(backup);
        let is_other_database = is_thumbnail_cache_file(other_database);

        assert!(!is_backup);
        assert!(!is_other_database);
    }

    #[cfg(windows)]
    #[test]
    fn hidden_and_system_attributes_detected()
    {
        use std::process::Command;

        let folder = std::env::temp_dir()
            .join(format!("rusttool_attributes_{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        let hidden_file = folder.join("hidden.txt");
        let system_file = folder.join("system.txt");
        let normal_file = folder.join("normal.txt");
        fs::write(&hidden_file, "hidden").unwrap();
        fs::write(&system_file, "system").unwrap();
        fs::write(&normal_file, "normal").unwrap();
        let hidden_status =
            Command::new("attrib").arg("+h").arg(&hidden_file).status();
        let system_status =
            Command::new("attrib").arg("+s").arg(&system_file).status();
        assert!(hidden_status.unwrap().success());
        assert!(system_status.unwrap().success());

        let hidden_metadata = fs::symlink_metadata(&hidden_file).unwrap();
        let system_metadata = fs::symlink_metadata(&system_file).unwrap();
        let normal_metadata = fs::symlink_metadata(&normal_file).unwrap();
        let is_hidden = has_hidden_or_system_attributes(&hidden_metadata);
        let is_system = has_hidden_or_system_attributes(&system_metadata);
        let is_normal = has_hidden_or_system_attributes(&normal_metadata);

        assert!(is_hidden);
        assert!(is_system);
        assert!(!is_normal);

        let _ = fs::remove_dir_all(&folder);
    }
}
