use slint::{ComponentHandle, Global};

use super::*;
use crate::testing::{
    click_id, count_id, folder, keyed, remove_dir_retry, settle, state_for, window,
};

/// A settings file of the test's own, gone again at the end.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "greycard-workspace-{tag}-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        crate::settings::use_file(Some(dir.join("settings.json")));
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        crate::settings::use_file(None);
        remove_dir_retry(&self.0);
    }
}

/// Every section the menu names is one its view has, so a section
/// renamed or moved to another tab is caught here.
#[test]
fn the_menu_names_the_panels_own_parts() {
    for group in GROUPS {
        for (name, _) in group.parts {
            let there = if group.view == "tool" {
                crate::sidebars::DEVELOP_TOOLS.iter().any(|t| t.id == *name)
            } else {
                crate::panel::order::VIEWS
                    .iter()
                    .any(|v| v.name == group.view && v.first.contains(name))
            };
            assert!(there, "{}/{name}", group.view);
        }
    }
}

#[test]
fn a_section_put_away_goes_from_edit_and_is_kept() {
    let scratch = Scratch::new("section");
    let app = window(3);
    install(&app);
    let (_state, _worker) = state_for(&app, folder(3));
    app.invoke_select(0);
    settle(&app);
    let sections = |app: &App| count_id(app, "LookSection::root");
    assert_eq!(sections(&app), 1);
    let store = WorkspaceState::get(&app);
    store.invoke_part_toggled("develop/look".into());
    settle(&app);
    assert_eq!(sections(&app), 0);
    assert_eq!(store.get_away_count(), 1);
    assert_eq!(Settings::load().parts_away, ["develop/look"]);
    // The next run opens the same.
    let next = window(3);
    install(&next);
    restore(&next, &Settings::load());
    settle(&next);
    assert_eq!(sections(&next), 0);
    let (_state, _worker) = state_for(&next, folder(3));
    next.invoke_select(0);
    settle(&next);
    assert_eq!(sections(&next), 0);
    WorkspaceState::get(&next).invoke_show_all();
    settle(&next);
    assert_eq!(sections(&next), 1);
    assert!(Settings::load().parts_away.is_empty());
    drop(scratch);
}

#[test]
fn a_tab_put_away_takes_its_button_and_dot() {
    let scratch = Scratch::new("tab");
    let app = window(3);
    install(&app);
    let (state, _worker) = state_for(&app, folder(3));
    app.invoke_select(0);
    settle(&app);
    assert!(keyed(&app, "StripIcon::root", "film").is_some());
    WorkspaceState::get(&app).invoke_part_toggled("tool/crop".into());
    settle(&app);
    assert!(keyed(&app, "StripIcon::root", "crop").is_none());
    assert!(keyed(&app, "StripIcon::root", "film").is_some());
    let mut edit = greycard_edit::Edit::default();
    edit.film.enabled = true;
    crate::sidebars::show_tool_dots(&state.borrow(), &app, &edit);
    let tools: Vec<_> = app.get_develop_tools().iter().map(|t| t.id).collect();
    let dots: Vec<_> = app.get_develop_tool_dots().iter().collect();
    assert_eq!(tools.len(), dots.len());
    let film = tools.iter().position(|t| t == "film").unwrap();
    assert!(dots[film], "the film's dot is the film's");
    drop(scratch);
}

#[test]
fn the_modules_go_to_the_top_bar_and_work_there() {
    let scratch = Scratch::new("modules");
    let app = window(3);
    install(&app);
    let (_state, _worker) = state_for(&app, folder(3));
    settle(&app);
    let was = app.get_edge_l();
    assert!(was > 0.0);
    WorkspaceState::get(&app).invoke_modules_toggled();
    settle(&app);
    assert_eq!(app.get_edge_l(), 0.0, "the left strip gives up its room");
    assert!(Settings::load().modules_top);
    let button = keyed(&app, "ModuleButton::root", "library").expect("Library in the top bar");
    assert!(button.absolute_position().y < app.get_top_h());
    assert!(keyed(&app, "ModuleButton::root", "settings").is_some());
    WorkspaceState::get(&app).invoke_modules_toggled();
    settle(&app);
    assert_eq!(app.get_edge_l(), was);
    drop(scratch);
}

