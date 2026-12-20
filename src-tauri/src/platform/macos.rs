use crate::error::AppError;
use crate::video::{checked_output, command};
use std::path::Path;

/// Remembers which frame position the icon was made from.
const FRAME_ATTRIBUTE: &str = "io.github.tomplaysnow.thomnail.frame";

pub fn icon_frame(path: &Path) -> Option<String> {
    let output = command("/usr/bin/xattr").args(["-p", FRAME_ATTRIBUTE]).arg(path).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub fn remember_icon_frame(path: &Path, frame: &str) {
    // The icon is already set; without this note the file is only processed again next time.
    let _ = command("/usr/bin/xattr").args(["-w", FRAME_ATTRIBUTE, frame]).arg(path).output();
}

pub fn has_custom_icon(path: &Path) -> bool {
    let Ok(output) = command("/usr/bin/xattr").args(["-px", "com.apple.FinderInfo"]).arg(path).output() else { return false };
    if !output.status.success() {
        return false;
    }
    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .nth(8)
        .and_then(|byte| u8::from_str_radix(byte, 16).ok())
        .is_some_and(|byte| byte & 0x04 != 0)
}

pub fn set_icon(helper: &Path, video: &Path, image: &Path) -> Result<(), AppError> {
    checked_output(command(helper).arg(video).arg(image), "swift-helper")
        .map_err(AppError::wrap("iconFailed"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "sets an icon on a temporary file; requires built Swift helper"]
    fn finder_icon_is_set_and_detected() {
        let directory = tempfile::tempdir().unwrap();
        let video = directory.path().join("temporary video.mp4");
        std::fs::write(&video, b"unchanged video content").unwrap();
        assert!(!has_custom_icon(&video));
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        set_icon(
            &root.join("binaries/swift-helper"),
            &video,
            &root.join("../resources/icon.png"),
        )
        .unwrap();
        assert!(has_custom_icon(&video));
        assert_eq!(std::fs::read(&video).unwrap(), b"unchanged video content");
    }
}
