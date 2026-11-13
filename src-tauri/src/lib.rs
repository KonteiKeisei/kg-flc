use tauri::webview::{NewWindowResponse, WebviewWindowBuilder};
use tauri::{AppHandle, Manager};
#[cfg(target_os = "windows")]
use tauri::WebviewWindow;
use tauri_plugin_window_state::StateFlags;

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

    Ok(())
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
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(foundry_state_flags())
                .build(),
        )
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            open_webview,
            read_text_file,
            write_text_file
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
