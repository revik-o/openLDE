use std::error::Error;
use std::fs::{create_dir_all, remove_file, write};
use std::io::Result as IoResult;
use std::path::{Path, PathBuf};

use openlde_application_launch::{IconFormat, IconRequest, IconThemes};
use tempfile::{TempDir, tempdir};

type TestResult = Result<(), Box<dyn Error>>;
type ThemeRoot = Result<(TempDir, PathBuf), Box<dyn Error>>;

const SINGLE_DIRECTORY_INDEX: &str = "Directories=48x48/apps\n[48x48/apps]\nSize=48\nType=Fixed\n";

const SIZED_INDEX: &str = "Directories=fixed32,fixed64,threshold40,scalable\n[fixed32]\nSize=32\nType=Fixed\n[fixed64]\nSize=64\nType=Fixed\n[threshold40]\nSize=40\nType=Threshold\nThreshold=4\nMinSize=36\nMaxSize=44\n[scalable]\nSize=128\nType=Scalable\nMinSize=96\nMaxSize=256\n";

fn write_theme(icons_root: &Path, theme: &str, index_body: &str) -> IoResult<()> {
    let theme_directory = icons_root.join(theme);
    create_dir_all(&theme_directory)?;
    write(
        theme_directory.join("index.theme"),
        format!("[Icon Theme]\nName={theme}\n{index_body}"),
    )
}

fn write_icon(directory: &Path, file_name: &str) -> IoResult<PathBuf> {
    create_dir_all(directory)?;
    let path = directory.join(file_name);
    write(&path, "icon")?;
    Ok(path)
}

fn request_for(name: &str, size: u32) -> IconRequest {
    IconRequest::builder()
        .name(name)
        .size(size)
        .scale(1)
        .build()
}

fn directory_name_of(path: &Path) -> Option<String> {
    path.parent()
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
}

fn sized_theme_root() -> ThemeRoot {
    let workspace = tempdir()?;
    let icons_root = workspace.path().join("icons");
    write_theme(&icons_root, "Sized", SIZED_INDEX)?;
    ["fixed32", "fixed64", "threshold40"]
        .iter()
        .try_for_each(|directory| {
            write_icon(&icons_root.join("Sized").join(directory), "sized-icon.png").map(drop)
        })?;
    write_icon(&icons_root.join("Sized/scalable"), "sized-icon.svg")?;
    Ok((workspace, icons_root))
}

#[test]
fn icon_is_found_in_inherited_theme() -> TestResult {
    let workspace = tempdir()?;
    let icons_root = workspace.path().join("icons");
    write_theme(
        &icons_root,
        "Child",
        &format!("Inherits=Parent\n{SINGLE_DIRECTORY_INDEX}"),
    )?;
    write_theme(&icons_root, "Parent", SINGLE_DIRECTORY_INDEX)?;
    write_theme(&icons_root, "hicolor", SINGLE_DIRECTORY_INDEX)?;
    let inherited = write_icon(
        &icons_root.join("Parent/48x48/apps"),
        "org.gnome.Calculator.png",
    )?;
    write_icon(
        &icons_root.join("hicolor/48x48/apps"),
        "org.gnome.Calculator.png",
    )?;
    let themes = IconThemes::builder()
        .base_directories(vec![icons_root])
        .theme_name("Child")
        .build();

    let found = themes
        .lookup(&request_for("org.gnome.Calculator", 48))
        .expect("the icon of the inherited theme should be found");

    assert_eq!(found.path, inherited);
    assert_eq!(found.format, IconFormat::Png);
    Ok(())
}

#[test]
fn nearest_size_is_chosen() -> TestResult {
    let (_workspace, icons_root) = sized_theme_root()?;
    let themes = IconThemes::builder()
        .base_directories(vec![icons_root])
        .theme_name("Sized")
        .build();
    let chosen_directory = |size: u32| {
        themes
            .lookup(&request_for("sized-icon", size))
            .and_then(|found| directory_name_of(&found.path))
    };

    assert_eq!(chosen_directory(64).as_deref(), Some("fixed64"));
    assert_eq!(chosen_directory(42).as_deref(), Some("threshold40"));
    assert_eq!(chosen_directory(200).as_deref(), Some("scalable"));
    assert_eq!(chosen_directory(20).as_deref(), Some("fixed32"));
    assert_eq!(chosen_directory(60).as_deref(), Some("fixed64"));
    assert_eq!(
        themes
            .lookup(&request_for("sized-icon", 200))
            .map(|found| found.format),
        Some(IconFormat::Svg)
    );
    Ok(())
}

#[test]
fn missing_icon_falls_back_to_hicolor() -> TestResult {
    let workspace = tempdir()?;
    let icons_root = workspace.path().join("icons");
    let pixmaps = workspace.path().join("pixmaps");
    write_theme(&icons_root, "Lonely", SINGLE_DIRECTORY_INDEX)?;
    write_theme(&icons_root, "hicolor", SINGLE_DIRECTORY_INDEX)?;
    let hicolor_directory = icons_root.join("hicolor/48x48/apps");
    let in_hicolor = write_icon(&hicolor_directory, "only-in-hicolor.png")?;
    let in_both = write_icon(&hicolor_directory, "in-both.png")?;
    write_icon(&pixmaps, "in-both.png")?;
    let unthemed = write_icon(&pixmaps, "only-in-pixmaps.png")?;
    let themes = IconThemes::builder()
        .base_directories(vec![icons_root, pixmaps])
        .theme_name("Lonely")
        .build();
    let path_of = |name: &str| {
        themes
            .lookup(&request_for(name, 48))
            .map(|found| found.path)
    };

    assert_eq!(path_of("only-in-hicolor"), Some(in_hicolor));
    assert_eq!(path_of("in-both"), Some(in_both));
    assert_eq!(path_of("only-in-pixmaps"), Some(unthemed));
    assert_eq!(path_of("found-nowhere"), None);
    Ok(())
}

