//! ONNX Runtime session input/output shape inspection helpers.

use ort::session::Session;

use crate::capture::RgbFrame;
use crate::onnx_format::{ModelIoSummary, ScoreKind, TensorPortMeta};
use crate::preprocess::{CropSpec, SquareCrop, TensorLayout};
use crate::preprocess_bilinear::crop_and_resize_bilinear;

const DEFAULT_MODEL_INPUT_SIZE: u32 = 256;

/// Inspects an initialized ONNX Runtime [`Session`] to extract input/output metadata.
#[must_use]
pub fn inspect_session_io(session: &Session) -> ModelIoSummary {
    let (input_size, input_layout) = detect_input_spec(session);
    let score_kind = session
        .outputs()
        .get(1)
        .map_or(ScoreKind::Logit, |o| ScoreKind::from_output_name(o.name()));
    let inputs = collect_port_meta(session.inputs());
    let outputs = collect_port_meta(session.outputs());
    ModelIoSummary {
        backend: "onnx".to_owned(),
        input_size,
        input_layout,
        score_kind,
        inputs,
        outputs,
    }
}

/// Computes `(input_size, TensorLayout)` from a raw 4D ONNX input tensor shape.
fn detect_input_shape_spec(shape: &[i64]) -> (u32, TensorLayout) {
    if shape.len() == 4 && shape[3] == 3 {
        let side = u32::try_from(shape[1].max(64)).unwrap_or(DEFAULT_MODEL_INPUT_SIZE);
        (side, TensorLayout::Nhwc)
    } else if shape.len() == 4 && shape[1] == 3 {
        let side = u32::try_from(shape[2].max(64)).unwrap_or(192);
        (side, TensorLayout::Nchw)
    } else {
        (DEFAULT_MODEL_INPUT_SIZE, TensorLayout::Nhwc)
    }
}

/// Builds an isotropic bilinear tensor and `[1, C, H, W]` or `[1, H, W, C]` input dimensions.
#[must_use]
pub fn build_onnx_input_tensor(
    frame: &RgbFrame,
    crop: SquareCrop,
    model_io: &ModelIoSummary,
) -> ([usize; 4], Vec<f32>) {
    let tensor_data = crop_and_resize_bilinear(
        &frame.rgb,
        crop,
        CropSpec {
            src_w: frame.width,
            src_h: frame.height,
            roi: None,
            target_size: model_io.input_size,
            layout: model_io.input_layout,
        },
    );
    let side = usize::try_from(model_io.input_size).unwrap_or(256);
    let dims = match model_io.input_layout {
        TensorLayout::Nchw => [1_usize, 3, side, side],
        TensorLayout::Nhwc => [1_usize, side, side, 3],
    };
    (dims, tensor_data)
}

fn detect_input_spec(session: &Session) -> (u32, TensorLayout) {
    session
        .inputs()
        .first()
        .and_then(|input| input.dtype().tensor_shape())
        .map_or((DEFAULT_MODEL_INPUT_SIZE, TensorLayout::Nhwc), |shape| {
            detect_input_shape_spec(shape.as_ref())
        })
}

fn collect_port_meta(ports: &[ort::value::Outlet]) -> Vec<TensorPortMeta> {
    ports
        .iter()
        .map(|port| TensorPortMeta {
            name: port.name().to_owned(),
            dims: port
                .dtype()
                .tensor_shape()
                .map_or_else(Vec::new, |s| s.as_ref().to_vec()),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::detect_input_shape_spec;
    use crate::preprocess::TensorLayout;

    #[test]
    fn detects_nchw_and_nhwc_input_shapes_with_fallback() {
        assert_eq!(
            detect_input_shape_spec(&[1, 256, 256, 3]),
            (256, TensorLayout::Nhwc)
        );
        assert_eq!(
            detect_input_shape_spec(&[1, 3, 192, 192]),
            (192, TensorLayout::Nchw)
        );
        assert_eq!(detect_input_shape_spec(&[1, 10]), (256, TensorLayout::Nhwc));
    }
}
