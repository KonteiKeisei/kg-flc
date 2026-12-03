use std::collections::HashMap;
use tauri::webview::{NewWindowResponse, WebviewWindowBuilder};
use tauri::{AppHandle, Manager};
#[cfg(target_os = "windows")]
use tauri::WebviewWindow;
use tauri_plugin_window_state::StateFlags;

mod asset_cache;
mod city_cache;

/// Script injected into every Foundry window (exact camera/mic selection, etc.).
const FOUNDRY_INIT_JS: &str = include_str!("foundry_init.js");

/// Window state restored for Foundry windows. Fullscreen is left out on purpose
/// so a window never reopens stuck in fullscreen.
fn foundry_state_flags() -> StateFlags {
    StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED
}

#[tauri::command]
fn read_text_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| format!("Failed to read file: {e}"))
}

#[tauri::command]
fn write_text_file(path: String, contents: String) -> Result<(), String> {
    std::fs::write(&path, contents).map_err(|e| format!("Failed to write file: {e}"))
}

/// KG Realms map cache: files and bytes on disk.
#[tauri::command]
fn asset_cache_stats() -> (u64, u64) {
    asset_cache::stats()
}

/// KG Realms map cache: empty it. Returns how many files were removed.
#[tauri::command]
fn asset_cache_clear() -> u64 {
    asset_cache::clear()
}

/// KG Cities map cache: its size per server open now, by server address.
#[tauri::command]
async fn city_cache_sizes(app: AppHandle) -> Result<HashMap<String, city_cache::Size>, String> {
    tauri::async_runtime::spawn_blocking(move || city_cache::sizes(&app))
        .await
        .map_err(|e| e.to_string())
}

/// KG Cities map cache: empty it for one server, which has to be open.
#[tauri::command]
async fn city_cache_clear(app: AppHandle, origin: String) -> Result<city_cache::Size, String> {
    tauri::async_runtime::spawn_blocking(move || city_cache::clear(&app, &origin))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn open_webview(
    app: AppHandle,
    url: String,
    id: String,
    title: String,
    incognito: bool,
) -> Result<(), String> {
    // Sanitize ID to remove non-alphanumeric characters
    let sanitized_id: String = id.chars().filter(|c| c.is_alphanumeric()).collect();
    let mut new_id = format!("foundry{}", sanitized_id);

    // Check if a window with this label already exists
    if app.webview_windows().contains_key(&new_id) {
        let random_number = rand::random::<u32>() % 1000000;
        new_id = format!("foundry{}{}", sanitized_id, random_number);
    }

    city_cache::opened(&new_id, incognito);

    let window = WebviewWindowBuilder::new(
        &app,
        &new_id,
        tauri::WebviewUrl::External(url.parse().map_err(|e| format!("Invalid URL: {}", e))?),
    )
    .title(format!("Foundry VTT - {}", title))
    .center()
    .closable(true)
    .devtools(true)
    .disable_drag_drop_handler()
    .focused(true)
    .general_autofill_enabled(false)
    .incognito(incognito)
    .inner_size(1280.0, 800.0)
    .initialization_script(FOUNDRY_INIT_JS)
    .maximizable(true)
    .minimizable(true)
    .resizable(true)
    .zoom_hotkeys_enabled(true)
    .on_new_window(|_url, _features| {
        // Allow popup windows to open
        NewWindowResponse::Allow
    })
    .build()
    .map_err(|e| format!("Failed to create webview: {}", e))?;

    // Window size/position is restored by tauri-plugin-window-state itself, on the
    // main thread, when the window is created. Do NOT call restore_state() here as
    // well: this command runs off the main thread, and a second restore races the
    // plugin's own one for its lock and deadlocks the whole app.

    #[cfg(target_os = "windows")]
    allow_media_permissions(&window);
    #[cfg(target_os = "windows")]
    install_asset_cache(&window);

    Ok(())
}

/// KG Realms map tiles from KLC's own cache (asset_cache.rs): a tile KLC has is answered from disk;
/// the rest go to the server as usual, and what comes back is kept once its checksum matches.
#[cfg(target_os = "windows")]
fn install_asset_cache(window: &WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_2, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    };
    use webview2_com::{
        take_pwstr, WebResourceRequestedEventHandler, WebResourceResponseReceivedEventHandler,
        WebResourceResponseViewGetContentCompletedHandler,
    };
    use windows::core::{Interface, HSTRING, PWSTR};
    use windows::Win32::System::Com::IStream;
    use windows::Win32::UI::Shell::SHCreateMemStream;

    /// The whole content of a COM stream.
    unsafe fn read_all(stream: &IStream) -> Vec<u8> {
        let mut out = Vec::new();
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let mut read = 0u32;
            let hr = unsafe { stream.Read(buf.as_mut_ptr() as _, buf.len() as u32, Some(&mut read)) };
            if hr.is_err() || read == 0 {
                break;
            }
            out.extend_from_slice(&buf[..read as usize]);
        }
        out
    }

    let _ = window.with_webview(|webview| unsafe {
        let Ok(core) = webview.controller().CoreWebView2() else { return };
        let Ok(env) = core.cast::<ICoreWebView2_2>().and_then(|c| c.Environment()) else { return };

        // Answer tile requests KLC can serve from disk.
        let _ = core.AddWebResourceRequestedFilter(&HSTRING::from("*/assets/terrain/*.ktx2*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
        let requested = WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut uri = PWSTR::null();
            args.Request()?.Uri(&mut uri)?;
            let uri = take_pwstr(uri);
            if !asset_cache::is_tile(&uri) {
                return Ok(());
            }
            let Some(bytes) = asset_cache::lookup(&uri) else { return Ok(()) };
            let Some(stream) = SHCreateMemStream(Some(&bytes)) else { return Ok(()) };
            let headers = HSTRING::from(format!(
                "Content-Type: application/octet-stream\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nX-KLC-Cache: hit",
                bytes.len()
            ));
            let response = env.CreateWebResourceResponse(&stream, 200, &HSTRING::from("OK"), &headers)?;
            args.SetResponse(&response)?;
            Ok(())
        }));
        let mut token = Default::default();
        let _ = core.add_WebResourceRequested(&requested, &mut token);

        // Learn manifests and keep tiles as the game receives them from the server.
        let received = WebResourceResponseReceivedEventHandler::create(Box::new(|_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut uri = PWSTR::null();
            args.Request()?.Uri(&mut uri)?;
            let uri = take_pwstr(uri);
            let tile = asset_cache::is_tile(&uri);
            if !tile && !asset_cache::is_manifest(&uri) {
                return Ok(());
            }
            let response = args.Response()?;
            let mut status = 0;
            response.StatusCode(&mut status)?;
            if status != 200 {
                return Ok(());
            }
            let done = WebResourceResponseViewGetContentCompletedHandler::create(Box::new(move |hr, stream| {
                if hr.is_err() {
                    return Ok(());
                }
                let Some(stream) = stream else { return Ok(()) };
                let bytes = read_all(&stream);
                if tile {
                    asset_cache::store(&uri, &bytes);
                } else {
                    asset_cache::learn_manifest(&uri, &bytes);
                }
                Ok(())
            }));
            let _ = response.GetContent(&done);
            Ok(())
        }));
        let mut token = Default::default();
        if let Ok(core2) = core.cast::<ICoreWebView2_2>() {
            let _ = core2.add_WebResourceResponseReceived(&received, &mut token);
        }
    });
}