fn nearest_directory(
    index_body: &str,
    directories: &[&str],
    size: u32,
) -> Result<Option<String>, Box<dyn Error>> {
    let workspace = tempdir()?;
    let icons_root = workspace.path().join("icons");
    write_theme(&icons_root, "Probe", index_body)?;
    directories.iter().try_for_each(|directory| {
        write_icon(&icons_root.join("Probe").join(directory), "probe-icon.png").map(drop)
    })?;
    let themes = IconThemes::builder()
        .base_directories(vec![icons_root])
        .theme_name("Probe")
        .build();
    Ok(themes
        .lookup(&request_for("probe-icon", size))
        .and_then(|found| directory_name_of(&found.path)))
}

#[test]
#[ignore = "T-2014: failing until implemented"]
fn threshold_distance_uses_minimum_size() -> TestResult {
    let wide_minimum = "Directories=fixed40,wide\n[fixed40]\nSize=40\nType=Fixed\n[wide]\nSize=64\nType=Threshold\nThreshold=2\nMinSize=32\nMaxSize=96\n";
    let narrow_minimum = "Directories=fixed33,narrow\n[fixed33]\nSize=33\nType=Fixed\n[narrow]\nSize=40\nType=Threshold\nThreshold=10\nMinSize=36\nMaxSize=44\n";

    assert_eq!(
        nearest_directory(wide_minimum, &["fixed40", "wide"], 20)?.as_deref(),
        Some("wide")
    );
    assert_eq!(
        nearest_directory(narrow_minimum, &["fixed33", "narrow"], 25)?.as_deref(),
        Some("fixed33")
    );
    Ok(())
}

#[test]
#[ignore = "T-2014: failing until implemented"]
fn threshold_distance_uses_maximum_size() -> TestResult {
    let wide_maximum = "Directories=fixed115,wide\n[fixed115]\nSize=115\nType=Fixed\n[wide]\nSize=100\nType=Threshold\nThreshold=2\nMinSize=90\nMaxSize=120\n";
    let narrow_maximum = "Directories=fixed107,narrow\n[fixed107]\nSize=107\nType=Fixed\n[narrow]\nSize=100\nType=Threshold\nThreshold=10\nMinSize=90\nMaxSize=104\n";

    assert_eq!(
        nearest_directory(wide_maximum, &["fixed115", "wide"], 200)?.as_deref(),
        Some("wide")
    );
    assert_eq!(
        nearest_directory(narrow_maximum, &["fixed107", "narrow"], 130)?.as_deref(),
        Some("fixed107")
    );
    Ok(())
}

#[test]
fn exact_directory_beats_scalable_when_both_match() -> TestResult {
    let overlapping = "Directories=fixed128,scalable\n[fixed128]\nSize=128\nType=Fixed\n[scalable]\nSize=128\nType=Scalable\nMinSize=96\nMaxSize=256\n";
    let directories = ["fixed128", "scalable"];

    assert_eq!(
        nearest_directory(overlapping, &directories, 128)?.as_deref(),
        Some("fixed128")
    );
    assert_eq!(
        nearest_directory(overlapping, &directories, 100)?.as_deref(),
        Some("scalable")
    );
    Ok(())
}

#[test]
fn absolute_path_name_is_returned_as_is() -> TestResult {
    let workspace = tempdir()?;
    let icons_root = workspace.path().join("icons");
    write_theme(&icons_root, "Lonely", SINGLE_DIRECTORY_INDEX)?;
    let vector = write_icon(&workspace.path().join("custom"), "custom-icon.svg")?;
    let missing = workspace.path().join("custom/missing-icon.svg");
    let themes = IconThemes::builder()
        .base_directories(vec![icons_root])
        .theme_name("Lonely")
        .build();
    let lookup_path = |path: &Path| themes.lookup(&request_for(&path.to_string_lossy(), 48));

    let found = lookup_path(&vector).expect("an existing absolute path should be returned");

    assert_eq!(found.path, vector);
    assert_eq!(found.format, IconFormat::Svg);
    assert_eq!(lookup_path(&missing), None);
    Ok(())
}

#[test]
fn clear_cache_forgets_earlier_results() -> TestResult {
    let workspace = tempdir()?;
    let icons_root = workspace.path().join("icons");
    write_theme(&icons_root, "Cached", SINGLE_DIRECTORY_INDEX)?;
    let directory = icons_root.join("Cached/48x48/apps");
    let themes = IconThemes::builder()
        .base_directories(vec![icons_root])
        .theme_name("Cached")
        .build();
    let request = request_for("cached-icon", 48);
    let path_found = || themes.lookup(&request).map(|found| found.path);

    assert_eq!(path_found(), None);
    let icon = write_icon(&directory, "cached-icon.png")?;
    assert_eq!(path_found(), None);
    themes.clear_cache();
    assert_eq!(path_found(), Some(icon.clone()));
    remove_file(&icon)?;
    assert_eq!(path_found(), Some(icon));
    themes.clear_cache();
    assert_eq!(path_found(), None);
    Ok(())
}
