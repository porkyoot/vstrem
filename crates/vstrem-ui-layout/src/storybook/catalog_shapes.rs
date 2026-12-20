//! Storybook layout builder for the 35 official Material Design 3 Expressive shapes showcase.

use vstrem_i18n::I18nKey;

use super::fixtures::StoryFixtureState;
use crate::icons::{
    MaterialIconNode, MaterialSymbolGrade, MaterialSymbolSpec, MaterialSymbolStyle,
    MaterialSymbolWeight,
};
use crate::roles::{InteractionState, SurfaceRole, WidgetId};
use crate::shapes::{MaterialShape, ShapeCropDecorator};
use crate::tree::{LayoutNode, StackDirection};

/// Builds a 7×5 grid showcasing all 35 official Material Design 3 Expressive [`MaterialShape`]s.
pub fn build_atoms_material_shapes(
    _fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let rows = MaterialShape::ALL
        .chunks(7)
        .enumerate()
        .map(|(row_idx, chunk)| {
            let children = chunk
                .iter()
                .enumerate()
                .map(|(col_idx, &shape)| {
                    let id = 1400 + u64::try_from(row_idx * 10 + col_idx + 1).unwrap_or(1);
                    LayoutNode::ShapeCrop(ShapeCropDecorator {
                        id: WidgetId(id),
                        shape,
                        label: I18nKey::AtomThumbnailRole,
                        state,
                    })
                })
                .collect();
            LayoutNode::Container {
                id: WidgetId(1480 + u64::try_from(row_idx).unwrap_or(0)),
                direction: StackDirection::Row,
                surface: SurfaceRole::Canvas,
                children,
            }
        })
        .collect();
    LayoutNode::Container {
        id: WidgetId(1400),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        children: rows,
    }
}

fn icon_row(
    row_id: u64,
    base_id: u64,
    specs: Vec<MaterialSymbolSpec>,
    state: InteractionState,
) -> LayoutNode {
    let children = specs
        .into_iter()
        .enumerate()
        .map(|(idx, spec)| {
            LayoutNode::MaterialIcon(MaterialIconNode {
                id: WidgetId(base_id + u64::try_from(idx).unwrap_or(0)),
                spec,
                label: I18nKey::AtomButtonRole,
                state,
            })
        })
        .collect();
    LayoutNode::Container {
        id: WidgetId(row_id),
        direction: StackDirection::Row,
        surface: SurfaceRole::Canvas,
        children,
    }
}

/// Builds a 3-row parameterized Google Material Symbols Rounded showcase (catalog, fill, weight, grade).
pub fn build_atoms_material_icons(
    _fixture: &StoryFixtureState,
    forced: Option<InteractionState>,
) -> LayoutNode {
    let state = forced.unwrap_or(InteractionState::Resting);
    let styles = vec![
        MaterialSymbolSpec::new("home").with_style(MaterialSymbolStyle::Rounded),
        MaterialSymbolSpec::new("search")
            .with_style(MaterialSymbolStyle::Rounded)
            .with_filled(true),
        MaterialSymbolSpec::new("water_drop")
            .with_style(MaterialSymbolStyle::Rounded)
            .with_filled(true),
        MaterialSymbolSpec::new("videocam").with_style(MaterialSymbolStyle::Rounded),
        MaterialSymbolSpec::new("settings").with_style(MaterialSymbolStyle::Rounded),
    ];
    let fills = vec![
        MaterialSymbolSpec::new("favorite").with_filled(false),
        MaterialSymbolSpec::new("favorite").with_filled(true),
        MaterialSymbolSpec::new("star").with_filled(false),
        MaterialSymbolSpec::new("star").with_filled(true),
        MaterialSymbolSpec::new("play_arrow").with_filled(true),
    ];
    let weights = vec![
        MaterialSymbolSpec::new("auto_awesome").with_weight(MaterialSymbolWeight::W200),
        MaterialSymbolSpec::new("auto_awesome").with_weight(MaterialSymbolWeight::W400),
        MaterialSymbolSpec::new("auto_awesome").with_weight(MaterialSymbolWeight::W700),
        MaterialSymbolSpec::new("palette")
            .with_weight(MaterialSymbolWeight::W600)
            .with_grade(MaterialSymbolGrade::High)
            .with_filled(true),
        MaterialSymbolSpec::new("rocket_launch")
            .with_style(MaterialSymbolStyle::Rounded)
            .with_filled(true),
    ];
    LayoutNode::Container {
        id: WidgetId(1500),
        direction: StackDirection::Column,
        surface: SurfaceRole::Canvas,
        children: vec![
            icon_row(1510, 1511, styles, state),
            icon_row(1520, 1521, fills, state),
            icon_row(1530, 1531, weights, state),
        ],
    }
}

#[cfg(test)]
mod tests {
    use vstrem_tokens::{M3eDimensions, PaletteTokens};

    use super::{build_atoms_material_icons, build_atoms_material_shapes};
    use crate::roles::WidgetId;
    use crate::storybook::fixtures::{StoryFixtureState, StoryPreset};
    use crate::tree::LayoutNode;

    fn assert_shape_id(node: &LayoutNode, expected: u64) {
        if let LayoutNode::ShapeCrop(s) = node {
            assert_eq!(s.id, WidgetId(expected));
        }
    }

    #[test]
    fn builds_five_rows_of_seven_material_shapes() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let fix = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &p, &d);
        let LayoutNode::Container { children, .. } = build_atoms_material_shapes(&fix, None) else {
            return Ok(());
        };
        assert_eq!(children.len(), 5);
        if let LayoutNode::Container {
            id, children: r0, ..
        } = &children[0]
        {
            assert_eq!(*id, WidgetId(1480));
            assert_shape_id(&r0[0], 1401);
            assert_shape_id(&r0[1], 1402);
        }
        if let LayoutNode::Container {
            id, children: r1, ..
        } = &children[1]
        {
            assert_eq!(*id, WidgetId(1481));
            assert_shape_id(&r1[0], 1411);
        }
        Ok(())
    }

    #[test]
    fn builds_material_icons_grid() -> Result<(), vstrem_tokens::TokenError> {
        let p = PaletteTokens::embedded()?;
        let d = M3eDimensions::embedded()?;
        let fix = StoryFixtureState::from_preset(StoryPreset::CleanIdle, &p, &d);
        let LayoutNode::Container {
            children: icon_rows,
            ..
        } = build_atoms_material_icons(&fix, None)
        else {
            return Ok(());
        };
        if let LayoutNode::Container { children: ir0, .. } = &icon_rows[0]
            && let LayoutNode::MaterialIcon(m) = &ir0[0]
        {
            assert_eq!(m.id, WidgetId(1511));
        }
        Ok(())
    }
}
