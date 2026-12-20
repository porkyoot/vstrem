//! Linux `V4L2` video camera discovery via `/sys/class/video4linux`.

use std::path::Path;

/// Discovered `V4L2` video capture camera suitable for face tracking and live preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraDeviceInfo {
    /// Device node path (e.g. `"/dev/video10"`).
    pub device_path: String,
    /// Human-readable device label from sysfs (e.g. `"Phone Camera"`).
    pub label: String,
}

/// Enumerates all available Linux `V4L2` capture cameras from `/sys/class/video4linux`,
/// sorted numerically by `/dev/videoN` index.
#[must_use]
pub fn list_capture_cameras() -> Vec<CameraDeviceInfo> {
    list_capture_cameras_from(Path::new("/sys/class/video4linux"), Path::new("/dev"))
}

fn list_capture_cameras_from(sysfs_dir: &Path, dev_dir: &Path) -> Vec<CameraDeviceInfo> {
    let Ok(entries) = std::fs::read_dir(sysfs_dir) else {
        return Vec::new();
    };
    let mut found: Vec<(u32, CameraDeviceInfo)> = entries
        .flatten()
        .filter_map(|entry| parse_sysfs_video_entry(&entry.path(), dev_dir))
        .collect();
    found.sort_by_key(|(idx, _)| *idx);
    found.into_iter().map(|(_, info)| info).collect()
}

fn parse_sysfs_video_entry(entry_path: &Path, dev_dir: &Path) -> Option<(u32, CameraDeviceInfo)> {
    let fname = entry_path.file_name()?.to_str()?;
    let idx: u32 = fname.strip_prefix("video")?.parse().ok()?;
    let dev_path = dev_dir.join(fname);
    if !dev_path.exists() {
        return None;
    }
    let raw_name = std::fs::read_to_string(entry_path.join("name")).unwrap_or_default();
    let trimmed = raw_name.trim();
    let label = if trimmed.is_empty() {
        fname.to_owned()
    } else {
        trimmed.to_owned()
    };
    Some((
        idx,
        CameraDeviceInfo {
            device_path: dev_path.display().to_string(),
            label,
        },
    ))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::list_capture_cameras_from;

    #[test]
    fn lists_and_sorts_sysfs_cameras_numerically() -> Result<(), Box<dyn std::error::Error>> {
        let missing = Path::new("/nonexistent_vstrem_sysfs_dir");
        assert_eq!(list_capture_cameras_from(missing, missing).len(), 0);

        let root = std::env::temp_dir().join(format!("vstrem_webcam_test_{}", std::process::id()));
        if root.exists() {
            std::fs::remove_dir_all(&root)?;
        }
        let (sysfs, dev) = (root.join("sysfs"), root.join("dev"));
        std::fs::create_dir_all(sysfs.join("video10"))?;
        std::fs::create_dir_all(sysfs.join("video2"))?;
        std::fs::create_dir_all(sysfs.join("video99"))?;
        std::fs::create_dir_all(&dev)?;
        std::fs::write(sysfs.join("video10/name"), "  Phone Camera \n")?;
        std::fs::write(sysfs.join("video2/name"), "")?;
        std::fs::write(dev.join("video10"), b"")?;
        std::fs::write(dev.join("video2"), b"")?;

        let cams = list_capture_cameras_from(&sysfs, &dev);
        std::fs::remove_dir_all(&root)?;
        assert_eq!(cams.len(), 2);
        assert_eq!(
            (cams[0].label.as_str(), cams[1].label.as_str()),
            ("video2", "Phone Camera")
        );
        Ok(())
    }
}
