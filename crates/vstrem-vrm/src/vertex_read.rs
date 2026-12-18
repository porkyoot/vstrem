//! Primitive vertex attribute and glTF image-to-RGBA8 decoders.

use super::types::{VrmTexture, VrmVertex};

/// Decodes any supported glTF image format (`R8`, `R8G8`, `R8G8B8`, `R8G8B8A8`, `R16*`) into `RGBA8`.
#[must_use]
pub fn decode_image_to_rgba8(img: &gltf::image::Data) -> Option<VrmTexture> {
    let rgba = match img.format {
        gltf::image::Format::R8G8B8A8 => img.pixels.clone(),
        gltf::image::Format::R8G8B8 => expand_chunks(&img.pixels, 3, |p| [p[0], p[1], p[2], 255]),
        gltf::image::Format::R8G8 => expand_chunks(&img.pixels, 2, |p| [p[0], p[0], p[0], p[1]]),
        gltf::image::Format::R8 => expand_chunks(&img.pixels, 1, |p| [p[0], p[0], p[0], 255]),
        gltf::image::Format::R16G16B16A16 => {
            expand_chunks(&img.pixels, 8, |p| [p[1], p[3], p[5], p[7]])
        }
        gltf::image::Format::R16G16B16 => {
            expand_chunks(&img.pixels, 6, |p| [p[1], p[3], p[5], 255])
        }
        _ => return None,
    };
    Some(VrmTexture {
        width: img.width,
        height: img.height,
        rgba,
    })
}

fn expand_chunks(src: &[u8], stride: usize, map: fn(&[u8]) -> [u8; 4]) -> Vec<u8> {
    let mut out = Vec::with_capacity((src.len() / stride) * 4);
    for chunk in src.chunks_exact(stride) {
        out.extend_from_slice(&map(chunk));
    }
    out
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
    use gltf::image::{Data, Format};

    use super::decode_image_to_rgba8;

    #[test]
    fn expands_8bit_images_to_rgba8() {
        let rgb8 = Data {
            pixels: vec![10, 20, 30, 40, 50, 60],
            format: Format::R8G8B8,
            width: 2,
            height: 1,
        };
        assert_eq!(
            decode_image_to_rgba8(&rgb8).map(|t| t.rgba),
            Some(vec![10, 20, 30, 255, 40, 50, 60, 255])
        );
        let r8 = Data {
            pixels: vec![77],
            format: Format::R8,
            width: 1,
            height: 1,
        };
        assert_eq!(
            decode_image_to_rgba8(&r8).map(|t| t.rgba),
            Some(vec![77, 77, 77, 255])
        );
        let r8g8 = Data {
            pixels: vec![12, 200],
            format: Format::R8G8,
            width: 1,
            height: 1,
        };
        assert_eq!(
            decode_image_to_rgba8(&r8g8).map(|t| t.rgba),
            Some(vec![12, 12, 12, 200])
        );
    }

    #[test]
    fn expands_16bit_images_to_rgba8() {
        let rgb16 = Data {
            pixels: vec![0, 11, 0, 22, 0, 33],
            format: Format::R16G16B16,
            width: 1,
            height: 1,
        };
        assert_eq!(
            decode_image_to_rgba8(&rgb16).map(|t| t.rgba),
            Some(vec![11, 22, 33, 255])
        );
        let sixteen_rgba = Data {
            pixels: vec![0, 1, 0, 2, 0, 3, 0, 4],
            format: Format::R16G16B16A16,
            width: 1,
            height: 1,
        };
        assert_eq!(
            decode_image_to_rgba8(&sixteen_rgba).map(|t| t.rgba),
            Some(vec![1, 2, 3, 4])
        );
    }
}
