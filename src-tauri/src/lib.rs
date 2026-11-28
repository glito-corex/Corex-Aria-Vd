use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

const APP_URL: &str = "https://perchance.org/corex-aria-vd";
const APP_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0 Corex-Aria-VD/1.1.0";

const MICROPHONE_SCRIPT: &str = r#"
(() => {
    const showMicrophoneMessage = () => {
        if (document.getElementById('mic-popup')) return;

        const style = document.createElement('style');
        style.textContent = `
            #mic-popup {
                position: fixed; inset: 0; background: rgba(0,0,0,.6);
                display: flex; align-items: center; justify-content: center;
                z-index: 2147483647; font-family: sans-serif;
            }
            #mic-popup-box {
                background: #1e1e1e; color: white; padding: 24px 28px;
                border-radius: 16px; text-align: center; min-width: 300px;
            }
            #mic-popup-box button {
                background: white; color: black; border: 0; padding: 8px 18px;
                border-radius: 20px; cursor: pointer; font-weight: 600;
            }`;
        (document.head || document.documentElement).appendChild(style);

        const popup = document.createElement('div');
        popup.id = 'mic-popup';
        popup.innerHTML = '<div id="mic-popup-box"><h2>Microphone is not supported in the Windows app</h2><button type="button">OK</button></div>';
        popup.querySelector('button').addEventListener('click', () => popup.remove());
        (document.body || document.documentElement).appendChild(popup);
    };

    const denied = () => {
        showMicrophoneMessage();
        return Promise.reject(new DOMException('Microphone access is disabled in this application.', 'NotAllowedError'));
    };

    const patchMediaDevices = () => {
        if (navigator.mediaDevices && navigator.mediaDevices.getUserMedia) {
            try {
                Object.defineProperty(navigator.mediaDevices, 'getUserMedia', {
                    configurable: true, value: denied
                });
            } catch (_) {}
        }
    };

    patchMediaDevices();
    document.addEventListener('DOMContentLoaded', patchMediaDevices, { once: true });

    try {
        Object.defineProperty(navigator, 'getUserMedia', { configurable: true, value: denied });
    } catch (_) {}

    window.addEventListener('keydown', event => {
        const reloadKey = event.key.toLowerCase() === 'r' && (event.ctrlKey || event.metaKey);
        if (event.key === 'F5' || reloadKey) {
            event.preventDefault();
            event.stopImmediatePropagation();
            window.location.reload();
        }
    }, true);
})();
"#;

pub fn run() {
    // Reprend les options Chromium historiques du fichier ressources/disabled.
    // WebView2 lit cette variable avant son initialisation.
    let browser_arguments = include_str!("../../ressources/disabled")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| format!("--{line}"))
        .collect::<Vec<_>>()
        .join(" ");

    unsafe {
        std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", browser_arguments);
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            let app_handle = app.handle().clone();
            let initialization_script = format!(
                "{}\n{}",
                include_str!("../../index.js"),
                MICROPHONE_SCRIPT
            );

            let url = APP_URL.parse().expect("Invalid application URL");
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("Corex-Aria-VD")
                .inner_size(1000.0, 700.0)
                .min_inner_size(700.0, 550.0)
                .resizable(true)
                .user_agent(APP_USER_AGENT)
                .initialization_script(&initialization_script)
                .on_navigation(move |url| {
                    let is_perchance = url.host_str().is_some_and(|host| {
                        host == "perchance.org" || host.ends_with(".perchance.org")
                    });

                    if is_perchance {
                        return true;
                    }

                    if matches!(url.scheme(), "http" | "https") {
                        let _ = app_handle.opener().open_url(url.as_str(), None::<&str>);
                    }

                    false
                })
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Failed to run Corex-Aria-VD");
}
