//! Atomic Design `templates` layer: pure `ShellLayout` & `StudioViewProps` decoupled from Storybook.

mod props;
mod shell;
mod subnav;
mod widgets;

pub use props::StudioViewProps;
pub use shell::{ShellPageSpec, build_shell_layout, build_shell_layout_with_workspace};
pub use subnav::{aspect_ratio_bar, avatar_subnav};
pub use widgets::{
    BtnSpec, badge, chip_row_4, dec_btn, exclusive_group, filter_chip, ghost_slider, inspector_row,
    seg_group, seg_item, slider_h, subnav_group, switch_atom,
};
