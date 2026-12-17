//! Declarative composition for Destination 2 — `Avatar` (`screen-04` & `screen-05`).

use vstrem_domain::{AvatarSubView, StudioRoute};
use vstrem_i18n::{I18nKey, PageI18nKey};

use super::fixtures::StoryFixtureState;
use super::pages_shell::{ShellPageSpec, build_shell_layout};
use super::pages_widgets::{
    BtnSpec, avatar_subnav, dec_btn, filter_chip, inspector_row, seg_group, slider_h, switch_atom,
};
use crate::atoms::{LocalizedTemplate, TelemetryBadge};
use crate::molecules::SegmentedItem;
use crate::organisms::StageOverlayMode;
use crate::roles::{
    DecoratorButtonVariant, IconGlyph, InteractionState, SegmentedGroupKind, WidgetId,
};
use crate::tree::LayoutNode;

const fn pkey(k: PageI18nKey) -> I18nKey {
    I18nKey::Page(k)
}

fn screen_04_resets(state: InteractionState) -> LayoutNode {
    inspector_row(
        5409,
        8.0,
        vec![
            dec_btn(
                BtnSpec {
                    id: 5410,
                    label: pkey(PageI18nKey::BoneResetSelected),
                    icon: IconGlyph::Discard,
                    variant: DecoratorButtonVariant::Outlined,
                },
                state,
            ),
            dec_btn(
                BtnSpec {
                    id: 5411,
                    label: pkey(PageI18nKey::BoneResetAll),
                    icon: IconGlyph::Discard,
                    variant: DecoratorButtonVariant::TertiaryExpressive,
                },
                state,
            ),
        ],
    )
}

fn gizmo_mode_group(selected_segment: usize) -> LayoutNode {
    seg_group(
        5402,
        SegmentedGroupKind::ExclusiveConnected,
        vec![
            SegmentedItem {
                id: WidgetId(5403),
                label: pkey(PageI18nKey::BoneGizmoModeRotate),
                icon: IconGlyph::AspectRatio,
            },
            SegmentedItem {
                id: WidgetId(5404),
                label: pkey(PageI18nKey::BoneGizmoModeTranslate),
                icon: IconGlyph::PropsFx,
            },
        ],
        selected_segment % 2,
    )
}

fn screen_04_inspector(fixture: &StoryFixtureState, state: InteractionState) -> Vec<LayoutNode> {
    vec![
        switch_atom(
            5401,
            pkey(PageI18nKey::BoneMirrorSymmetry),
            fixture.switch_checked,
            state,
        ),
        gizmo_mode_group(fixture.selected_segment),
        LayoutNode::TelemetryBadge(TelemetryBadge {
            id: WidgetId(5405),
            label: pkey(PageI18nKey::BoneSelectorTitle),
            value_text: String::new(),
            value_template: Some(LocalizedTemplate::new(
                pkey(PageI18nKey::BoneOffsetReadout),
                &[("base", "0.0"), ("delta", "4.5")],
            )),
            active: true,
        }),
        slider_h(
            5406,
            pkey(PageI18nKey::BoneOffsetX),
            fixture.slider_value,
            state,
        ),
        slider_h(
            5407,
            pkey(PageI18nKey::BoneOffsetY),
            fixture.live_wave_value,
            state,
        ),
        slider_h(
            5408,
            pkey(PageI18nKey::BoneOffsetZ),
            fixture.threshold_rule.threshold,
            state,
        ),
        screen_04_resets(state),
    ]
}

/// Declaratively composes `screen-04-avatar-bone-offsets` inside `ShellLayout`.
#[must_use]
pub fn build_screen_04_avatar_bone_offsets(
    fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    build_shell_layout(
        fixture,
        state,
        ShellPageSpec {
            route: StudioRoute::Avatar(AvatarSubView::BoneOffsets),
            inspector_title: pkey(PageI18nKey::AvatarTabBoneOffsets),
            inspector_children: screen_04_inspector(fixture, state),
            top_tabs: Some(avatar_subnav(AvatarSubView::BoneOffsets, state)),
            stage_overlay: StageOverlayMode::SphericalBoneGizmo,
            stage_pods: vec![],
            stage_bottom: None,
        },
    )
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

fn screen_05_inspector(fixture: &StoryFixtureState, state: InteractionState) -> Vec<LayoutNode> {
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
            fixture.slider_value,
            state,
        ),
        slider_h(
            5507,
            pkey(PageI18nKey::SpringDamping),
            fixture.live_wave_value,
            state,
        ),
        slider_h(
            5508,
            pkey(PageI18nKey::SpringGravity),
            fixture.threshold_rule.threshold,
            state,
        ),
        switch_atom(
            5509,
            pkey(PageI18nKey::SpringAffectedByWind),
            fixture.switch_checked,
            state,
        ),
    ]
}

/// Declaratively composes `screen-05-avatar-spring-bones` inside `ShellLayout`.
#[must_use]
pub fn build_screen_05_avatar_spring_bones(
    fixture: &StoryFixtureState,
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
    build_shell_layout(
        fixture,
        state,
        ShellPageSpec {
            route: StudioRoute::Avatar(AvatarSubView::SpringBones),
            inspector_title: pkey(PageI18nKey::AvatarTabSpringBones),
            inspector_children: screen_05_inspector(fixture, state),
            top_tabs: Some(avatar_subnav(AvatarSubView::SpringBones, state)),
            stage_overlay: StageOverlayMode::SpringBoneCapsules,
            stage_pods: vec![gust_pill],
            stage_bottom: None,
        },
    )
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{build_screen_04_avatar_bone_offsets, build_screen_05_avatar_spring_bones};
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::taffy_solve::solve_layout;

    #[test]
    fn screen_04_and_05_solve_cleanly() -> Result<(), Box<dyn std::error::Error>> {
        let (p, d) = (PaletteTokens::embedded()?, M3eDimensions::embedded()?);
        let fix = StoryFixtureState::from_preset(StoryPreset::LiveWithStagedDrafts, &p, &d);
        let s4 = solve_layout(
            &build_screen_04_avatar_bone_offsets(&fix, None),
            &d,
            1440,
            900,
        )?;
        let s5 = solve_layout(
            &build_screen_05_avatar_spring_bones(&fix, None),
            &d,
            1440,
            900,
        )?;
        assert!(s4.controls.len() >= 10 && s5.controls.len() >= 10);
        Ok(())
    }
}
