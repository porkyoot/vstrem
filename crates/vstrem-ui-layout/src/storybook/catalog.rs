//! 5-chapter navigable Storybook catalog registry (`00 Foundations` .. `04 Pages Sandbox`).

use serde::{Deserialize, Serialize};
use vstrem_domain::I18nKey;

use super::catalog_atoms::{build_atoms_buttons, build_atoms_controls, build_atoms_media_badges};
use super::catalog_molecules::{
    build_molecules_expression_staging, build_molecules_segmented, build_molecules_sliders,
};
use super::catalog_organisms::{build_organisms_editors, build_organisms_shell};
use super::catalog_pages::{build_foundations, build_pages_sandbox};
use super::catalog_shapes::{build_atoms_material_icons, build_atoms_material_shapes};
use super::fixtures::StoryFixtureState;
use crate::roles::InteractionState;
use crate::tree::LayoutNode;

/// Five structured Storybook chapters mirroring Atomic Design + Pages Sandbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum StoryChapter {
    /// `00 — Foundations & Tokens`.
    FoundationsTokens,
    /// `01 — Atoms`.
    Atoms,
    /// `02 — Molecules`.
    Molecules,
    /// `03 — Organisms`.
    Organisms,
    /// `04 — Pages Sandbox` (ready for Batches A, B, C in Phases 2.3–2.5).
    PagesSandbox,
}

impl StoryChapter {
    /// All 5 Storybook chapters in canonical navigation order.
    pub const ALL: [Self; 5] = [
        Self::FoundationsTokens,
        Self::Atoms,
        Self::Molecules,
        Self::Organisms,
        Self::PagesSandbox,
    ];

    /// Localized Fluent chapter title key.
    #[must_use]
    pub const fn label(self) -> I18nKey {
        match self {
            Self::FoundationsTokens => I18nKey::StorybookChapterFoundations,
            Self::Atoms => I18nKey::StorybookChapterAtoms,
            Self::Molecules => I18nKey::StorybookChapterMolecules,
            Self::Organisms => I18nKey::StorybookChapterOrganisms,
            Self::PagesSandbox => I18nKey::StorybookChapterPages,
        }
    }

    /// Stable CLI filter prefix slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::FoundationsTokens => "foundations",
            Self::Atoms => "atoms",
            Self::Molecules => "molecules",
            Self::Organisms => "organisms",
            Self::PagesSandbox => "pages",
        }
    }
}

/// Static descriptor for a single Storybook story entry.
#[derive(Debug, Clone, Copy)]
pub struct StoryDescriptor {
    /// Stable story identifier (e.g. `"molecules/sliders"`).
    pub id: &'static str,
    /// Parent Storybook chapter.
    pub chapter: StoryChapter,
    /// Localized Fluent story title key.
    pub title: I18nKey,
    builder: fn(&StoryFixtureState, Option<InteractionState>) -> LayoutNode,
}

impl StoryDescriptor {
    /// Builds the declarative [`LayoutNode`] tree for this story given `fixture` and optional forced state.
    #[must_use]
    pub fn build(
        &self,
        fixture: &StoryFixtureState,
        forced: Option<InteractionState>,
    ) -> LayoutNode {
        (self.builder)(fixture, forced)
    }
}

