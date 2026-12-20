//! Non-blocking background `.vrm` loader and metadata/`SpringBone` synchronizer (`ADR-0006`).

use std::path::Path;
use std::sync::mpsc::{self, Receiver};

use vstrem_adapters::{LoadedVrmAsset, load_vrm_file};
use vstrem_core::{BroadcastStore, dispatch_realtime_event};
use vstrem_domain::{AppEvent, AppState, AvatarAssetPath, SpringBoneGroup};

type AsyncVrmResult = (AvatarAssetPath, Result<LoadedVrmAsset, String>);

/// Non-blocking background `.vrm` file loader polling results without stalling 60/120 Hz ticks.
#[derive(Default)]
pub struct AsyncVrmLoader {
    rx: Option<Receiver<AsyncVrmResult>>,
}

impl AsyncVrmLoader {
    /// Spawns a background thread to read and parse `path` without blocking the render loop.
    pub fn spawn_load(&mut self, path: AvatarAssetPath) {
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        std::thread::spawn(move || {
            let res = load_vrm_file(Path::new(path.as_str())).map_err(|e| e.to_string());
            if tx.send((path, res)).is_err() {
                tracing::debug!("async_vrm_receiver_dropped");
            }
        });
    }

    /// Polls for a completed background `.vrm` load and applies metadata + `SpringBone` groups.
    pub fn poll_completed(
        &mut self,
        store: &mut BroadcastStore<AppState>,
        pending_vrm: &mut Option<LoadedVrmAsset>,
    ) {
        let Some(rx) = &self.rx else {
            return;
        };
        let Ok((path, result)) = rx.try_recv() else {
            return;
        };
        self.rx = None;
        match result {
            Ok(asset) => apply_loaded_vrm_asset(store, pending_vrm, &path, asset),
            Err(msg) => {
                tracing::error!(path = path.as_str(), error = %msg, "vrm_async_load_failed");
                drop(dispatch_realtime_event(store, AppEvent::AvatarLoadFailed));
            }
        }
    }
}

/// Applies a parsed [`LoadedVrmAsset`] to `pending_vrm`, updates `VrmMetadata`, and syncs `SpringBoneGroup`s.
pub fn apply_loaded_vrm_asset(
    store: &mut BroadcastStore<AppState>,
    pending_vrm: &mut Option<LoadedVrmAsset>,
    path: &AvatarAssetPath,
    asset: LoadedVrmAsset,
) {
    let metadata = asset.metadata.clone();
    let groups: Vec<SpringBoneGroup> = asset
        .spring_chains
        .iter()
        .map(|c| SpringBoneGroup {
            name: c.name.clone(),
            stiffness: c.stiffness,
            damping: c.drag_force,
            gravity: c.gravity_power,
            affected_by_wind: true,
        })
        .collect();
    *pending_vrm = Some(asset);
    let ev = AppEvent::AvatarLoaded {
        path: path.clone(),
        metadata,
    };
    drop(dispatch_realtime_event(store, ev));
    if !groups.is_empty() {
        drop(dispatch_realtime_event(
            store,
            AppEvent::SetSpringGroups(groups),
        ));
    }
    tracing::info!(path = path.as_str(), "vrm_avatar_loaded");
}

#[cfg(test)]
mod tests {
    use vstrem_core::BroadcastStore;
    use vstrem_domain::{AppState, AvatarAssetPath};

    use super::AsyncVrmLoader;

    #[test]
    fn async_vrm_loader_handles_missing_file_without_blocking() -> Result<(), String> {
        let mut loader = AsyncVrmLoader::default();
        let path =
            AvatarAssetPath::new("/tmp/vstrem_nonexistent_206b.vrm").map_err(|e| e.to_string())?;
        loader.spawn_load(path);
        let mut store = BroadcastStore::new(AppState::default());
        let mut pending = None;
        for _ in 0..20 {
            loader.poll_completed(&mut store, &mut pending);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(pending.is_none());
        Ok(())
    }
}
