use std::error::Error;
use std::fs::{create_dir_all, write};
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
#[ignore = "T-2014: failing until implemented"]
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
#[ignore = "T-2014: failing until implemented"]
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
#[ignore = "T-2014: failing until implemented"]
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