const STORIES: &[StoryDescriptor] = &[
    StoryDescriptor {
        id: "foundations/tokens-and-typography",
        chapter: StoryChapter::FoundationsTokens,
        title: I18nKey::StorybookChapterFoundations,
        builder: build_foundations,
    },
    StoryDescriptor {
        id: "atoms/decorator-buttons",
        chapter: StoryChapter::Atoms,
        title: I18nKey::AtomButtonRole,
        builder: build_atoms_buttons,
    },
    StoryDescriptor {
        id: "atoms/icon-switch-comparator",
        chapter: StoryChapter::Atoms,
        title: I18nKey::AtomSwitchRole,
        builder: build_atoms_controls,
    },
    StoryDescriptor {
        id: "atoms/thumbnails-and-badges",
        chapter: StoryChapter::Atoms,
        title: I18nKey::AtomThumbnailRole,
        builder: build_atoms_media_badges,
    },
    StoryDescriptor {
        id: "atoms/material-shapes",
        chapter: StoryChapter::Atoms,
        title: I18nKey::AtomThumbnailRole,
        builder: build_atoms_material_shapes,
    },
    StoryDescriptor {
        id: "atoms/material-icons",
        chapter: StoryChapter::Atoms,
        title: I18nKey::AtomButtonRole,
        builder: build_atoms_material_icons,
    },
    StoryDescriptor {
        id: "molecules/sliders",
        chapter: StoryChapter::Molecules,
        title: I18nKey::SliderValueRole,
        builder: build_molecules_sliders,
    },
    StoryDescriptor {
        id: "molecules/segmented-groups",
        chapter: StoryChapter::Molecules,
        title: I18nKey::SegmentedGroupRole,
        builder: build_molecules_segmented,
    },
    StoryDescriptor {
        id: "molecules/expression-and-staging",
        chapter: StoryChapter::Molecules,
        title: I18nKey::StagingCommitToLive,
        builder: build_molecules_expression_staging,
    },
    StoryDescriptor {
        id: "organisms/nav-rail-and-toolbar",
        chapter: StoryChapter::Organisms,
        title: I18nKey::ToolbarFloatingRole,
        builder: build_organisms_shell,
    },
    StoryDescriptor {
        id: "organisms/spatial-and-color",
        chapter: StoryChapter::Organisms,
        title: I18nKey::OrbitalSphereRole,
        builder: build_organisms_editors,
    },
    StoryDescriptor {
        id: "pages/sandbox-placeholder",
        chapter: StoryChapter::PagesSandbox,
        title: I18nKey::StorybookPagesPlaceholder,
        builder: build_pages_sandbox,
    },
];

/// Pure static Storybook story registry supporting chapter browsing and CLI filtering.
pub struct StoryRegistry;

impl StoryRegistry {
    /// Returns every registered story across all 5 chapters.
    #[must_use]
    pub const fn all() -> &'static [StoryDescriptor] {
        STORIES
    }

    /// Returns all stories belonging to `chapter`.
    #[must_use]
    pub fn by_chapter(chapter: StoryChapter) -> Vec<&'static StoryDescriptor> {
        STORIES.iter().filter(|s| s.chapter == chapter).collect()
    }

    /// Looks up a story by exact `id`.
    #[must_use]
    pub fn find(id: &str) -> Option<&'static StoryDescriptor> {
        STORIES.iter().find(|s| s.id == id)
    }

    /// Filters stories by optional case-insensitive substring on `id` or chapter slug.
    #[must_use]
    pub fn filter(query: Option<&str>) -> Vec<&'static StoryDescriptor> {
        let Some(raw) = query.map(str::trim).filter(|q| !q.is_empty()) else {
            return STORIES.iter().collect();
        };
        let needle = raw.to_ascii_lowercase();
        STORIES
            .iter()
            .filter(|s| {
                s.id.to_ascii_lowercase().contains(&needle)
                    || s.chapter.slug().to_ascii_lowercase().contains(&needle)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{StoryChapter, StoryRegistry};

    #[test]
    fn registry_covers_all_five_chapters_and_filters_cleanly() {
        assert_eq!(StoryRegistry::all().len(), 12);
        let expected_slugs = ["foundations", "atoms", "molecules", "organisms", "pages"];
        for (chapter, expected) in StoryChapter::ALL.into_iter().zip(expected_slugs) {
            assert_eq!(chapter.slug(), expected);
            assert_ne!(chapter.label().ftl_id(), "");
            let entries = StoryRegistry::by_chapter(chapter);
            assert!(!entries.is_empty());
            assert!(entries.iter().all(|s| s.chapter == chapter));
        }
        assert_eq!(StoryRegistry::by_chapter(StoryChapter::Atoms).len(), 5);
        assert!(StoryRegistry::find("molecules/sliders").is_some());
        assert!(StoryRegistry::find("nonexistent/story").is_none());
        assert_eq!(StoryRegistry::filter(None).len(), 12);
        assert_eq!(StoryRegistry::filter(Some("   ")).len(), 12);
        assert_eq!(StoryRegistry::filter(Some("ATOMS")).len(), 5);
        assert_eq!(StoryRegistry::filter(Some("sliders")).len(), 1);
        assert!(StoryRegistry::filter(Some("does-not-exist")).is_empty());
    }
}
