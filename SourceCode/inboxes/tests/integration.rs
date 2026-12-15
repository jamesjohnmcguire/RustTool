use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn make_temp_profile() -> PathBuf
{
    let base = env::temp_dir();
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let dir = base.join(format!("rusttool_test_{}", t));
    let _ = fs::create_dir_all(&dir);
    dir
}

#[test]
fn skip_on_destination_exists()
{
    let profile = make_temp_profile();
    // We'll call the library function with an explicit `profile` instead of
    // setting env vars.

    // Create source Documents with a file
    let source_docs = profile.join("Documents");
    fs::create_dir_all(&source_docs).unwrap();
    let src_file = source_docs.join("hello.txt");
    fs::write(&src_file, "hello").unwrap();

    // Create destination with an existing file of the same name to trigger
    // AlreadyExists
    let dest = profile.join("Data").join("Inbox");
    fs::create_dir_all(&dest).unwrap();
    let dest_file = dest.join("hello.txt");
    fs::write(&dest_file, "existing").unwrap();

    // Run processing; should not panic and should skip the existing destination
    assert!(inboxes::process_with_profile(true, false, &profile).is_ok());

    // Source should still exist (skipped)
    assert!(src_file.exists());

    // Destination should be unchanged
    let dest_contents = fs::read_to_string(&dest_file).unwrap();
    assert_eq!(dest_contents, "existing");
}

