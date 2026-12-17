//! Pure `VRCFaceTracking` v2 (`FT/v2/*` and `v2/*`) OSC parameter decoder.

use rosc::{OscMessage, OscType};
use vstrem_domain::{AppEvent, ArkitBlendshape, UnitFloat, VrcftParam};

const VRCFT_PARAMS: &[(&str, VrcftParam)] = &[
    ("EyeLidLeft", VrcftParam::EyeLidLeft),
    ("EyeLidRight", VrcftParam::EyeLidRight),
    ("EyeClosedLeft", VrcftParam::EyeClosedLeft),
    ("EyeClosedRight", VrcftParam::EyeClosedRight),
    ("EyeWideLeft", VrcftParam::EyeWideLeft),
    ("EyeWideRight", VrcftParam::EyeWideRight),
    ("EyeLeftX", VrcftParam::EyeLeftX),
    ("EyeRightX", VrcftParam::EyeRightX),
    ("EyeY", VrcftParam::EyeY),
    ("EyeLeftY", VrcftParam::EyeLeftY),
    ("EyeRightY", VrcftParam::EyeRightY),
    ("EyeSquintLeft", VrcftParam::EyeSquintLeft),
    ("EyeSquintRight", VrcftParam::EyeSquintRight),
    ("EyeDilation", VrcftParam::EyeDilation),
    ("BrowPinchLeft", VrcftParam::BrowPinchLeft),
    ("BrowPinchRight", VrcftParam::BrowPinchRight),
    ("BrowLowererLeft", VrcftParam::BrowLowererLeft),
    ("BrowLowererRight", VrcftParam::BrowLowererRight),
    ("BrowInnerUpLeft", VrcftParam::BrowInnerUpLeft),
    ("BrowInnerUpRight", VrcftParam::BrowInnerUpRight),
    ("BrowInnerUp", VrcftParam::BrowInnerUpLeft),
    ("BrowOuterUpLeft", VrcftParam::BrowOuterUpLeft),
    ("BrowOuterUpRight", VrcftParam::BrowOuterUpRight),
    ("NoseSneerLeft", VrcftParam::NoseSneerLeft),
    ("NoseSneerRight", VrcftParam::NoseSneerRight),
    ("JawOpen", VrcftParam::JawOpen),
    ("JawX", VrcftParam::JawX),
    ("JawForward", VrcftParam::JawForward),
    ("CheekPuffLeft", VrcftParam::CheekPuffLeft),
    ("CheekPuffRight", VrcftParam::CheekPuffRight),
    ("CheekPuff", VrcftParam::CheekPuffLeft),
    ("CheekSuckLeft", VrcftParam::CheekSuckLeft),
    ("CheekSuckRight", VrcftParam::CheekSuckRight),
    ("CheekSquintLeft", VrcftParam::CheekSquintLeft),
    ("CheekSquintRight", VrcftParam::CheekSquintRight),
    ("MouthClosed", VrcftParam::MouthClosed),
    ("MouthUpperUp", VrcftParam::MouthUpperUp),
    ("MouthLowerDown", VrcftParam::MouthLowerDown),
    ("MouthX", VrcftParam::MouthX),
    ("MouthSmileLeft", VrcftParam::MouthSmileLeft),
    ("MouthSmileRight", VrcftParam::MouthSmileRight),
    ("MouthFrownLeft", VrcftParam::MouthFrownLeft),
    ("MouthFrownRight", VrcftParam::MouthFrownRight),
    ("MouthStretchLeft", VrcftParam::MouthStretchLeft),
    ("MouthStretchRight", VrcftParam::MouthStretchRight),
    ("LipPucker", VrcftParam::LipPucker),
    ("LipFunnel", VrcftParam::LipFunnel),
    ("LipSuckUpper", VrcftParam::LipSuckUpper),
    ("LipSuckLower", VrcftParam::LipSuckLower),
    ("TongueOut", VrcftParam::TongueOut),
    ("TongueX", VrcftParam::TongueX),
    ("TongueY", VrcftParam::TongueY),
    ("TongueRoll", VrcftParam::TongueRoll),
    ("TongueCurlUp", VrcftParam::TongueCurlUp),
];

/// Decodes a `VRCFaceTracking` v2 OSC message under `/avatar/parameters/FT/v2/*` or `/avatar/parameters/v2/*`.
#[must_use]
pub fn decode_vrcft_v2_message(addr: &str, msg: &OscMessage) -> Option<AppEvent> {
    let param_name = addr
        .strip_prefix("/avatar/parameters/FT/v2/")
        .or_else(|| addr.strip_prefix("/avatar/parameters/v2/"))?;
    let raw = match msg.args.first() {
        Some(OscType::Float(v)) if v.is_finite() => *v,
        _ => return None,
    };
    if let Some(param) = parse_vrcft_v2_param(param_name) {
        return Some(AppEvent::SetVrcftParam { param, value: raw });
    }
    let shape = ArkitBlendshape::ALL
        .into_iter()
        .find(|s| format!("{s:?}") == param_name)?;
    Some(AppEvent::SetBlendshape {
        shape,
        weight: UnitFloat::clamped(raw),
    })
}

/// Maps a VRCFT v2 parameter suffix (e.g. `"EyeLidLeft"`, `"JawX"`, `"TongueRoll"`) to [`VrcftParam`].
#[must_use]
pub fn parse_vrcft_v2_param(name: &str) -> Option<VrcftParam> {
    VRCFT_PARAMS
        .iter()
        .find_map(|&(key, param)| (key == name).then_some(param))
}

#[cfg(test)]
mod tests {
    use rosc::{OscMessage, OscType};
    use vstrem_domain::{AppEvent, ArkitBlendshape, VrcftParam};

    use super::decode_vrcft_v2_message;

    #[test]
    fn decodes_both_vrcft_v2_prefixes_and_rejects_nan_or_wrong_type() {
        let lid = OscMessage {
            addr: "/avatar/parameters/FT/v2/EyeLidLeft".to_owned(),
            args: vec![OscType::Float(0.8)],
        };
        assert_eq!(
            decode_vrcft_v2_message(&lid.addr, &lid),
            Some(AppEvent::SetVrcftParam {
                param: VrcftParam::EyeLidLeft,
                value: 0.8,
            })
        );
        let alt = OscMessage {
            addr: "/avatar/parameters/v2/JawX".to_owned(),
            args: vec![OscType::Float(-0.5)],
        };
        assert_eq!(
            decode_vrcft_v2_message(&alt.addr, &alt),
            Some(AppEvent::SetVrcftParam {
                param: VrcftParam::JawX,
                value: -0.5,
            })
        );
        let fallback = OscMessage {
            addr: "/avatar/parameters/FT/v2/MouthDimpleLeft".to_owned(),
            args: vec![OscType::Float(0.4)],
        };
        assert!(matches!(
            decode_vrcft_v2_message(&fallback.addr, &fallback),
            Some(AppEvent::SetBlendshape {
                shape: ArkitBlendshape::MouthDimpleLeft,
                ..
            })
        ));
        let bad_type = OscMessage {
            addr: "/avatar/parameters/FT/v2/JawOpen".to_owned(),
            args: vec![OscType::String("bad".to_owned())],
        };
        assert!(decode_vrcft_v2_message(&bad_type.addr, &bad_type).is_none());
        let bad_nan = OscMessage {
            addr: "/avatar/parameters/FT/v2/JawOpen".to_owned(),
            args: vec![OscType::Float(f32::NAN)],
        };
        assert!(decode_vrcft_v2_message(&bad_nan.addr, &bad_nan).is_none());
    }
}
