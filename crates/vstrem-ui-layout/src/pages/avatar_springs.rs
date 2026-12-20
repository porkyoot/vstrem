//! Declarative composition for Destination 2 — `Avatar` (`screen-05-avatar-spring-bones`).

use vstrem_domain::{AvatarSubView, StudioRoute};
use vstrem_i18n::{I18nKey, PageI18nKey};

use crate::organisms::StageOverlayMode;
use crate::roles::{DecoratorButtonVariant, IconGlyph, InteractionState};
use crate::templates::{
    BtnSpec, StagedRouteMeta, StagedScreenParts, StudioViewProps, avatar_subnav,
    build_staged_screen, dec_btn, filter_chip, inspector_row, slider_h, switch_atom,
};
use crate::tree::LayoutNode;

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

fn spring_group_chips(selected_idx: usize) -> LayoutNode {
    let idx = selected_idx.min(2);
    inspector_row(
        5502,
        8.0,
        vec![
            filter_chip(
                5503,
                pkey(PageI18nKey::SpringGroupHair),
                (idx == 0).then_some(IconGlyph::Wind),
                idx == 0,
            ),
            filter_chip(
                5504,
                pkey(PageI18nKey::SpringGroupEars),
                (idx == 1).then_some(IconGlyph::Wind),
                idx == 1,
            ),
            filter_chip(
                5505,
                pkey(PageI18nKey::SpringGroupCape),
                (idx == 2).then_some(IconGlyph::Wind),
                idx == 2,
            ),
        ],
    )
}

fn screen_05_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
    let sg = &props.spring_group;
    let add_btn = dec_btn(
        BtnSpec {
            id: 5501,
            label: pkey(PageI18nKey::SpringAddGroup),
            icon: IconGlyph::Plus,
            variant: DecoratorButtonVariant::PrimaryFilled,
        },
        state,
    );
    vec![
        add_btn,
        spring_group_chips(sg.selected_group),
        slider_h(
            5506,
            pkey(PageI18nKey::SpringStiffness),
            sg.stiffness,
            state,
        ),
        slider_h(5507, pkey(PageI18nKey::SpringDamping), sg.damping, state),
        slider_h(5508, pkey(PageI18nKey::SpringGravity), sg.gravity, state),
        switch_atom(
            5509,
            pkey(PageI18nKey::SpringAffectedByWind),
            sg.affected_by_wind,
            state,
        ),
    ]
}

const SCREEN_05_META: StagedRouteMeta = StagedRouteMeta {
    route: StudioRoute::Avatar(AvatarSubView::SpringBones),
    inspector_title: pkey(PageI18nKey::AvatarTabSpringBones),
    stage_overlay: StageOverlayMode::SpringBoneCapsules,
    bottom_action: Some(BtnSpec {
        id: 5510,
        label: pkey(PageI18nKey::SpringTriggerTestGust),
        icon: IconGlyph::Wind,
        variant: DecoratorButtonVariant::TertiaryExpressive,
    }),
};

/// Declaratively composes `screen-05-avatar-spring-bones` inside `ShellLayout`.
#[must_use]
pub fn build_screen_05_avatar_spring_bones(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let parts = StagedScreenParts {
        subnav: avatar_subnav(AvatarSubView::SpringBones, state),
        inspector: screen_05_inspector(props, state),
    };
    build_staged_screen(props, forced, SCREEN_05_META, parts)
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::build_screen_05_avatar_spring_bones;
    use crate::taffy_solve::solve_layout;
    use crate::templates::StudioViewProps;

    #[test]
    fn screen_05_solves_cleanly() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let props = StudioViewProps::default_with_tokens(&p, &d);
        let solved = solve_layout(
            &build_screen_05_avatar_spring_bones(&props, None),
            &d,
            1600,
            1000,
        )?;
        assert!(solved.controls.len() >= 10);
        Ok(())
    }
}