#[test]
fn the_filmstrip_runs_down_the_left() {
    let scratch = Scratch::new("strip");
    let app = window(40);
    install(&app);
    let (_state, _worker) = state_for(&app, folder(40));
    app.invoke_select(0);
    settle(&app);
    assert!(app.get_strip_room() > 0.0);
    let edge = app.get_edge_l();
    WorkspaceState::get(&app).invoke_strip_toggled();
    settle(&app);
    assert_eq!(app.get_strip_room(), 0.0, "nothing along the foot");
    assert!(app.get_strip_side_w() > 124.0);
    assert_eq!(app.get_edge_l(), edge + app.get_strip_side_w());
    let cell =
        |row: i32| keyed(&app, "Filmstrip::cell", row).map(|c| (c.absolute_position(), c.size()));
    let (first, second) = (cell(0).expect("row 0"), cell(1).expect("row 1"));
    assert_eq!(first.0.x, second.0.x);
    assert!(
        second.0.y >= first.0.y + first.1.height,
        "one under another"
    );
    // A click on a cell chooses it.
    crate::testing::click(&app, second.0.x + 40.0, second.0.y + 60.0);
    settle(&app);
    assert_eq!(app.get_selected(), 1);
    // The last frame chosen is scrolled to, and is whole in the window.
    app.invoke_select(39);
    settle(&app);
    let last = cell(39).expect("the last row");
    let foot = app
        .window()
        .size()
        .to_logical(app.window().scale_factor())
        .height;
    assert!(last.0.y + last.1.height <= foot, "{last:?} in {foot}");
    // Put away, a handle is left at the side.
    app.set_strip_hidden(true);
    settle(&app);
    assert!(app.get_edge_l() < edge + 40.0);
    click_id(&app, "App::strip-side-handle");
    settle(&app);
    assert!(!app.get_strip_hidden());
    WorkspaceState::get(&app).invoke_strip_toggled();
    settle(&app);
    assert_eq!(app.get_edge_l(), edge);
    assert!(app.get_strip_room() > 0.0);
    drop(scratch);
}

/// The upright strip's cell and column as the window has them.
#[test]
fn the_windows_column_is_the_layouts() {
    let app = window(3);
    install(&app);
    let (_state, _worker) = state_for(&app, folder(3));
    app.invoke_select(0);
    settle(&app);
    for photo in [60.0, 91.0, 133.0] {
        app.set_strip_size(photo);
        WorkspaceState::get(&app).set_strip_left(true);
        settle(&app);
        let photo = app.get_strip_photo();
        let cell = keyed(&app, "Filmstrip::cell", 0).expect("a cell");
        assert_eq!(cell.size().width, crate::strip::column(photo));
        assert_eq!(cell.size().height, photo + crate::strip::CELL_REST);
    }
}

/// The workspace for the owner's eye, drawn by Slint's software
/// renderer. Run with `GREYCARD_WORKSPACE_CAPTURES=DIR` and `--ignored`.
#[test]
#[ignore]
fn capture_the_workspace() {
    let Some(dir) = std::env::var_os("GREYCARD_WORKSPACE_CAPTURES") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let scratch = Scratch::new("captures");
    crate::testing::drawing_backend();
    let app = window(24);
    if let Some(language) = std::env::var_os("GREYCARD_WORKSPACE_LANGUAGE") {
        crate::panel::prefs::start_language(&app, &language.to_string_lossy());
        crate::sidebars::show(&app);
    }
    install(&app);
    crate::panel::order::install(&app);
    let (_state, _worker) = state_for(&app, folder(24));
    app.invoke_select(2);
    let shot = |name: &str| {
        app.window()
            .set_size(slint::LogicalSize::new(1600.0, 1000.0));
        for _ in 0..8 {
            i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(200));
            settle(&app);
        }
        let s = app.window().take_snapshot().expect("a drawing backend");
        image::RgbaImage::from_raw(s.width(), s.height(), s.as_bytes().to_vec())
            .unwrap()
            .save(dir.join(format!("{name}.png")))
            .unwrap();
    };
    shot("1-before");
    let store = WorkspaceState::get(&app);
    store.invoke_modules_toggled();
    store.invoke_strip_toggled();
    shot("2-top-and-left");
    for name in [
        "look",
        "camera",
        "mixer",
        "black-and-white",
        "grading",
        "tint",
        "noise",
        "lens",
        "output-sharpen",
        "proof",
        "monitor",
        "demosaic",
    ] {
        store.invoke_part_toggled(format!("develop/{name}").into());
    }
    store.invoke_part_toggled("tool/film".into());
    shot("3-own-sections");
    app.set_workspace_shown(true);
    shot("4-menu");
    drop(scratch);
}
