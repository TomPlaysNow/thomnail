//! Platform-specific file manager integration. Video scanning and extraction stay portable.
use crate::error::AppError;
use std::path::Path;

pub const SUPPORTS_ICONS: bool = cfg!(target_os = "macos");

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{has_custom_icon, icon_frame, remember_icon_frame, set_icon};

pub fn ensure_supported() -> Result<(), AppError> {
    if SUPPORTS_ICONS {
        Ok(())
    } else {
        Err(AppError::new("unsupportedPlatform"))
    }
}

#[cfg(not(target_os = "macos"))]
pub fn has_custom_icon(_path: &Path) -> bool {
    false
}
#[cfg(not(target_os = "macos"))]
pub fn icon_frame(_path: &Path) -> Option<String> {
    None
}
#[cfg(not(target_os = "macos"))]
pub fn remember_icon_frame(_path: &Path, _frame: &str) {}
#[cfg(not(target_os = "macos"))]
pub fn set_icon(_helper: &Path, _video: &Path, _image: &Path) -> Result<(), AppError> {
    ensure_supported()
}

pub fn helper_path(resources: &Path) -> std::path::PathBuf {
    resources.join("swift-helper")
}
