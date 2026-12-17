//! Five structured Storybook chapters mirroring Atomic Design + Pages Sandbox.

use serde::{Deserialize, Serialize};
use vstrem_domain::I18nKey;

use super::fixtures::StoryFixtureState;
use crate::roles::InteractionState;
use crate::tree::LayoutNode;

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
    /// Creates a new static [`StoryDescriptor`].
    #[must_use]
    pub const fn new(
        id: &'static str,
        chapter: StoryChapter,
        title: I18nKey,
        builder: fn(&StoryFixtureState, Option<InteractionState>) -> LayoutNode,
    ) -> Self {
        Self {
            id,
            chapter,
            title,
            builder,
        }
    }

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
    /// `04 — Pages Sandbox` (Batches A, B, C in Phases 2.3–2.5).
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

#[cfg(test)]
mod tests {
    use super::StoryChapter;

    #[test]
    fn chapters_have_unique_slugs_and_labels() {
        let slugs: Vec<&str> = StoryChapter::ALL.iter().map(|c| c.slug()).collect();
        assert_eq!(
            slugs,
            ["foundations", "atoms", "molecules", "organisms", "pages"]
        );
        for c in StoryChapter::ALL {
            assert_ne!(c.label().ftl_id(), "");
        }
    }
}
