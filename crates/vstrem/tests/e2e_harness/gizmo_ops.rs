//! Helper gestures, 3D screen projection, and 14-screen E2E dashboard builder for `206d`.

use std::fmt::Write as _;
use std::path::PathBuf;

use glam::{Vec2, Vec3};
use vstrem::actor::HeadlessActor;
use vstrem::studio_driver::{StudioFrameDriver, StudioFrameResult};
use vstrem::studio_gizmo_drag::stage_crop_viewport;
use vstrem::studio_input::{StudioInputEvent, StudioPointerButton};
use vstrem_adapters::compute_camera_matrices;
use vstrem_adapters::ui_painter::encode_rgba_png;
use vstrem_core::gizmo::project_world_to_screen;
use vstrem_domain::{AmbianceSubView, AvatarSubView, FaceSubView, PropsFxSubView, StudioRoute};
use vstrem_ui_layout::SolvedLayout;

use crate::e2e_harness::filmstrip::{FilmstripPanel, write_contact_sheet};
use crate::e2e_harness::{E2E_H, E2E_W, settle_frames};

/// Parameters for [`drag_screen`].
#[derive(Debug, Clone, Copy)]
pub struct DragPath {
    pub from: Vec2,
    pub to: Vec2,
    pub steps: usize,
}

/// Named descriptor for one of the 14 real-engine Studio screens.
#[derive(Debug, Clone, Copy)]
struct RouteCapture {
    slug: &'static str,
    label: &'static str,
    route: StudioRoute,
}

const fn rc(slug: &'static str, label: &'static str, route: StudioRoute) -> RouteCapture {
    RouteCapture { slug, label, route }
}

const ALL_14_ROUTES: [RouteCapture; 14] = [
    rc("screen-01", "01 LIVE STUDIO", StudioRoute::LiveStudio),
    rc(
        "screen-02",
        "02 AVATAR LIB",
        StudioRoute::Avatar(AvatarSubView::Library),
    ),
    rc(
        "screen-03",
        "03 OSC KALMAN",
        StudioRoute::Avatar(AvatarSubView::OscKalman),
    ),
    rc(
        "screen-04",
        "04 BONE OFFSETS",
        StudioRoute::Avatar(AvatarSubView::BoneOffsets),
    ),
    rc(
        "screen-05",
        "05 SPRINGBONES",
        StudioRoute::Avatar(AvatarSubView::SpringBones),
    ),
    rc(
        "screen-06",
        "06 FACE THRESH",
        StudioRoute::Face(FaceSubView::CameraThresholds),
    ),
    rc(
        "screen-07",
        "07 EYES BLINK",
        StudioRoute::Face(FaceSubView::EyesBlink),
    ),
    rc(
        "screen-08",
        "08 SPRING CURVE",
        StudioRoute::Face(FaceSubView::TransitionsSpring),
    ),
    rc(
        "screen-09",
        "09 AMBIANCE WIND",
        StudioRoute::Ambiance(AmbianceSubView::Wind),
    ),
    rc(
        "screen-10",
        "10 CIELAB LIGHT",
        StudioRoute::Ambiance(AmbianceSubView::CielabLighting),
    ),
    rc(
        "screen-11",
        "11 MTOON SHADER",
        StudioRoute::Ambiance(AmbianceSubView::MToonShader),
    ),
    rc(
        "screen-12",
        "12 PROPS GIZMO",
        StudioRoute::PropsFx(PropsFxSubView::PropsAnchors),
    ),
    rc(
        "screen-13",
        "13 PARTICLE FX",
        StudioRoute::PropsFx(PropsFxSubView::ParticleFxCreator),
    ),
    rc(
        "screen-14",
        "14 SYSTEM TUI",
        StudioRoute::SystemTelemetryTui,
    ),
];

/// Projects a 3D world position to 2D canvas coordinates inside `StageViewportSlot`.
pub fn project_staged_point(
    actor: &HeadlessActor,
    solved: &SolvedLayout,
    world: Vec3,
) -> Result<Vec2, String> {
    let staged = actor.store().staged();
    let aspect = staged.camera.aspect_ratio.ratio();
    let vp = stage_crop_viewport(solved, aspect)
        .ok_or_else(|| "missing StageViewportSlot".to_owned())?;
    let (view_proj, _) = compute_camera_matrices(&staged.camera, aspect);
    project_world_to_screen(world, view_proj, vp)
        .ok_or_else(|| "world point behind camera".to_owned())
}

