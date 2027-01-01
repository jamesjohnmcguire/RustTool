use anyhow::Context;
use anyhow::Result;
use fs_extra::dir::CopyOptions;
use std::env;
use std::fs::{self, ReadDir};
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

pub fn inbox(directory: &str) -> bool
{
    println!("Processing inbox in directory: {}", directory);

    true
}

pub fn process(ignore_errors: bool, dry_run: bool) -> Result<()>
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
    process_with_profile(ignore_errors, dry_run, &user_profile)
}

pub fn process_with_profile(
    ignore_errors: bool,
    dry_run: bool,
    user_profile: &Path,
) -> Result<()>
{
    println!("Processing inboxes...");

    if dry_run
    {
        println!("Dry run: nothing will be moved.");
    }

    let sources = vec!
    [
        "/Documents",
        "/Downloads",
        "/OneDrive/Documents",
        "/OneDrive/Pictures",
    ];

    let destination = user_profile.join("Data").join("Inbox");

    if !dry_run
    {
        fs::create_dir_all(&destination)?;
    }

    for base_source in &sources
    {
        let source = user_profile.join(base_source.trim_start_matches('/'));
        println!("Processing: {}", source.display());

        if !source.exists()
        {
            println!("  Skipping: not found");
            continue;
        }

        let paths = match open_dir(&source)?
        {
            Some(iter) => iter,
            None => continue,
        };

        for entry in paths
        {
            let entry = match entry
            {
                Ok(ent) => ent,
                Err(e) =>
                {
                    let message = format!(
                        "failed to read entry in {}", source.display());
                    display_warning(&message, &e);
                    continue;
                }
            };

            let entry_path = entry.path();

            match process_entry(entry, &destination, ignore_errors, dry_run)
            {
                Ok(_) => (),
                Err(e) =>
                {
                    if ignore_errors
                    {
                        let message = format!(
                            "failed to process {}", entry_path.display());
                        display_warning(&message, &e);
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

fn display_error(message: &str, error: &std::io::Error)
{
    eprintln!("  Error: {}: {}", message, error);
}

fn display_warning(message: &str, error: &impl std::fmt::Display)
{
    eprintln!("  Warning: {}: {}", message, error);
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

fn process_entry(
    entry: fs::DirEntry,
    destination: &Path,
    ignore_errors: bool,
    dry_run: bool,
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

    if dry_run
    {
        report_dry_run(&path, destination);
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

/// Returns Ok(None) if permission to open the directory is denied.
fn open_dir(source: &Path) -> Result<Option<ReadDir>>
{
    let raw_paths = fs::read_dir(source);

    let paths = match raw_paths
    {
        Ok(iter) => Ok(Some(iter)),
        Err(e) if e.kind() == ErrorKind::PermissionDenied =>
        {
            let message = format!(
                "permission denied reading {}", source.display());
            display_warning(&message, &e);
            Ok(None)
        }
        Err(e) =>
        {
            Err(e).with_context(|| format!("Failed to read dir {:?}", source))
        }
    };

    paths
}

/// Reports what would happen to an item, without moving it.
fn report_dry_run(path: &Path, destination: &Path)
{
    let file_name = match path.file_name()
    {
        Some(name) => name,
        None => return,
    };

    let target = destination.join(file_name);
    let target_exists = target.exists();
    if target_exists
    {
        println!("  Would skip, destination exists: {}", path.display());
    }
    else
    {
        println!("  Would move: {}", path.display());
    }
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
mod tests;
