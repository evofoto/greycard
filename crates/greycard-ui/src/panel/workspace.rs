//! The workspace as the user lays it out: the modules in the top bar or
//! the left strip, the filmstrip along the foot or down the left side,
//! and which of Develop's tabs and sections are on show. The top bar's
//! menu changes them, and each change is written at once.
//!
//! A section put away is only not drawn. What it did to a frame stays
//! in the edit and in the picture, its place in the order is kept, and
//! the Masks tab, whose sections are a mask's own, shows them all.

use slint::{ComponentHandle, Global, Model, ModelRc, VecModel};

use crate::settings::Settings;
use crate::{App, STATE, WorkspacePart, WorkspaceState, tr};

/// A group of the menu: its heading, the view its keys start with, and
/// its parts by name, as `panel::order` and `sidebars` have them.
struct Group {
    heading: fn() -> String,
    view: &'static str,
    parts: &'static [(&'static str, fn() -> String)],
}

/// Every part that can be put away. The Edit tab cannot, so the panel
/// always has somewhere to be; nor Masks' and Retouch's sections, which
/// go with their tabs.
const GROUPS: &[Group] = &[
    Group {
        // Workspace menu: over Develop's tabs
        heading: || tr!("TABS"),
        view: "tool",
        parts: &[
            ("crop", || tr!("Crop")),
            ("masks", || tr!("Masks")),
            ("remove", || tr!("Retouch")),
            ("effects", || tr!("Effects")),
            ("film", || tr!("Film")),
        ],
    },
    Group {
        // Workspace menu: over the Edit tab's sections
        heading: || tr!("EDIT SECTIONS"),
        view: "develop",
        parts: &[
            ("look", || tr!("LOOK")),
            ("white-balance", || tr!("WHITE BALANCE")),
            ("camera", || tr!("CAMERA PROFILE")),
            ("light", || tr!("LIGHT")),
            ("color", || tr!("COLOR")),
            ("curves", || tr!("CURVES")),
            ("mixer", || tr!("COLOR MIXER")),
            ("black-and-white", || tr!("BLACK & WHITE")),
            ("grading", || tr!("COLOR GRADING")),
            ("tint", || tr!("TINT")),
            ("noise", || tr!("NOISE")),
            ("lens", || tr!("LENS")),
            ("detail", || tr!("DETAIL")),
            ("sharpen", || tr!("SHARPEN")),
            ("output-sharpen", || tr!("OUTPUT SHARPEN")),
            ("proof", || tr!("SOFT PROOF")),
            ("monitor", || tr!("MONITOR")),
            ("demosaic", || tr!("DEMOSAIC")),
        ],
    },
    Group {
        // Workspace menu: over the Crop tab's sections
        heading: || tr!("CROP SECTIONS"),
        view: "crop",
        parts: &[
            ("crop", || tr!("CROP")),
            ("rotate", || tr!("ROTATE")),
            ("perspective", || tr!("PERSPECTIVE")),
        ],
    },
    Group {
        // Workspace menu: over the Effects tab's sections
        heading: || tr!("EFFECTS SECTIONS"),
        view: "effects",
        parts: &[
            ("vignette", || tr!("VIGNETTE")),
            ("grain", || tr!("GRAIN")),
            ("bloom", || tr!("BLOOM")),
            ("halation", || tr!("HALATION")),
            ("diffusion", || tr!("DIFFUSION")),
            ("lens-blur", || tr!("LENS BLUR")),
        ],
    },
    Group {
        // Workspace menu: over the Film tab's sections
        heading: || tr!("FILM SECTIONS"),
        view: "film",
        parts: &[("negative", || tr!("NEGATIVE")), ("film", || tr!("FILM"))],
    },
];

fn key(view: &str, name: &str) -> String {
    format!("{view}/{name}")
}

/// The keys of the parts put away, as the window holds them.
fn parts_away(app: &App) -> Vec<String> {
    WorkspaceState::get(app)
        .get_parts()
        .iter()
        .filter(|p| !p.heading && !p.on)
        .map(|p| p.key.to_string())
        .collect()
}

