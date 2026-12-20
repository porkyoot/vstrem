//! Pure `.vrm` Avatar Library catalog & version filter state (`screen-02-avatar-library`).

use serde::{Deserialize, Serialize};

use super::vrm::{AvatarAssetPath, VrmVersion};

/// Single `.vrm` model entry in the Studio Avatar Library (`screen-02`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AvatarCatalogEntry {
    /// Validated `.vrm` asset path.
    pub path: AvatarAssetPath,
    /// Specification version (`VRM 1.0` vs `VRM 0.x`) for chip filtering.
    pub version: VrmVersion,
}

/// Pure `.vrm` Avatar Library state backing `screen-02` filter chips, thumbnails, and import action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvatarLibraryState {
    /// Whether `VRM 1.0` entries are shown (`5203`).
    pub show_vrm10: bool,
    /// Whether `VRM 0.x` entries are shown (`5204`).
    pub show_vrm0x: bool,
    /// Ordered catalog entries displayed in the `2x2` library grid (`5206`..`5209`).
    pub entries: Vec<AvatarCatalogEntry>,
    /// Candidate `.vrm` path loaded when the `Import .VRM` action (`5201`) is triggered.
    pub import_candidate: AvatarAssetPath,
}

fn must_vrm_path(literal: &'static str) -> AvatarAssetPath {
    AvatarAssetPath::from_validated_literal(literal)
}

impl AvatarLibraryState {
    /// Returns `true` when `version` passes the active `VRM 1.0` / `VRM 0.x` chip filter.
    #[must_use]
    pub const fn matches_version(&self, version: VrmVersion) -> bool {
        match version {
            VrmVersion::Vrm10 => self.show_vrm10,
            VrmVersion::Vrm0x => self.show_vrm0x,
        }
    }

    /// Toggles the `VRM 1.0` filter chip (`5203`), keeping at least one version filter active.
    pub const fn toggle_vrm10(&mut self) {
        if self.show_vrm10 && !self.show_vrm0x {
            self.show_vrm0x = true;
        }
        self.show_vrm10 = !self.show_vrm10;
    }

    /// Toggles the `VRM 0.x` filter chip (`5204`), keeping at least one version filter active.
    pub const fn toggle_vrm0x(&mut self) {
        if self.show_vrm0x && !self.show_vrm10 {
            self.show_vrm10 = true;
        }
        self.show_vrm0x = !self.show_vrm0x;
    }

    /// Registers or selects an imported `.vrm` path in the catalog and sets `import_candidate`.
    pub fn register_import(&mut self, path: AvatarAssetPath, version: VrmVersion) {
        self.import_candidate = path.clone();
        if !self.entries.iter().any(|e| e.path == path) {
            if self.entries.len() >= 4 {
                self.entries[0] = AvatarCatalogEntry { path, version };
            } else {
                self.entries.push(AvatarCatalogEntry { path, version });
            }
        }
    }
}

impl Default for AvatarLibraryState {
    fn default() -> Self {
        Self {
            show_vrm10: true,
            show_vrm0x: true,
            entries: vec![
                AvatarCatalogEntry {
                    path: must_vrm_path("avatars/Etoile5_VTuber.vrm"),
                    version: VrmVersion::Vrm10,
                },
                AvatarCatalogEntry {
                    path: must_vrm_path("avatars/kuro-vrm0x.vrm"),
                    version: VrmVersion::Vrm0x,
                },
                AvatarCatalogEntry {
                    path: must_vrm_path("avatars/aria-vrm10.vrm"),
                    version: VrmVersion::Vrm10,
                },
                AvatarCatalogEntry {
                    path: must_vrm_path("avatars/miku-vrm0x.vrm"),
                    version: VrmVersion::Vrm0x,
                },
            ],
            import_candidate: must_vrm_path("avatars/Etoile5_VTuber.vrm"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AvatarLibraryState;
    use crate::error::DomainError;
    use crate::vrm::{AvatarAssetPath, VrmVersion};

    #[test]
    fn filter_toggles_keep_at_least_one_version_and_register_imports() -> Result<(), DomainError> {
        let mut lib = AvatarLibraryState::default();
        assert_eq!(lib.entries.len(), 4);
        assert!(lib.matches_version(VrmVersion::Vrm10));
        assert!(lib.matches_version(VrmVersion::Vrm0x));

        lib.toggle_vrm0x();
        assert!(lib.show_vrm10 && !lib.show_vrm0x);
        assert!(!lib.matches_version(VrmVersion::Vrm0x));

        // Toggling off the last active filter flips the sibling filter on.
        lib.toggle_vrm10();
        assert!(!lib.show_vrm10 && lib.show_vrm0x);
        lib.toggle_vrm0x();
        assert!(lib.show_vrm10 && !lib.show_vrm0x);

        let custom = AvatarAssetPath::new("avatars/custom.vrm")?;
        lib.register_import(custom.clone(), VrmVersion::Vrm10);
        assert_eq!(lib.import_candidate, custom);
        assert_eq!(lib.entries[0].path, custom);
        Ok(())
    }
}
