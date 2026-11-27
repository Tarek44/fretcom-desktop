// Application de bureau FretCom : une fenetre native qui ouvre le site de l'application.
// Identifiant et mot de passe se saisissent dans la fenetre ; la session est conservee entre deux ouvertures.
// Mise a jour automatique : au lancement, l'application verifie la derniere version publiee sur GitHub,
// controle sa signature (cle publique dans tauri.conf.json), l'installe et redemarre. Sans reseau ou sans
// nouvelle version, rien ne se passe et l'application s'ouvre normalement.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri_plugin_updater::UpdaterExt;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let Ok(updater) = handle.updater() else { return };
                if let Ok(Some(update)) = updater.check().await {
                    if update.download_and_install(|_, _| {}, || {}).await.is_ok() {
                        handle.restart();
                    }
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("FretCom n'a pas pu demarrer");
}