/// Auto-allow camera and microphone in Foundry windows so A/V never waits on a
/// browser permission prompt (and device labels are always available).
#[cfg(target_os = "windows")]
fn allow_media_permissions(window: &WebviewWindow) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PERMISSION_KIND, COREWEBVIEW2_PERMISSION_KIND_CAMERA,
        COREWEBVIEW2_PERMISSION_KIND_MICROPHONE, COREWEBVIEW2_PERMISSION_STATE_ALLOW,
    };
    use webview2_com::PermissionRequestedEventHandler;

    let _ = window.with_webview(|webview| unsafe {
        let Ok(core) = webview.controller().CoreWebView2() else {
            return;
        };

        let handler = PermissionRequestedEventHandler::create(Box::new(|_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
            args.PermissionKind(&mut kind)?;
            if kind == COREWEBVIEW2_PERMISSION_KIND_CAMERA
                || kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE
            {
                args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW)?;
            }
            Ok(())
        }));

        let mut token = Default::default();
        let _ = core.add_PermissionRequested(&handler, &mut token);
    });
}

/// Chromium switches shared by every window (WebView2 requires all windows in
/// one profile to use the same switches).
#[cfg(target_os = "windows")]
fn webview2_browser_args() -> String {
    let args = [
        // GPU: always use the discrete GPU and never fall back to software WebGL.
        "--force-high-performance-gpu",
        "--ignore-gpu-blocklist",
        "--enable-gpu-rasterization",
        "--enable-zero-copy",
        // Keep Foundry running at full speed when minimized, covered, or in the
        // background (window capture in OBS, second monitor, alt-tabbed GM).
        "--disable-background-timer-throttling",
        "--disable-renderer-backgrounding",
        "--disable-backgrounding-occluded-windows",
        // Let playlists and sounds start without clicking the page first.
        "--autoplay-policy=no-user-gesture-required",
        // Upstream FLC: local / non-https servers and popouts.
        "--allow-insecure-localhost",
        "--allow-running-insecure-content",
        "--block-new-web-contents=false",
        // Only one --disable-features is honoured, so wry's defaults are repeated here.
        "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion,IntensiveWakeUpThrottling",
    ]
    .join(" ");

    match std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS") {
        Ok(existing) if !existing.trim().is_empty() => format!("{args} {existing}"),
        _ => args,
    }
}

#[cfg(not(mobile))]
pub fn run() {
    #[cfg(target_os = "windows")]
    unsafe {
        std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", webview2_browser_args());
    }

    // WebKitGTK white screen bug workaround
    // https://github.com/khoj-ai/pipali/pull/44
    #[cfg(target_os = "linux")]
    unsafe {
        for var in [
            "WEBKIT_DISABLE_DMABUF_RENDERER",
            "WEBKIT_DISABLE_COMPOSITING_MODE",
        ] {
            if std::env::var_os(var).is_none() {
                std::env::set_var(var, "1");
            }
        }
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(foundry_state_flags())
                .build(),
        )
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            // KG Realms map cache, in KLC's own app data: it persists across restarts and updates.
            if let Ok(dir) = app.path().app_local_data_dir() {
                asset_cache::init(dir.join("map-cache"));
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            asset_cache_stats,
            asset_cache_clear,
            city_cache_sizes,
            city_cache_clear,
            open_webview,
            read_text_file,
            write_text_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
