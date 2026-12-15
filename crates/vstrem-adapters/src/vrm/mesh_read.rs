//! Primitive vertex attribute and `baseColorTexture` readers for glTF 2.0 VRM meshes.

use super::types::{VrmTexture, VrmVertex};

/// Decodes a glTF `R8G8B8A8` or `R8G8B8` image into a tightly packed [`VrmTexture`].
#[must_use]
pub fn decode_image_to_rgba8(img: &gltf::image::Data) -> Option<VrmTexture> {
    let rgba = match img.format {
        gltf::image::Format::R8G8B8A8 => img.pixels.clone(),
        gltf::image::Format::R8G8B8 => {
            let (rgb, _) = img.pixels.as_chunks::<3>();
            let mut out = Vec::with_capacity(rgb.len() * 4);
            for px in rgb {
                out.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
            out
        }
        _ => return None,
    };
    Some(VrmTexture {
        width: img.width,
        height: img.height,
        rgba,
    })
}

/// Reads positions, normals, UVs, joints, and skin weights from a glTF primitive reader.
#[must_use]
pub fn read_primitive_vertices<'a, F>(
    reader: &gltf::mesh::Reader<'a, 'a, F>,
) -> Option<Vec<VrmVertex>>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'a [u8]>,
{
    let positions: Vec<[f32; 3]> = reader.read_positions()?.collect();
    if positions.is_empty() {
        return None;
    }
    let normals: Vec<[f32; 3]> = reader
        .read_normals()
        .map_or_else(|| vec![[0.0, 0.0, 1.0]; positions.len()], Iterator::collect);
    let uvs: Vec<[f32; 2]> = reader.read_tex_coords(0).map_or_else(
        || vec![[0.0, 0.0]; positions.len()],
        |r| r.into_f32().collect(),
    );
    let joints: Vec<[u32; 4]> = reader.read_joints(0).map_or_else(
        || vec![[0, 0, 0, 0]; positions.len()],
        |r| {
            r.into_u16()
                .map(|j| {
                    [
                        u32::from(j[0]),
                        u32::from(j[1]),
                        u32::from(j[2]),
                        u32::from(j[3]),
                    ]
                })
                .collect()
        },
    );
    let weights: Vec<[f32; 4]> = reader.read_weights(0).map_or_else(
        || vec![[0.0, 0.0, 0.0, 0.0]; positions.len()],
        |r| r.into_f32().collect(),
    );
    Some(
        positions
            .into_iter()
            .enumerate()
            .map(|(i, pos)| VrmVertex {
                position: pos,
                normal: normals.get(i).copied().unwrap_or([0.0, 0.0, 1.0]),
                uv: uvs.get(i).copied().unwrap_or([0.0, 0.0]),
                joints: joints.get(i).copied().unwrap_or([0, 0, 0, 0]),
                weights: weights.get(i).copied().unwrap_or([0.0, 0.0, 0.0, 0.0]),
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::decode_image_to_rgba8;

    #[test]
    fn expands_rgb8_image_to_rgba8() {
        let img = gltf::image::Data {
            pixels: vec![10, 20, 30, 40, 50, 60],
            format: gltf::image::Format::R8G8B8,
            width: 2,
            height: 1,
        };
        let tex = decode_image_to_rgba8(&img);
        assert!(tex.is_some());
        if let Some(t) = tex {
            assert_eq!(t.rgba, vec![10, 20, 30, 255, 40, 50, 60, 255]);
        }
    }
}
