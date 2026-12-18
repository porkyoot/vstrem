//! Compile-time embedded Material Symbols SVGs (`assets/icons/`, zero network/runtime FS).

const EMBEDDED_SVGS: &[(&str, &str)] = &[
    (
        "assets/icons/rounded/accessibility_new/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/accessibility_new/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/add/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/add/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/air/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/air/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/aspect_ratio/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/aspect_ratio/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/auto_awesome/default_24px.svg",
        include_str!("../../../../assets/icons/rounded/auto_awesome/default_24px.svg"),
    ),
    (
        "assets/icons/rounded/auto_awesome/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/auto_awesome/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/auto_awesome/wght200_24px.svg",
        include_str!("../../../../assets/icons/rounded/auto_awesome/wght200_24px.svg"),
    ),
    (
        "assets/icons/rounded/auto_awesome/wght700_24px.svg",
        include_str!("../../../../assets/icons/rounded/auto_awesome/wght700_24px.svg"),
    ),
    (
        "assets/icons/rounded/check_circle/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/check_circle/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/check/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/check/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/chevron_left/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/chevron_left/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/chevron_right/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/chevron_right/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/close/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/close/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/content_copy/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/content_copy/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/dark_mode/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/dark_mode/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/face/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/face/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/favorite/default_24px.svg",
        include_str!("../../../../assets/icons/rounded/favorite/default_24px.svg"),
    ),
    (
        "assets/icons/rounded/favorite/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/favorite/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/home/default_24px.svg",
        include_str!("../../../../assets/icons/rounded/home/default_24px.svg"),
    ),
    (
        "assets/icons/rounded/light_mode/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/light_mode/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/orbit/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/orbit/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/palette/wght600grad200fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/palette/wght600grad200fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/pause/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/pause/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/person/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/person/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/play_arrow/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/play_arrow/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/remove/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/remove/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/rocket_launch/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/rocket_launch/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/search/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/search/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/settings/default_24px.svg",
        include_str!("../../../../assets/icons/rounded/settings/default_24px.svg"),
    ),
    (
        "assets/icons/rounded/star/default_24px.svg",
        include_str!("../../../../assets/icons/rounded/star/default_24px.svg"),
    ),
    (
        "assets/icons/rounded/star/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/star/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/terminal/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/terminal/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/tune/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/tune/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/upload/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/upload/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/videocam/default_24px.svg",
        include_str!("../../../../assets/icons/rounded/videocam/default_24px.svg"),
    ),
    (
        "assets/icons/rounded/videocam/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/videocam/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/visibility/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/visibility/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/water_drop/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/water_drop/fill1_24px.svg"),
    ),
    (
        "assets/icons/rounded/wb_sunny/fill1_24px.svg",
        include_str!("../../../../assets/icons/rounded/wb_sunny/fill1_24px.svg"),
    ),
];

/// Looks up an embedded Material Symbol SVG by relative path, falling back to style/name match.
#[must_use]
pub fn lookup_embedded_svg(rel_path: &str, style_slug: &str, name: &str) -> Option<&'static str> {
    let full_key = format!("assets/icons/{rel_path}");
    if let Some((_, svg)) = EMBEDDED_SVGS.iter().find(|(p, _)| *p == full_key) {
        return Some(svg);
    }
    let style_prefix = format!("assets/icons/{style_slug}/{name}/");
    if let Some((_, svg)) = EMBEDDED_SVGS
        .iter()
        .find(|(p, _)| p.starts_with(&style_prefix))
    {
        return Some(svg);
    }
    let name_needle = format!("/{name}/");
    EMBEDDED_SVGS
        .iter()
        .find(|(p, _)| p.contains(&name_needle))
        .map(|(_, svg)| *svg)
}

/// Returns the sorted list of all embedded Material Symbol names.
#[must_use]
pub fn embedded_catalog_names() -> Vec<String> {
    let mut names: Vec<String> = EMBEDDED_SVGS
        .iter()
        .filter_map(|(path, _)| {
            path.strip_prefix("assets/icons/")
                .and_then(|rel| rel.split('/').nth(1))
                .map(str::to_owned)
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

#[cfg(test)]
mod tests {
    use super::{embedded_catalog_names, lookup_embedded_svg};

    #[test]
    fn looks_up_embedded_svgs_and_lists_catalog() {
        let svg = lookup_embedded_svg("rounded/videocam/fill1_24px.svg", "rounded", "videocam");
        assert!(svg.is_some_and(|s| s.contains("<svg")));
        assert!(embedded_catalog_names().contains(&"videocam".to_owned()));
    }
}