/// Whether the part `name` of `view` is put away.
pub(crate) fn away(app: &App, view: &str, name: &str) -> bool {
    let key = key(view, name);
    WorkspaceState::get(app)
        .get_parts()
        .iter()
        .any(|p| !p.heading && !p.on && p.key == key.as_str())
}

/// The menu's rows with the parts named in `away` off, and everything
/// that follows them asked again.
fn put(app: &App, away: &[String]) {
    let mut rows = Vec::new();
    let mut count = 0;
    for group in GROUPS {
        rows.push(WorkspacePart {
            key: group.view.into(),
            name: (group.heading)().into(),
            heading: true,
            on: true,
        });
        for (name, title) in group.parts {
            let key = key(group.view, name);
            let on = !away.contains(&key);
            count += i32::from(!on);
            rows.push(WorkspacePart {
                key: key.into(),
                name: title().into(),
                heading: false,
                on,
            });
        }
    }
    let store = WorkspaceState::get(app);
    // The rows changed in place where they are the same parts, so the
    // open menu keeps its switches and where it is scrolled to.
    let held = store.get_parts();
    if held.row_count() == rows.len() {
        for (i, row) in rows.into_iter().enumerate() {
            if held.row_data(i).as_ref() != Some(&row) {
                held.set_row_data(i, row);
            }
        }
    } else {
        store.set_parts(ModelRc::new(VecModel::from(rows)));
    }
    store.set_away_count(count);
    store.set_revision(store.get_revision().wrapping_add(1));
}

/// The rows in the language in use, what is put away as it was.
pub(crate) fn show(app: &App) {
    let away = parts_away(app);
    put(app, &away);
}

/// The workspace the settings keep.
pub(crate) fn restore(app: &App, kept: &Settings) {
    let store = WorkspaceState::get(app);
    store.set_modules_top(kept.modules_top);
    store.set_strip_left(kept.strip_left);
    put(app, &kept.parts_away);
    crate::sidebars::show_develop_tools(app);
}

/// The parts put away changed to `away` by hand: shown and written.
fn changed(app: &App, away: &[String]) {
    put(app, away);
    crate::sidebars::show_develop_tools(app);
    if let Some(state) = STATE.with(|s| s.borrow().clone())
        && let Ok(st) = state.try_borrow()
    {
        crate::sidebars::show_tool_dots(&st, app, &st.develop.edit);
    }
    let away = parts_away(app);
    Settings::change(|s| s.parts_away = away);
}

pub(crate) fn install(app: &App) {
    let store = WorkspaceState::get(app);
    let weak = app.as_weak();
    store.on_away(move |view, name, _| weak.upgrade().is_some_and(|app| away(&app, &view, &name)));
    let weak = app.as_weak();
    store.on_part_toggled(move |key| {
        let Some(app) = weak.upgrade() else { return };
        let mut away = parts_away(&app);
        match away.iter().position(|k| *k == key.as_str()) {
            Some(at) => {
                away.remove(at);
            }
            None => away.push(key.to_string()),
        }
        changed(&app, &away);
    });
    let weak = app.as_weak();
    store.on_show_all(move || {
        if let Some(app) = weak.upgrade() {
            changed(&app, &[]);
        }
    });
    let weak = app.as_weak();
    store.on_modules_toggled(move || {
        let Some(app) = weak.upgrade() else { return };
        let store = WorkspaceState::get(&app);
        let on = !store.get_modules_top();
        store.set_modules_top(on);
        Settings::change(|s| s.modules_top = on);
    });
    let weak = app.as_weak();
    store.on_strip_toggled(move || {
        let Some(app) = weak.upgrade() else { return };
        let store = WorkspaceState::get(&app);
        let on = !store.get_strip_left();
        store.set_strip_left(on);
        Settings::change(|s| s.strip_left = on);
    });
}

#[cfg(test)]
mod tests;
