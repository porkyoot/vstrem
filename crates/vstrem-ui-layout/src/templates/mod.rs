//! Atomic Design `templates` layer: pure `ShellLayout` & `StudioViewProps` decoupled from Storybook.

mod cards;
mod props;
mod shell;
mod sub_props;
mod subnav;
mod tracking_props;
mod widgets;
mod workspace;

pub use cards::{
    ThumbSpec, assist_chip, floating_pod_col, floating_pod_row, grid_2x2, media_thumb,
    templated_badge, tonal_module_card,
};
pub use props::StudioViewProps;
pub use shell::{
    ShellPageSpec, StageOverlaySlots, StagedRouteMeta, StagedScreenParts, build_shell_layout,
    build_shell_layout_with_workspace, build_staged_screen,
};
pub use sub_props::{
    LiveStudioViewProps, PropsFxViewProps, SpringGroupViewProps, SystemTelemetryViewProps,
    WindViewProps, camera_distance_to_zoom_unit, prop_scale_to_unit,
};
pub use subnav::{ToolbarIconSpec, aspect_ratio_bar, avatar_subnav, icon_toolbar_org};
pub use tracking_props::{TrackingViewProps, bone_rad_to_slider, format_osc_badge};
pub use widgets::{
    BtnSpec, badge, chip_row_4, dec_btn, exclusive_group, filter_chip, ghost_slider, inspector_row,
    seg_group, seg_item, slider_h, subnav_group, switch_atom,
};
