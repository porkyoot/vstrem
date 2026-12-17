//! Pure bidirectional OSC (`rosc`) codecs: native `/vstrem/*`, VMC, and `VRChat` FT v2.

mod codec;
mod vmc;
mod vmc_encode;
mod vrcft;

pub use codec::{decode_osc_bytes, decode_osc_message, decode_osc_packet, encode_osc_message};
pub use vmc::{
    DEFAULT_OSC_PORT, decode_osc_packet as decode_vmc_osc_packet, decode_vmc_bytes,
    decode_vmc_message, decode_vmc_packet, decode_vrcft_and_vmc_packet,
};
pub use vmc_encode::{encode_vmc_frame, encode_vmc_frame_bytes};
pub use vrcft::{decode_vrcft_v2_message, parse_vrcft_v2_param};
