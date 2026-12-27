use super::*;
use std::io;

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
fn excluded_names_matched()
{
    let office_templates = Path::new("Documents/Custom Office Templates");
    let outlook_files = Path::new("Documents/Outlook Files");
    let desktop_ini = Path::new("Downloads/desktop.ini");

    let is_office_templates = is_excluded_name(office_templates);
    let is_outlook_files = is_excluded_name(outlook_files);
    let is_desktop_ini = is_excluded_name(desktop_ini);

    assert!(is_office_templates);
    assert!(is_outlook_files);
    assert!(is_desktop_ini);
}

#[test]
fn excluded_names_matched_ignoring_case()
{
    let upper_case = Path::new("Documents/IISEXPRESS");
    let lower_case = Path::new("Downloads/biglybt downloads");
    let upper_case_desktop_ini = Path::new("Documents/DESKTOP.INI");

    let is_upper_case = is_excluded_name(upper_case);
    let is_lower_case = is_excluded_name(lower_case);
    let is_upper_case_desktop_ini = is_excluded_name(upper_case_desktop_ini);

    assert!(is_upper_case);
    assert!(is_lower_case);
    assert!(is_upper_case_desktop_ini);
}

#[test]
fn excluded_prefix_matched_ignoring_case()
{
    let version_18 = Path::new("Documents/Visual Studio 18");
    let version_2022 = Path::new("Documents/visual studio 2022");
    let prefix_only = Path::new("Documents/Visual Studio");

    let is_version_18 = is_excluded_name(version_18);
    let is_version_2022 = is_excluded_name(version_2022);
    let is_prefix_only = is_excluded_name(prefix_only);

    assert!(is_version_18);
    assert!(is_version_2022);
    assert!(is_prefix_only);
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

    assert!(process_with_profile(true, false, &profile).is_ok());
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

    assert!(process_with_profile(true, false, &profile).is_ok());

    fs::set_permissions(&protected, fs::Permissions::from_mode(0o755)).unwrap();
}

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
fn other_names_not_excluded()
{
    let main = Path::new("Documents/Main");
    let similar_name = Path::new("Documents/Outlook Files Backup");
    let prefix_not_at_start = Path::new("Documents/My Visual Studio");
    let normal_file = Path::new("Downloads/notes.txt");

    let is_main = is_excluded_name(main);
    let is_similar_name = is_excluded_name(similar_name);
    let is_prefix_not_at_start = is_excluded_name(prefix_not_at_start);
    let is_normal_file = is_excluded_name(normal_file);

    assert!(!is_main);
    assert!(!is_similar_name);
    assert!(!is_prefix_not_at_start);
    assert!(!is_normal_file);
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
fn thumbnail_cache_files_matched_ignoring_case()
{
    let thumbs = Path::new("Documents/Thumbs.db");
    let upper_case_thumbs = Path::new("Documents/THUMBS.DB");
    let media_center_thumbs = Path::new("Documents/ehthumbs.db");

    let is_thumbs = is_thumbnail_cache_file(thumbs);
    let is_upper_case_thumbs = is_thumbnail_cache_file(upper_case_thumbs);
    let is_media_center_thumbs = is_thumbnail_cache_file(media_center_thumbs);

    assert!(is_thumbs);
    assert!(is_upper_case_thumbs);
    assert!(is_media_center_thumbs);
}
