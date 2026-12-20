//! Declarative composition for Destination 2 — `Avatar` (`screen-02-avatar-library`).

use vstrem_domain::{AvatarSubView, StudioRoute};
use vstrem_i18n::{I18nKey, PageI18nKey};

use crate::organisms::StageOverlayMode;
use crate::roles::{DecoratorButtonVariant, IconGlyph, InteractionState, MediaAspect, SurfaceRole};
use crate::templates::{
    BtnSpec, ShellPageSpec, StageOverlaySlots, StudioViewProps, ThumbSpec, ToolbarIconSpec,
    avatar_subnav, build_shell_layout, dec_btn, filter_chip, grid_2x2, icon_toolbar_org,
    inspector_row, media_thumb,
};
use crate::tree::LayoutNode;

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

const fn vrm_thumb(
    id: u64,
    label: PageI18nKey,
    badge_key: Option<I18nKey>,
    state: InteractionState,
) -> LayoutNode {
    media_thumb(ThumbSpec {
        id,
        label: pkey(label),
        aspect: MediaAspect::Square1x1,
        badge: badge_key,
        state,
    })
}

fn screen_02_thumbs(state: InteractionState) -> LayoutNode {
    grid_2x2(
        5205,
        [5215, 5216],
        SurfaceRole::InspectorCard,
        [
            vrm_thumb(
                5206,
                PageI18nKey::AvatarFilterVrm10,
                Some(I18nKey::StatusAvatarLoaded),
                InteractionState::Selected,
            ),
            vrm_thumb(
                5207,
                PageI18nKey::AvatarFilterVrm0x,
                Some(pkey(PageI18nKey::AvatarFilterVrm0x)),
                state,
            ),
            vrm_thumb(
                5208,
                PageI18nKey::AvatarFilterVrm10,
                Some(pkey(PageI18nKey::AvatarFilterVrm10)),
                state,
            ),
            vrm_thumb(5209, PageI18nKey::AvatarFilterVrm0x, None, state),
        ],
    )
}

fn screen_02_inspector(state: InteractionState) -> Vec<LayoutNode> {
    let filters = inspector_row(
        5202,
        8.0,
        vec![
            filter_chip(
                5203,
                pkey(PageI18nKey::AvatarFilterVrm10),
                Some(IconGlyph::Check),
                true,
            ),
            filter_chip(5204, pkey(PageI18nKey::AvatarFilterVrm0x), None, false),
        ],
    );
    let import = dec_btn(
        BtnSpec {
            id: 5201,
            label: pkey(PageI18nKey::AvatarImportVrm),
            icon: IconGlyph::Plus,
            variant: DecoratorButtonVariant::PrimaryFilled,
        },
        state,
    );
    vec![import, filters, screen_02_thumbs(state)]
}

/// Declaratively composes `screen-02-avatar-library` inside `ShellLayout`.
#[must_use]
pub fn build_screen_02_avatar_library(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let pedestal_bar = icon_toolbar_org(
        5210,
        pkey(PageI18nKey::AvatarTurntablePlayPause),
        true,
        &[
            ToolbarIconSpec {
                id: 5211,
                label: pkey(PageI18nKey::AvatarTurntableSpeed05x),
                icon: IconGlyph::Minus,
                state,
            },
            ToolbarIconSpec {
                id: 5212,
                label: pkey(PageI18nKey::AvatarTurntablePlayPause),
                icon: IconGlyph::Play,
                state,
            },
            ToolbarIconSpec {
                id: 5213,
                label: pkey(PageI18nKey::AvatarTurntableSpeed10x),
                icon: IconGlyph::Plus,
                state,
            },
        ],
    );
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::Avatar(AvatarSubView::Library),
            inspector_title: pkey(PageI18nKey::AvatarTabLibrary),
            inspector_children: screen_02_inspector(state),
            stage_overlay: StageOverlayMode::TurntablePedestal,
            overlays: StageOverlaySlots::top_left_and_bottom(
                avatar_subnav(AvatarSubView::Library, state),
                pedestal_bar,
            ),
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_screen_02_avatar_library;
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;

    #[test]
    fn screen_02_solves_cleanly() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StudioViewProps::default_with_tokens(&p, &d);
        assert!(
            solve_layout(&build_screen_02_avatar_library(&fix, None), &d, 1600, 1000)?
                .controls
                .len()
                >= 10
        );
        Ok(())
    }
}
