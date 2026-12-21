//! Fixed-size `Copy` 52-blendshape array and `u64` availability bitmask.

use core::fmt;

use serde::de::{SeqAccess, Visitor};
use serde::ser::SerializeTuple;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::arkit::ArkitBlendshape;
use super::primitives::UnitFloat;

const BLENDSHAPE_COUNT: usize = 52;

/// Fixed-size `Copy` array of all 52 `ARKit` blendshape weights indexed in O(1) by `ArkitBlendshape as usize`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlendshapeArray([UnitFloat; BLENDSHAPE_COUNT]);

impl BlendshapeArray {
    /// All 52 blendshape weights initialized to `0.0`.
    pub const ZERO: Self = Self([UnitFloat::ZERO; BLENDSHAPE_COUNT]);

    /// Returns the weight for `shape` in O(1).
    #[must_use]
    pub const fn get(self, shape: ArkitBlendshape) -> UnitFloat {
        self.0[shape as usize]
    }

    /// Sets the weight for `shape` in O(1).
    pub const fn set(&mut self, shape: ArkitBlendshape, weight: UnitFloat) {
        self.0[shape as usize] = weight;
    }

    /// Returns the underlying 52-element slice of [`UnitFloat`] weights.
    #[must_use]
    pub const fn as_slice(&self) -> &[UnitFloat; BLENDSHAPE_COUNT] {
        &self.0
    }

    /// Converts all 52 weights into a `[f32; 52]` array.
    #[must_use]
    pub const fn to_f32_array(self) -> [f32; BLENDSHAPE_COUNT] {
        let mut out = [0.0_f32; BLENDSHAPE_COUNT];
        let mut i = 0;
        while i < BLENDSHAPE_COUNT {
            out[i] = self.0[i].get();
            i += 1;
        }
        out
    }

    /// Returns a new array with every blendshape weight multiplied by `gain` and clamped to `[0.0, 1.0]`.
    #[must_use]
    pub fn scaled(self, gain: f32) -> Self {
        let mut out = [UnitFloat::ZERO; BLENDSHAPE_COUNT];
        for (dst, src) in out.iter_mut().zip(self.0) {
            *dst = UnitFloat::clamped(src.get() * gain);
        }
        Self(out)
    }
}

impl Default for BlendshapeArray {
    fn default() -> Self {
        Self::ZERO
    }
}

impl Serialize for BlendshapeArray {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_tuple(BLENDSHAPE_COUNT)?;
        for weight in self.0 {
            seq.serialize_element(&weight)?;
        }
        seq.end()
    }
}

struct BlendshapeArrayVisitor;

impl<'de> Visitor<'de> for BlendshapeArrayVisitor {
    type Value = BlendshapeArray;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a sequence of 52 UnitFloat blendshape weights")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut arr = [UnitFloat::ZERO; BLENDSHAPE_COUNT];
        for (idx, slot) in arr.iter_mut().enumerate() {
            *slot = seq
                .next_element()?
                .ok_or_else(|| serde::de::Error::invalid_length(idx, &self))?;
        }
        if seq.next_element::<UnitFloat>()?.is_some() {
            return Err(serde::de::Error::invalid_length(
                BLENDSHAPE_COUNT + 1,
                &self,
            ));
        }
        Ok(BlendshapeArray(arr))
    }
}

impl<'de> Deserialize<'de> for BlendshapeArray {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_tuple(BLENDSHAPE_COUNT, BlendshapeArrayVisitor)
    }
}

/// 52-bit bitmask of `ARKit` blendshapes supported by the loaded VRM avatar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MorphMask(u64);

impl MorphMask {
    /// Empty bitmask (no `ARKit` morphs available).
    pub const EMPTY: Self = Self(0);
    /// Full 52-bit mask (all `ARKit` morphs available).
    pub const ALL: Self = Self((1_u64 << BLENDSHAPE_COUNT) - 1);

