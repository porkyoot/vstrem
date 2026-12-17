//! Strongly typed Plane 1 (`Fond`) Fluent i18n key enums and `O(1)` lookup macro.

macro_rules! define_i18n_enum {
    (
        $(#[$enum_meta:meta])*
        pub enum $Name:ident {
            $(
                $(#[$var_meta:meta])*
                $Variant:ident => $ftl_id:literal
            ),+ $(,)?
        }
    ) => {
        $(#[$enum_meta])*
        #[derive(
            Debug,
            Clone,
            Copy,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Hash,
            serde::Serialize,
            serde::Deserialize,
        )]
        pub enum $Name {
            $(
                $(#[$var_meta])*
                $Variant,
            )+
        }

        impl $Name {
            /// Complete static slice of all variants in declaration order (zero allocation).
            pub const ALL: &'static [Self] = &[
                $(Self::$Variant,)+
            ];

            /// Returns the canonical Project Fluent message identifier (`kebab-case`).
            #[must_use]
            pub const fn ftl_id(self) -> &'static str {
                match self {
                    $(Self::$Variant => $ftl_id,)+
                }
            }
        }
    };
}

macro_rules! define_root_i18n_enum {
    (
        flat: [
            $(
                $(#[$flat_meta:meta])*
                $FlatVar:ident => $flat_id:literal
            ),+ $(,)?
        ],
        groups: [
            $(
                $(#[$grp_meta:meta])*
                $GrpVar:ident($GrpType:ident)
            ),+ $(,)?
        ]
    ) => {
        /// Strongly typed Fluent localization key resolved exclusively from `locales/*.ftl`.
        #[derive(
            Debug,
            Clone,
            Copy,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Hash,
            serde::Serialize,
            serde::Deserialize,
        )]
        pub enum I18nKey {
            $(
                $(#[$flat_meta])*
                $FlatVar,
            )+
            $(
                $(#[$grp_meta])*
                $GrpVar($GrpType),
            )+
        }

        const BASE_KEYS: &[I18nKey] = &[$(I18nKey::$FlatVar,)+];

        const TOTAL_KEYS: usize = BASE_KEYS.len() $(+ $GrpType::ALL.len())+;

        const ALL_KEYS: [I18nKey; TOTAL_KEYS] = {
            let mut out = [BASE_KEYS[0]; TOTAL_KEYS];
            let mut pos = 0;
            let mut i = 0;
            while i < BASE_KEYS.len() {
                out[pos] = BASE_KEYS[i];
                pos += 1;
                i += 1;
            }
            $(
                let mut g = 0;
                while g < $GrpType::ALL.len() {
                    out[pos] = I18nKey::$GrpVar($GrpType::ALL[g]);
                    pos += 1;
                    g += 1;
                }
            )+
            out
        };

        impl I18nKey {
            /// Complete static slice of all base and page-specific keys (zero allocation).
            pub const ALL: &'static [Self] = &ALL_KEYS;

            /// Returns the canonical Project Fluent message identifier (`kebab-case`) in `O(1)`.
            #[must_use]
            pub const fn ftl_id(self) -> &'static str {
                match self {
                    $(Self::$FlatVar => $flat_id,)+
                    $(Self::$GrpVar(inner) => inner.ftl_id(),)+
                }
            }
        }
    };
}

mod ambiance;
mod face;
mod pages;
mod props;
mod root;
mod system;

pub use {
    ambiance::AmbianceI18nKey, face::FaceI18nKey, pages::PageI18nKey, props::PropsFxI18nKey,
    root::I18nKey, system::SystemI18nKey,
};
