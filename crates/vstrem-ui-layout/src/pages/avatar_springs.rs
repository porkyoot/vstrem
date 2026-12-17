//! Declarative composition for Destination 2 — `Avatar` (`screen-05-avatar-spring-bones`).

use vstrem_domain::{AvatarSubView, StudioRoute};
use vstrem_i18n::{I18nKey, PageI18nKey};

use crate::organisms::StageOverlayMode;
use crate::roles::{DecoratorButtonVariant, IconGlyph, InteractionState};
use crate::templates::{
    BtnSpec, ShellPageSpec, StudioViewProps, avatar_subnav, build_shell_layout, dec_btn,
    filter_chip, inspector_row, slider_h, switch_atom,
};
use crate::tree::LayoutNode;

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

fn spring_group_chips() -> LayoutNode {
    inspector_row(
        5502,
        8.0,
        vec![
            filter_chip(
                5503,
                pkey(PageI18nKey::SpringGroupHair),
                Some(IconGlyph::Wind),
                true,
            ),
            filter_chip(5504, pkey(PageI18nKey::SpringGroupEars), None, false),
            filter_chip(5505, pkey(PageI18nKey::SpringGroupCape), None, false),
        ],
    )
}

fn screen_05_inspector(props: &StudioViewProps, state: InteractionState) -> Vec<LayoutNode> {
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
        spring_group_chips(),
        slider_h(
            5506,
            pkey(PageI18nKey::SpringStiffness),
            props.slider_value,
            state,
        ),
        slider_h(
            5507,
            pkey(PageI18nKey::SpringDamping),
            props.live_wave_value,
            state,
        ),
        slider_h(
            5508,
            pkey(PageI18nKey::SpringGravity),
            props.threshold_rule.threshold,
            state,
        ),
        switch_atom(
            5509,
            pkey(PageI18nKey::SpringAffectedByWind),
            props.switch_checked,
            state,
        ),
    ]
}

/// Declaratively composes `screen-05-avatar-spring-bones` inside `ShellLayout`.
#[must_use]
pub fn build_screen_05_avatar_spring_bones(
    props: &StudioViewProps,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let gust_pill = dec_btn(
        BtnSpec {
            id: 5510,
            label: pkey(PageI18nKey::SpringTriggerTestGust),
            icon: IconGlyph::Wind,
            variant: DecoratorButtonVariant::TertiaryExpressive,
        },
        state,
    );
    let mut children = vec![avatar_subnav(AvatarSubView::SpringBones, state)];
    children.extend(screen_05_inspector(props, state));
    build_shell_layout(
        props,
        state,
        ShellPageSpec {
            route: StudioRoute::Avatar(AvatarSubView::SpringBones),
            inspector_title: pkey(PageI18nKey::AvatarTabSpringBones),
            inspector_children: children,
            top_tabs: None,
            stage_overlay: StageOverlayMode::SpringBoneCapsules,
            stage_pods: vec![gust_pill],
            stage_bottom: None,
        },
    )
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
            1440,
            900,
        )?;
        assert!(solved.controls.len() >= 10);
        Ok(())
    }
}