    /// Returns `true` if `shape` is present in this mask.
    #[must_use]
    pub const fn contains(self, shape: ArkitBlendshape) -> bool {
        (self.0 & (1_u64 << (shape as u32))) != 0
    }

    /// Marks `shape` as available in this mask.
    pub const fn insert(&mut self, shape: ArkitBlendshape) {
        self.0 |= 1_u64 << (shape as u32);
    }

    /// Returns the number of available `ARKit` morphs in this mask.
    #[must_use]
    pub const fn count(self) -> u32 {
        (self.0 & Self::ALL.0).count_ones()
    }

    /// Builds a [`MorphMask`] by matching `ARKit` canonical names case-insensitively.
    #[must_use]
    pub fn from_morph_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        let collected: Vec<&str> = names.into_iter().collect();
        let mut mask = Self::EMPTY;
        for shape in ArkitBlendshape::ALL {
            let canonical = shape.as_arkit_name();
            if collected
                .iter()
                .any(|morph| morph.eq_ignore_ascii_case(canonical))
            {
                mask.insert(shape);
            }
        }
        mask
    }
}

impl Default for MorphMask {
    fn default() -> Self {
        Self::ALL
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde::de::value::{Error as DeError, SeqDeserializer};

    use super::{BlendshapeArray, MorphMask};
    use crate::arkit::ArkitBlendshape;
    use crate::primitives::UnitFloat;

    #[test]
    fn array_indexes_in_constant_time_and_deserializes_cleanly() {
        let mut arr = BlendshapeArray::ZERO;
        arr.set(ArkitBlendshape::JawOpen, UnitFloat::clamped(0.65));
        arr.set(ArkitBlendshape::TongueOut, UnitFloat::ONE);
        assert!((arr.get(ArkitBlendshape::JawOpen).get() - 0.65).abs() < f32::EPSILON);
        assert_eq!(arr.get(ArkitBlendshape::TongueOut), UnitFloat::ONE);
        let halved = arr.scaled(0.5);
        assert!((halved.get(ArkitBlendshape::JawOpen).get() - 0.325).abs() < 1e-6);
        assert!((halved.get(ArkitBlendshape::TongueOut).get() - 0.5).abs() < 1e-6);
        let boosted = arr.scaled(2.0);
        assert_eq!(boosted.get(ArkitBlendshape::JawOpen), UnitFloat::ONE);
        assert_eq!(arr.as_slice().len(), 52);
        assert!(
            (arr.to_f32_array()[ArkitBlendshape::JawOpen as usize] - 0.65).abs() < f32::EPSILON
        );

        let ok = BlendshapeArray::deserialize(SeqDeserializer::<_, DeError>::new(
            arr.to_f32_array().into_iter(),
        ));
        assert_eq!(ok, Ok(arr));

        let short: Result<BlendshapeArray, DeError> =
            BlendshapeArray::deserialize(SeqDeserializer::new([0.0_f32; 51].into_iter()));
        assert!(short.is_err_and(|e| e.to_string().contains("52")));

        let long: Result<BlendshapeArray, DeError> =
            BlendshapeArray::deserialize(SeqDeserializer::new([0.0_f32; 53].into_iter()));
        assert!(long.is_err_and(|e| e.to_string().contains("53")));
    }

    #[test]
    fn morph_mask_matches_names_and_counts_bits() {
        let mask = MorphMask::from_morph_names(["eyeBlinkLeft", "MouthSmileRight", "Custom"]);
        assert_eq!(mask.count(), 2);
        assert!(mask.contains(ArkitBlendshape::EyeBlinkLeft));
        assert!(mask.contains(ArkitBlendshape::MouthSmileRight));
        assert!(!mask.contains(ArkitBlendshape::JawOpen));
        assert_eq!(MorphMask::ALL.count(), 52);
        assert_eq!(MorphMask::EMPTY.count(), 0);
    }
}
