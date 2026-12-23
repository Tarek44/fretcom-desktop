// Application de bureau FretCom : une fenetre native qui ouvre le site de l'application.
// Identifiant et mot de passe se saisissent dans la fenetre ; la session est conservee entre deux ouvertures.
// Mise a jour automatique : au lancement, l'application verifie la derniere version publiee sur GitHub,
// controle sa signature (cle publique dans tauri.conf.json), l'installe et redemarre. Sans reseau ou sans
// nouvelle version, rien ne se passe et l'application s'ouvre normalement.
// Liens (22/12/2026) : Tauri bloque les nouvelles fenetres par defaut. Une facture, un document ou les conditions
// generales ne s'ouvraient donc pas. Ils s'ouvrent maintenant dans le navigateur de l'ordinateur ; les fichiers
// exportes vont dans le dossier Telechargements.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::webview::NewWindowResponse;
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::UpdaterExt;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::Builder::new().open_js_links_on_click(false).build())
        .setup(|app| {
            let fenetre = app.config().app.windows[0].clone();
            let liens = app.handle().clone();
            let vue = tauri::WebviewWindowBuilder::from_config(app.handle(), &fenetre)?
                .on_new_window(move |url, _| {
                    if matches!(url.scheme(), "https" | "mailto" | "tel") {
                        let _ = liens.opener().open_url(url.as_str(), None::<&str>);
                    }
                    NewWindowResponse::Deny
                });
            // Windows affiche deja sa barre de telechargement. Ailleurs, sans regle, l'export etait perdu.
            #[cfg(not(windows))]
            let vue = {
                let dossier = app.handle().clone();
                let recu = std::sync::Mutex::new(None);
                vue.on_download(move |_, e| {
                    match e {
                        tauri::webview::DownloadEvent::Requested { destination, .. } => {
                            *recu.lock().unwrap() = Some(destination.clone());
                        }
                        tauri::webview::DownloadEvent::Finished { success: true, .. } => {
                            if let Some(f) = recu.lock().unwrap().take() {
                                let _ = dossier.opener().reveal_item_in_dir(f);
                            }
                        }
                        _ => {}
                    }
                    true
                })
            };
            vue.build()?;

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
