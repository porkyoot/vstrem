//! Pure VRM 0.x `extensions.VRM.materialProperties` `MToon` parser.

use serde_json::Value;

use super::material_types::ParsedMaterialProps;

pub fn as_usize(val: &Value) -> Option<usize> {
    val.as_u64().and_then(|v| usize::try_from(v).ok())
}

pub fn parse_vec3(val: &Value) -> Option<[f32; 3]> {
    let arr = val.as_array()?;
    Some([
        as_f32(arr.first()?)?,
        as_f32(arr.get(1)?)?,
        as_f32(arr.get(2)?)?,
    ])
}

pub fn as_f32(val: &Value) -> Option<f32> {
    let f = val.as_f64()?;
    if !f.is_finite() {
        return None;
    }
    let out = vstrem_tokens::f64_to_f32(f);
    out.is_finite().then_some(out)
}

/// Applies legacy VRM 0.x `materialProperties` `MToon` settings onto `props`.
pub fn apply_vrm0x_mtoon(v0: &Value, props: &mut ParsedMaterialProps) {
    props.is_mtoon = true;
    let vecs = v0.get("vectorProperties");
    let floats = v0.get("floatProperties");
    let texs = v0.get("textureProperties");
    props.mtoon_shade_rgb = vecs.and_then(|v| v.get("_ShadeColor")).and_then(parse_vec3);
    props.shade_tex_index = texs.and_then(|t| t.get("_ShadeTexture")).and_then(as_usize);
    props.matcap_tex_index = texs.and_then(|t| t.get("_SphereAdd")).and_then(as_usize);
    if props.matcap_tex_index.is_some() {
        props.mtoon.matcap_factor = [1.0, 1.0, 1.0];
    }
    if let Some(em) = vecs
        .and_then(|v| v.get("_EmissionColor"))
        .and_then(parse_vec3)
    {
        props.mtoon.emissive_factor = em;
    }
    if let Some(rq) = v0.get("renderQueue").and_then(Value::as_i64) {
        props.mtoon.render_queue_offset = i32::try_from(rq.saturating_sub(3000))
            .unwrap_or(0)
            .clamp(-1000, 1000);
    }
    if let Some(zwrite) = floats.and_then(|f| f.get("_ZWrite")).and_then(as_f32) {
        props.mtoon.transparent_with_z_write = zwrite > 0.5;
    }
    if let Some(toony) = floats.and_then(|f| f.get("_ShadeToony")).and_then(as_f32) {
        props.mtoon.shading_toony = toony.clamp(0.0, 1.0);
    }
    if let Some(shift) = floats.and_then(|f| f.get("_ShadeShift")).and_then(as_f32) {
        props.mtoon.shading_shift = shift.clamp(-1.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{ParsedMaterialProps, apply_vrm0x_mtoon};

    #[test]
    fn parses_vrm0x_mtoon_render_queue_and_zwrite() {
        let mut props = ParsedMaterialProps::default();
        apply_vrm0x_mtoon(
            &json!({
                "renderQueue": 3002,
                "floatProperties": { "_ZWrite": 0.0, "_ShadeToony": 0.7 },
                "textureProperties": { "_SphereAdd": 4 }
            }),
            &mut props,
        );
        assert!(props.is_mtoon);
        assert_eq!(props.mtoon.render_queue_offset, 2);
        assert!(!props.mtoon.transparent_with_z_write);
        assert_eq!(props.matcap_tex_index, Some(4));

        apply_vrm0x_mtoon(
            &json!({ "floatProperties": { "_ZWrite": 0.5, "_ShadeShift": -0.25 } }),
            &mut props,
        );
        assert!(!props.mtoon.transparent_with_z_write);
        assert!((props.mtoon.shading_shift - (-0.25)).abs() < 1e-5);

        apply_vrm0x_mtoon(
            &json!({ "floatProperties": { "_ZWrite": 1.0 } }),
            &mut props,
        );
        assert!(props.mtoon.transparent_with_z_write);
    }
}
