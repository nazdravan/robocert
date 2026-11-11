#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod i18n;
#[cfg(windows)]
mod software_gl;

use robocert::{EXAMPLES, check, lang, picture, rbc, vm, world};

use std::path::PathBuf;

fn main() -> eframe::Result {
    // `--check-update` arată ce găsește o verificare, fără fereastră.
    if let Some(code) = app_update::run_cli(&app::ROBOCERT) {
        std::process::exit(code);
    }
    // Șterge resturile unei actualizări anterioare.
    app_update::cleanup(&app::ROBOCERT);

    #[cfg(windows)]
    let software = software_gl::enable_if_requested();

    // Un fișier .rbc poate fi dat ca argument (ex. deschis din Explorer).
    let open = std::env::args_os()
        .skip(1)
        .find(|a| !a.to_string_lossy().starts_with("--"))
        .map(PathBuf::from);

    let icon = app::decode_png(include_bytes!("../assets/logo.png"));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Robocert")
            .with_app_id("robocert")
            .with_inner_size([1180.0, 740.0])
            .with_min_inner_size([800.0, 520.0])
            // Ecranele calculatoarelor vechi sunt mici (1024×768, 1366×768).
            .with_maximized(true)
            .with_icon(egui::IconData {
                rgba: icon
                    .pixels
                    .iter()
                    .flat_map(|c| c.to_srgba_unmultiplied())
                    .collect(),
                width: icon.size[0] as u32,
                height: icon.size[1] as u32,
            }),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Robocert",
        options,
        Box::new(|cc| Ok(Box::new(app::RobocertApp::new(cc, open)))),
    );

    if let Err(e) = &result {
        // Fără placă video compatibilă: încearcă din nou cu OpenGL software (Mesa).
        #[cfg(windows)]
        if !software && software_gl::relaunch() {
            return Ok(());
        }
        // Fereastra nu a putut fi deschisă: explicăm de ce, altfel elevul n-ar vedea nimic.
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Robocert")
            .set_description(format!(
                "Robocert nu poate porni: placa video nu suportă OpenGL 2.0.\n\
                 Instalați driverul plăcii video sau puneți dosarul „soft-gl” lângă program.\n\n{e}"
            ))
            .show();
    }
    result
}
