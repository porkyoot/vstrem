//! Declarative composition for Destination 2 — `Avatar` (`screen-02-avatar-library`).

use vstrem_domain::{AvatarSubView, StudioRoute, TurntableState, VrmVersion};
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

fn thumb_for_slot(props: &StudioViewProps, slot: usize, base: InteractionState) -> LayoutNode {
    let id = 5206 + u64::try_from(slot).unwrap_or(0);
    let Some(entry) = props.avatar_library.entries.get(slot) else {
        return vrm_thumb(
            id,
            PageI18nKey::AvatarFilterVrm10,
            None,
            InteractionState::Disabled,
        );
    };
    let label = match entry.version {
        VrmVersion::Vrm10 => PageI18nKey::AvatarFilterVrm10,
        VrmVersion::Vrm0x => PageI18nKey::AvatarFilterVrm0x,
    };
    let is_active = props.active_avatar_path.as_ref() == Some(&entry.path);
    let st = if !props.avatar_library.matches_version(entry.version) {
        InteractionState::Disabled
    } else if is_active {
        InteractionState::Selected
    } else {
        base
    };
    let badge = if is_active {
        Some(I18nKey::StatusAvatarLoaded)
    } else {
        Some(pkey(label))
    };
    vrm_thumb(id, label, badge, st)
}

fn screen_02_thumbs(props: &StudioViewProps, state: InteractionState) -> LayoutNode {
    grid_2x2(
        5205,
        [5215, 5216],
        SurfaceRole::InspectorCard,
        [
            thumb_for_slot(props, 0, state),
            thumb_for_slot(props, 1, state),
            thumb_for_slot(props, 2, state),
            thumb_for_slot(props, 3, state),
        ],
    )
}

fn build_version_filters(lib: &vstrem_domain::AvatarLibraryState) -> LayoutNode {
    inspector_row(
        5202,
        8.0,
        vec![
            filter_chip(
                5203,
                pkey(PageI18nKey::AvatarFilterVrm10),
                lib.show_vrm10.then_some(IconGlyph::Check),
                lib.show_vrm10,
            ),
            filter_chip(
                5204,
                pkey(PageI18nKey::AvatarFilterVrm0x),
                lib.show_vrm0x.then_some(IconGlyph::Check),
                lib.show_vrm0x,
            ),
        ],
    )
}

fn build_pedestal_bar(
    tt: TurntableState,
    forced: Option<InteractionState>,
    state: InteractionState,
) -> LayoutNode {
    let tt_state = |target: TurntableState| {
        if forced.is_none() && tt == target {
            InteractionState::Selected
        } else {
            state
        }
    };
    let playing = forced.is_none() && tt != TurntableState::Paused;
    icon_toolbar_org(
        5210,
        pkey(PageI18nKey::AvatarTurntablePlayPause),
        true,
        &[
            ToolbarIconSpec {
                id: 5211,
                label: pkey(PageI18nKey::AvatarTurntableSpeed05x),
                icon: IconGlyph::Minus,
                state: tt_state(TurntableState::Playing05x),
            },
            ToolbarIconSpec {
                id: 5212,
                label: pkey(PageI18nKey::AvatarTurntablePlayPause),
                icon: if tt == TurntableState::Paused {
                    IconGlyph::Play
                } else {
                    IconGlyph::Pause
                },
                state: if playing {
                    InteractionState::Selected
                } else {
                    state
                },
            },
            ToolbarIconSpec {
                id: 5213,
                label: pkey(PageI18nKey::AvatarTurntableSpeed10x),
                icon: IconGlyph::Plus,
                state: tt_state(TurntableState::Playing10x),
            },
        ],
    )
}

/// Declaratively composes `screen-02-avatar-library` inside `ShellLayout`.
#[must_use]
pub fn build_screen_02_avatar_library(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let import = dec_btn(
        BtnSpec {
            id: 5201,
            label: pkey(PageI18nKey::AvatarImportVrm),
            icon: IconGlyph::Plus,
            variant: DecoratorButtonVariant::PrimaryFilled,
        },
        state,
    );
    let inspector_children = vec![
        import,
        build_version_filters(&props.avatar_library),
        screen_02_thumbs(props, state),
    ];
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::Avatar(AvatarSubView::Library),
            inspector_title: pkey(PageI18nKey::AvatarTabLibrary),
            inspector_children,
            stage_overlay: StageOverlayMode::TurntablePedestal,
            overlays: StageOverlaySlots::top_left_and_bottom(
                avatar_subnav(AvatarSubView::Library, state),
                build_pedestal_bar(props.shell.turntable, forced, state),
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
