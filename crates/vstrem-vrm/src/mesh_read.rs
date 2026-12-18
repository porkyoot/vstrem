//! Render-queue-sorted glTF primitive extraction for VRM 0.x / 1.0 meshes.

use std::collections::BTreeSet;

use super::material_read::ParsedMaterialProps;
use super::types::{MaterialAlphaMode, VrmMesh, VrmTexture};
use super::vertex_read::{decode_image_to_rgba8, read_primitive_vertices};

struct MeshBinding {
    mesh: usize,
    node: Option<usize>,
    skin: Option<usize>,
}

struct ExtractCtx<'a> {
    document: &'a gltf::Document,
    buffers: &'a [gltf::buffer::Data],
    images: &'a [gltf::image::Data],
    mat_meta: &'a [ParsedMaterialProps],
}

struct MeshTextures {
    base: Option<VrmTexture>,
    shade: Option<VrmTexture>,
    emissive: Option<VrmTexture>,
    matcap: Option<VrmTexture>,
}

/// Extracts all renderable [`VrmMesh`] primitives from a glTF document, sorted by
/// `(alpha_bucket, render_queue_offset)` so `Opaque`, `Mask`, `Blend+ZWrite`, and `Blend`
/// layers (such as eye sclera -> iris -> highlight -> eyelashes) render in exact `MToon` order.
#[must_use]
pub fn extract_meshes(
    document: &gltf::Document,
    buffers: &[gltf::buffer::Data],
    images: &[gltf::image::Data],
    mat_meta: &[ParsedMaterialProps],
) -> Vec<VrmMesh> {
    let ctx = ExtractCtx {
        document,
        buffers,
        images,
        mat_meta,
    };
    let mut out = Vec::new();
    let mut seen_meshes = BTreeSet::new();
    for node in document.nodes() {
        if let Some(mesh) = node.mesh() {
            seen_meshes.insert(mesh.index());
            let binding = MeshBinding {
                mesh: mesh.index(),
                node: Some(node.index()),
                skin: node.skin().map(|s| s.index()),
            };
            append_mesh_primitives(&mesh, &binding, &ctx, &mut out);
        }
    }
    for mesh in document.meshes() {
        if !seen_meshes.contains(&mesh.index()) {
            let binding = MeshBinding {
                mesh: mesh.index(),
                node: None,
                skin: None,
            };
            append_mesh_primitives(&mesh, &binding, &ctx, &mut out);
        }
    }
    out.sort_by_key(|m| {
        (
            render_bucket(m.alpha_mode, m.mtoon.transparent_with_z_write),
            m.mtoon.render_queue_offset,
        )
    });
    out
}

const fn render_bucket(mode: MaterialAlphaMode, z_write: bool) -> u8 {
    match mode {
        MaterialAlphaMode::Opaque => 0,
        MaterialAlphaMode::Mask { .. } => 1,
        MaterialAlphaMode::Blend if z_write => 2,
        MaterialAlphaMode::Blend => 3,
    }
}

fn append_mesh_primitives(
    mesh: &gltf::Mesh<'_>,
    binding: &MeshBinding,
    ctx: &ExtractCtx<'_>,
    out: &mut Vec<VrmMesh>,
) {
    for prim in mesh.primitives() {
        if let Some(extracted) = extract_primitive(binding, &prim, ctx) {
            out.push(extracted);
        }
    }
}

fn extract_primitive(
    binding: &MeshBinding,
    prim: &gltf::Primitive<'_>,
    ctx: &ExtractCtx<'_>,
) -> Option<VrmMesh> {
    let reader = prim.reader(|buf| ctx.buffers.get(buf.index()).map(|d| d.0.as_slice()));
    let vertices = read_primitive_vertices(&reader)?;
    let indices: Vec<u32> = reader.read_indices().map_or_else(
        || (0..u32::try_from(vertices.len()).unwrap_or(0)).collect(),
        |r| r.into_u32().collect(),
    );
    let material_index = prim.material().index();
    let meta = material_index
        .and_then(|idx| ctx.mat_meta.get(idx))
        .copied()
        .unwrap_or_default();
    let base_color = prim.material().pbr_metallic_roughness().base_color_factor();
    let shade_color = resolve_shade_color(base_color, meta.mtoon_shade_rgb);
    let textures = extract_mesh_textures(prim, &meta, ctx);
    let morph_deltas = reader
        .read_morph_targets()
        .map(|target| {
            target
                .0
                .map_or_else(|| vec![[0.0, 0.0, 0.0]; vertices.len()], Iterator::collect)
        })
        .collect();
    Some(VrmMesh {
        mesh_index: binding.mesh,
        node_index: binding.node,
        skin_index: binding.skin,
        material_index,
        vertices,
        indices,
        base_color,
        shade_color,
        base_uv_transform: meta.uv_transform,
        alpha_mode: meta.alpha_mode,
        mtoon: meta.mtoon,
        base_texture: textures.base,
        shade_texture: textures.shade,
        emissive_texture: textures.emissive,
        matcap_texture: textures.matcap,
        morph_deltas,
    })
}