/// Performs a smooth primary mouse drag along `path` across headless frames.
pub fn drag_screen(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
    path: DragPath,
) -> Result<StudioFrameResult, String> {
    drop(driver.step_headless(
        actor,
        &[
            StudioInputEvent::PointerMoved(path.from),
            StudioInputEvent::PointerButton {
                button: StudioPointerButton::Primary,
                pressed: true,
            },
        ],
        0.016,
    )?);
    let n = path.steps.max(1);
    for i in 1..=n {
        let t = f32::from(u16::try_from(i).unwrap_or(1)) / f32::from(u16::try_from(n).unwrap_or(1));
        let pt = path.from.lerp(path.to, t);
        drop(driver.step_headless(actor, &[StudioInputEvent::PointerMoved(pt)], 0.016)?);
    }
    drop(driver.step_headless(
        actor,
        &[StudioInputEvent::PointerButton {
            button: StudioPointerButton::Primary,
            pressed: false,
        }],
        0.016,
    )?);
    driver.step_headless(actor, &[], 0.016)
}

/// Captures all 14 real-engine Studio routes (`1600x1000`), builds `all-e2e-filmstrips.png` and `SUMMARY.md`.
pub fn generate_14_screen_dashboard(
    driver: &mut StudioFrameDriver,
    actor: &mut HeadlessActor,
) -> Result<PathBuf, String> {
    let e2e_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/visual-diff/e2e");
    let screens_dir = e2e_dir.join("screens");
    std::fs::create_dir_all(&screens_dir)
        .map_err(|e| format!("mkdir {}: {e}", screens_dir.display()))?;

    let mut frames: Vec<(&str, StudioFrameResult)> = Vec::with_capacity(14);
    for item in ALL_14_ROUTES {
        actor.store_mut().navigate(item.route);
        let res = settle_frames(driver, actor, 2)?;
        let png = encode_rgba_png(res.width, res.height, &res.rgba)?;
        let path = screens_dir.join(format!("{}.png", item.slug));
        std::fs::write(&path, png).map_err(|e| format!("write {}: {e}", path.display()))?;
        frames.push((item.label, res));
    }
    let panels: Vec<FilmstripPanel<'_>> = frames
        .iter()
        .map(|(label, r)| FilmstripPanel {
            label,
            src_w: E2E_W,
            src_h: E2E_H,
            rgba: &r.rgba,
        })
        .collect();
    write_contact_sheet(&e2e_dir.join("all-e2e-filmstrips.png"), &panels)?;
    let summary_path = e2e_dir.join("SUMMARY.md");
    std::fs::write(&summary_path, build_summary_markdown())
        .map_err(|e| format!("write {}: {e}", summary_path.display()))?;
    Ok(summary_path)
}

fn build_summary_markdown() -> String {
    let mut md =
        String::from("# `vstrem` — End-to-End Visual Verification Dashboard (Stage 2)\n\n");
    md.push_str("## Phase Contact Sheets (`206a`..`206d`)\n\n");
    md.push_str("- **206a**: `206a-camera-and-staging-filmstrip.png`\n");
    md.push_str("- **206b**: `206b-appearance-mtoon-wind-filmstrip.png`\n");
    md.push_str("- **206c**: `206c-tracking-ghostbars-bones-filmstrip.png`\n");
    md.push_str("- **206d**: `206d-gizmos-particles-system-filmstrip.png`\n");
    md.push_str("- **All 14 Real-Engine Screens**: `all-e2e-filmstrips.png`\n\n");
    for item in ALL_14_ROUTES {
        let _ = writeln!(
            md,
            "- `{}` ({}): `screens/{}.png`",
            item.slug, item.label, item.slug
        );
    }
    md
}

#[test]
fn route_catalog_lists_all_14_screens_in_summary_markdown() {
    assert_eq!(ALL_14_ROUTES.len(), 14);
    let md = build_summary_markdown();
    assert!(md.contains("screen-01") && md.contains("screen-14"));
}