#[cfg(unix)]
#[test]
fn permission_denied_skipped_unix()
{
    use std::os::unix::fs::PermissionsExt;

    let profile = make_temp_profile();

    let source_docs = profile.join("Documents");
    fs::create_dir_all(&source_docs).unwrap();
    let protected = source_docs.join("protected_dir");
    fs::create_dir_all(&protected).unwrap();

    // Remove all permissions to cause PermissionDenied on Unix
    fs::set_permissions(&protected, fs::Permissions::from_mode(0)).unwrap();

    // Should not panic and should return Ok (skipping the protected dir)
    assert!(inboxes::process_with_profile(true, false, &profile).is_ok());

    // Restore perms for cleanup
    fs::set_permissions(&protected, fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(windows)]
#[test]
fn permission_denied_skipped_windows()
{
    use std::process::Command;

    let profile = make_temp_profile();

    let source_docs = profile.join("Documents");
    fs::create_dir_all(&source_docs).unwrap();
    let protected = source_docs.join("protected_dir");
    fs::create_dir_all(&protected).unwrap();

    let username =
        std::env::var("USERNAME").unwrap_or_else(|_| String::from(""));

    // Try to deny full control for the current user on the protected dir.
    // This may require elevated rights.
    let deny_status = Command::new("icacls")
        .arg(&protected)
        .arg("/deny")
        .arg(format!("{}:F", username))
        .status();

    // If we couldn't run icacls or it failed (likely due to lack of
    // privileges), skip this test.
    let deny_ok = match deny_status
    {
        Ok(s) if s.success() => true,
        Ok(s) =>
        {
            eprintln!(
                "icacls returned non-success: {} - skipping Windows \
                 permission test",
                s
            );
            false
        }
        Err(e) =>
        {
            eprintln!(
                "failed to run icacls ({}), skipping Windows permission test",
                e
            );
            false
        }
    };

    if !deny_ok
    {
        return;
    }

    // Running process() should not panic and should skip the protected dir
    let res = inboxes::process_with_profile(true, false, &profile);

    // Try to remove the deny ACE we added. Use /remove:d to remove deny
    // entries; if that fails, try /grant.
    let _ = Command::new("icacls")
        .arg(&protected)
        .arg("/remove:d")
        .arg(&username)
        .status();

    let _ = Command::new("icacls")
        .arg(&protected)
        .arg("/grant")
        .arg(format!("{}:F", username))
        .status();

    assert!(res.is_ok());
}

#[cfg(windows)]
#[test]
fn hidden_system_files_skipped_except_thumbnail_caches()
{
    use std::process::Command;

    // Own folder, so tests running in parallel can't share it.
    let profile = env::temp_dir()
        .join(format!("rusttool_hidden_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&profile);
    let source_docs = profile.join("Documents");
    fs::create_dir_all(&source_docs).unwrap();
    // Not on the exclude list, so only the attributes can protect it.
    let hidden_file = source_docs.join("hidden_system.dat");
    let thumbs_db = source_docs.join("Thumbs.db");
    let normal_file = source_docs.join("normal.txt");
    fs::write(&hidden_file, "hidden").unwrap();
    fs::write(&thumbs_db, "thumbs").unwrap();
    fs::write(&normal_file, "normal").unwrap();
    for file in [&hidden_file, &thumbs_db]
    {
        let status = Command::new("attrib")
            .arg("+h")
            .arg("+s")
            .arg(file)
            .status();
        assert!(status.unwrap().success());
    }

    let result = inboxes::process_with_profile(true, false, &profile);

    let inbox = profile.join("Data").join("Inbox");
    assert!(result.is_ok());
    assert!(hidden_file.exists());
    assert!(!inbox.join("hidden_system.dat").exists());
    assert!(!thumbs_db.exists());
    assert!(inbox.join("Thumbs.db").exists());
    assert!(!normal_file.exists());
    assert!(inbox.join("normal.txt").exists());

    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn excluded_items_skipped()
{
    // Own folder, so tests running in parallel can't share it.
    let profile = env::temp_dir()
        .join(format!("rusttool_exclude_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&profile);
    let source_docs = profile.join("Documents");
    let source_downloads = profile.join("Downloads");
    let office_templates = source_docs.join("Custom Office Templates");
    let iis_express = source_docs.join("IISEXPRESS");
    let visual_studio = source_docs.join("Visual Studio 2022");
    let biglybt = source_downloads.join("BiglyBT Downloads");
    let main = source_docs.join("Main");
    let normal_file = source_downloads.join("normal.txt");
    for folder in [&office_templates, &iis_express, &visual_studio, &biglybt]
    {
        fs::create_dir_all(folder).unwrap();
    }
    fs::create_dir_all(&main).unwrap();
    fs::write(&normal_file, "normal").unwrap();

    let result = inboxes::process_with_profile(true, false, &profile);

    let inbox = profile.join("Data").join("Inbox");
    assert!(result.is_ok());
    for folder in [&office_templates, &iis_express, &visual_studio, &biglybt]
    {
        let name = folder.file_name().unwrap();
        assert!(folder.exists());
        assert!(!inbox.join(name).exists());
    }
    assert!(!main.exists());
    assert!(inbox.join("Main").exists());
    assert!(!normal_file.exists());
    assert!(inbox.join("normal.txt").exists());

    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn dry_run_moves_nothing()
{
    // Own folder, so tests running in parallel can't share it.
    let profile = env::temp_dir()
        .join(format!("rusttool_dry_run_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&profile);
    let source_docs = profile.join("Documents");
    let folder = source_docs.join("Main");
    let file = source_docs.join("normal.txt");
    fs::create_dir_all(&folder).unwrap();
    fs::write(&file, "normal").unwrap();
    // Inbox already exists, so a real move would succeed.
    let inbox = profile.join("Data").join("Inbox");
    fs::create_dir_all(&inbox).unwrap();

    let result = inboxes::process_with_profile(true, true, &profile);

    assert!(result.is_ok());
    assert!(folder.exists());
    assert!(file.exists());
    assert!(!inbox.join("Main").exists());
    assert!(!inbox.join("normal.txt").exists());

    let _ = fs::remove_dir_all(&profile);
}

#[test]
fn dry_run_does_not_create_inbox()
{
    // Own folder, so tests running in parallel can't share it.
    let profile = env::temp_dir()
        .join(format!("rusttool_dry_run_inbox_{}", std::process::id()));
    let _ = fs::remove_dir_all(&profile);
    let source_docs = profile.join("Documents");
    fs::create_dir_all(&source_docs).unwrap();

    let result = inboxes::process_with_profile(true, true, &profile);

    let inbox = profile.join("Data").join("Inbox");
    assert!(result.is_ok());
    assert!(!inbox.exists());

    let _ = fs::remove_dir_all(&profile);
}