fn extract_mesh_textures(
    prim: &gltf::Primitive<'_>,
    meta: &ParsedMaterialProps,
    ctx: &ExtractCtx<'_>,
) -> MeshTextures {
    let pbr = prim.material().pbr_metallic_roughness();
    let base = pbr
        .base_color_texture()
        .and_then(|info| ctx.images.get(info.texture().source().index()))
        .and_then(decode_image_to_rgba8);
    let shade = meta
        .shade_tex_index
        .and_then(|idx| decode_tex_by_index(ctx, idx))
        .or_else(|| (!meta.is_mtoon).then(|| base.clone()).flatten());
    let emissive = meta
        .emissive_tex_index
        .and_then(|idx| decode_tex_by_index(ctx, idx));
    let matcap = meta
        .matcap_tex_index
        .and_then(|idx| decode_tex_by_index(ctx, idx));
    MeshTextures {
        base,
        shade,
        emissive,
        matcap,
    }
}

fn decode_tex_by_index(ctx: &ExtractCtx<'_>, tex_idx: usize) -> Option<VrmTexture> {
    let tex = ctx.document.textures().nth(tex_idx)?;
    ctx.images
        .get(tex.source().index())
        .and_then(decode_image_to_rgba8)
}

fn resolve_shade_color(base: [f32; 4], mtoon_rgb: Option<[f32; 3]>) -> [f32; 4] {
    mtoon_rgb.map_or(
        [base[0] * 0.72, base[1] * 0.72, base[2] * 0.78, base[3]],
        |rgb| [rgb[0], rgb[1], rgb[2], base[3]],
    )
}

#[cfg(test)]
mod tests {
    use super::{
        MaterialAlphaMode, ParsedMaterialProps, extract_meshes, render_bucket, resolve_shade_color,
    };

    #[test]
    fn orders_opaque_mask_zwrite_and_blend_buckets() {
        assert!(
            render_bucket(MaterialAlphaMode::Opaque, false)
                < render_bucket(MaterialAlphaMode::Mask { cutoff: 0.5 }, false)
        );
        assert!(
            render_bucket(MaterialAlphaMode::Blend, true)
                < render_bucket(MaterialAlphaMode::Blend, false)
        );
        let fallback = resolve_shade_color([1.0, 0.5, 0.25, 0.8], None);
        assert!((fallback[0] - 0.72).abs() < 1e-5);
        assert!((fallback[1] - 0.36).abs() < 1e-5);
        assert!((fallback[2] - 0.195).abs() < 1e-5);
        assert!((fallback[2] - 0.195).abs() < 1e-5);
        let explicit = resolve_shade_color([1.0, 0.5, 0.25, 0.8], Some([0.2, 0.3, 0.4]));
        assert_eq!(explicit, [0.2, 0.3, 0.4, 0.8]);
    }

    #[test]
    fn resolves_non_mtoon_base_and_explicit_shade_textures() -> Result<(), crate::error::VrmError> {
        let raw = br#"{"asset":{"version":"2.0"},"buffers":[{"byteLength":36}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,1]}],"images":[{"bufferView":0,"mimeType":"image/png"}],"textures":[{"source":0}],"materials":[{"pbrMetallicRoughness":{"baseColorTexture":{"index":0}}}],"meshes":[{"primitives":[{"attributes":{"POSITION":0},"material":0}]}],"nodes":[{"mesh":0}]}"#;
        let doc = gltf::Gltf::from_slice(raw)
            .map_err(|e| crate::error::VrmError::Parse(e.to_string()))?
            .document;
        let buffers = [gltf::buffer::Data(vec![0_u8; 36])];
        let images = [gltf::image::Data {
            pixels: vec![255, 0, 0, 255],
            format: gltf::image::Format::R8G8B8A8,
            width: 1,
            height: 1,
        }];
        let pbr_meshes = extract_meshes(&doc, &buffers, &images, &[ParsedMaterialProps::default()]);
        assert_eq!(
            pbr_meshes[0].base_texture.as_ref().map(|t| t.width),
            Some(1)
        );
        assert_eq!(
            pbr_meshes[0].shade_texture.as_ref().map(|t| t.width),
            Some(1)
        );
        let mtoon_meta = ParsedMaterialProps {
            is_mtoon: true,
            shade_tex_index: Some(0),
            ..ParsedMaterialProps::default()
        };
        let mtoon_meshes = extract_meshes(&doc, &buffers, &images, &[mtoon_meta]);
        assert_eq!(
            mtoon_meshes[0].shade_texture.as_ref().map(|t| t.height),
            Some(1)
        );
        Ok(())
    }
}
