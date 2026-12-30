use tauri::{
    AppHandle, Emitter, Runtime,
    menu::{
        AboutMetadataBuilder, Menu, MenuBuilder, MenuEvent, MenuItem, PredefinedMenuItem,
        SubmenuBuilder, WINDOW_SUBMENU_ID,
    },
};

const EVENT: &str = "menu";

struct Action {
    id: &'static str,
    label: &'static str,
    accelerator: &'static str,
}

const fn action(id: &'static str, label: &'static str, accelerator: &'static str) -> Action {
    Action {
        id,
        label,
        accelerator,
    }
}

const HISTORY: &[Action] = &[
    action("undo", "Undo", "CmdOrCtrl+Z"),
    action("redo", "Redo", "CmdOrCtrl+Shift+Z"),
];

const COLOR: &[Action] = &[
    action("pick", "Pick from Screen", "CmdOrCtrl+Shift+P"),
    action("save", "Save Color", "CmdOrCtrl+S"),
    action("vary-harmonies", "Vary Harmonies", "CmdOrCtrl+R"),
];

const COPY: &[Action] = &[
    action("copy-hex", "Copy as HEX", "CmdOrCtrl+Shift+C"),
    action("copy-rgb", "Copy as RGB", "CmdOrCtrl+Shift+R"),
    action("copy-hsl", "Copy as HSL", "CmdOrCtrl+Shift+H"),
    action("copy-oklch", "Copy as OKLCH", "CmdOrCtrl+Shift+O"),
];

const VIEW: &[Action] = &[
    action("view-solid", "Solid", "CmdOrCtrl+1"),
    action("view-context", "Context", "CmdOrCtrl+2"),
    action("view-scale", "Scale", "CmdOrCtrl+3"),
    action("view-harmony", "Harmony", "CmdOrCtrl+4"),
    action("view-samples", "Samples", "CmdOrCtrl+5"),
];

pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let package = app.package_info();
    let about = AboutMetadataBuilder::new()
        .name(Some(&package.name))
        .version(Some(package.version.to_string()))
        .build();

    let app_menu = SubmenuBuilder::new(app, &package.name)
        .about(Some(about))
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        .quit()
        .build()?;

    let edit = append(app, SubmenuBuilder::new(app, "Edit"), HISTORY)?
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .build()?;

    let color = append(app, SubmenuBuilder::new(app, "Color"), COLOR)?.separator();
    let color = append(app, color, COPY)?.build()?;

    let view = append(app, SubmenuBuilder::new(app, "View"), VIEW)?
        .separator()
        .fullscreen()
        .build()?;

    let window = SubmenuBuilder::with_id(app, WINDOW_SUBMENU_ID, "Window")
        .minimize()
        .item(&PredefinedMenuItem::zoom(app, Some("Zoom"))?)
        .separator()
        .close_window_with_text("Close")
        .build()?;

    MenuBuilder::new(app)
        .items(&[&app_menu, &edit, &color, &view, &window])
        .build()
}

pub fn emit_action<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    // Context menu clicks arrive here too.
    let is_action = [HISTORY, COLOR, COPY, VIEW]
        .into_iter()
        .flatten()
        .any(|action| event.id() == action.id);
    if is_action {
        let _ = app.emit(EVENT, event.id());
    }
}

fn append<'m, R: Runtime>(
    app: &'m AppHandle<R>,
    submenu: SubmenuBuilder<'m, R, AppHandle<R>>,
    actions: &[Action],
) -> tauri::Result<SubmenuBuilder<'m, R, AppHandle<R>>> {
    actions.iter().try_fold(submenu, |submenu, action| {
        let item = MenuItem::with_id(app, action.id, action.label, true, Some(action.accelerator))?;
        Ok(submenu.item(&item))
    })
}
