//! iOS 宿主层：把 eframe/egui 接到 UIKit 上，并提供沙盒内的文件服务。
//!
//! 入口链路：
//!   Swift AppDelegate.didFinishLaunchingWithOptions
//!     -> @_silgen_name("ios_main") 调到这里
//!     -> eframe::run_native（wgpu/Metal 渲染后端）
//!
//! 与 Android 的差异：
//!   * iOS 没有 rfd 文件对话框 -> 导出/导入直接落在沙盒 Documents（"文件"App 可见）
//!   * iOS 的 On-Screen 键盘尚未接入 -> edit_text 暂时空实现（不影响鼠标/触点操作）
//!   * 屏幕常亮映射到 UIApplication.idleTimerDisabled（通过 objc 运行时调用）

use std::os::raw::c_int;
use std::path::PathBuf;

/// 沙盒 Documents 目录：HOME 在这类进程里就是 App 容器根。
pub fn data_dir() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        let docs = PathBuf::from(home).join("Documents");
        if std::fs::create_dir_all(&docs).is_ok() {
            return docs;
        }
    }
    // 兜底：临时目录，至少能跑起来
    std::env::temp_dir()
}

pub fn version_name() -> String {
    option_env!("CFBundleShortVersionString")
        .map(|s| s.to_string())
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string())
}

/// 屏幕常亮：UIKit 必须在主线程调用，这里走 objc 运行时。
pub fn set_keep_screen_on(enabled: bool) {
    unsafe {
        let cls = objc_getClass(b"UIApplication\0".as_ptr() as *const _);
        if cls.is_null() {
            return;
        }
        let sel_shared = sel_registerName(b"sharedApplication\0".as_ptr() as *const _);
        let sel_setter = sel_registerName(b"setIdleTimerDisabled:\0".as_ptr() as *const _);
        let app: *mut objc_object = msg_send_id(cls, sel_shared);
        if app.is_null() {
            return;
        }
        msg_send_bool(app, sel_setter, if enabled { 1 } else { 0 });
    }
}

/// 无系统文件对话框：直接写到沙盒 Documents。
pub fn save_export(name: &str, contents: &str) -> Option<PathBuf> {
    let dir = data_dir();
    let path = dir.join(name);
    match std::fs::write(&path, contents) {
        Ok(()) => Some(path),
        Err(e) => {
            eprintln!("[ios] 写入失败 {}: {e}", path.display());
            None
        }
    }
}

/// 无系统文件对话框：从沙盒 Documents 里找第一个匹配后缀的文件。
pub fn pick_export(suffix: &str) -> Option<PathBuf> {
    let dir = data_dir();
    let entries = std::fs::read_dir(&dir).ok()?;
    let mut newest: Option<(std::time::SystemTime, PathBuf)> = None;
    for e in entries.flatten() {
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) == Some(suffix) {
            let t = e.metadata().and_then(|m| m.modified()).ok()?;
            if newest.as_ref().map(|(nt, _)| t > *nt).unwrap_or(true) {
                newest = Some((t, p));
            }
        }
    }
    newest.map(|(_, p)| p)
}

// ---------------- objc 运行时 FFI ----------------

#[repr(C)]
pub struct objc_object {
    _private: [u8; 0],
}

extern "C" {
    fn objc_getClass(name: *const u8) -> *mut objc_object;
    fn sel_registerName(name: *const u8) -> *mut objc_object;
    fn objc_msgSend();
}

unsafe fn msg_send_id(obj: *mut objc_object, sel: *mut objc_object) -> *mut objc_object {
    let f: unsafe extern "C" fn(*mut objc_object, *mut objc_object) -> *mut objc_object =
        std::mem::transmute(objc_msgSend as *const ());
    f(obj, sel)
}

unsafe fn msg_send_bool(obj: *mut objc_object, sel: *mut objc_object, v: u8) {
    let f: unsafe extern "C" fn(*mut objc_object, *mut objc_object, u8) =
        std::mem::transmute(objc_msgSend as *const ());
    f(obj, sel, v)
}

// ---------------- 入口 ----------------

/// Swift 侧 `@_silgen_name("ios_main")` 找的就是这个符号。
#[no_mangle]
pub extern "C" fn ios_main() -> c_int {
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([880.0, 720.0])
        .with_title("Sports simulation");

    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        // iOS 上没有 glutin/EAGL 集成，必须走 wgpu(Metal)
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    match crate::run_gui(options) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("[ios] eframe 启动失败: {e}");
            1
        }
    }
}

#[cfg(feature = "gui")]
fn window_icon() -> Option<eframe::egui::IconData> {
    const PNG: &[u8] = include_bytes!("../assets/window_icon.png");
    let img = image::load_from_memory_with_format(PNG, image::ImageFormat::Png).ok()?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Some(eframe::egui::IconData {
        rgba: rgba.into_raw(),
        width: w,
        height: h,
    })
}
