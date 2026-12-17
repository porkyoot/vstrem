//! 5-chapter navigable Storybook catalog registry (`00 Foundations` .. `04 Pages Sandbox`).

use super::catalog_chapters::{StoryChapter, StoryDescriptor};
use super::catalog_entries::STORIES;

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
        assert_eq!(StoryRegistry::all().len(), 25);
        let expected_slugs = ["foundations", "atoms", "molecules", "organisms", "pages"];
        for (chapter, expected) in StoryChapter::ALL.into_iter().zip(expected_slugs) {
            assert_eq!(chapter.slug(), expected);
            assert_ne!(chapter.label().ftl_id(), "");
            let entries = StoryRegistry::by_chapter(chapter);
            assert!(!entries.is_empty());
            assert!(entries.iter().all(|s| s.chapter == chapter));
        }
        assert_eq!(StoryRegistry::by_chapter(StoryChapter::Atoms).len(), 5);
        assert_eq!(
            StoryRegistry::by_chapter(StoryChapter::PagesSandbox).len(),
            14
        );
        assert!(StoryRegistry::find("molecules/sliders").is_some());
        assert!(StoryRegistry::find("pages/screen-01-live-studio").is_some());
        assert!(StoryRegistry::find("pages/screen-06-face-camera-thresholds").is_some());
        assert!(StoryRegistry::find("pages/screen-11-ambiance-mtoon-shader").is_some());
        assert!(StoryRegistry::find("pages/screen-14-system-telemetry-tui").is_some());
        assert!(StoryRegistry::find("nonexistent/story").is_none());
        assert_eq!(StoryRegistry::filter(None).len(), 25);
        assert_eq!(StoryRegistry::filter(Some("   ")).len(), 25);
        assert_eq!(StoryRegistry::filter(Some("ATOMS")).len(), 5);
        assert_eq!(StoryRegistry::filter(Some("sliders")).len(), 1);
        assert!(StoryRegistry::filter(Some("does-not-exist")).is_empty());
    }
}
