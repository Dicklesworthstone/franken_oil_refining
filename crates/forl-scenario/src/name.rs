//! What sets and hazard families are called.

use std::fmt;

macro_rules! name {
    ($($(#[$m:meta])* $name:ident),*) => {$(
        $(#[$m])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// `None` if it is empty or has anything but lower-case letters, digits, `.`, `-` and `_`.
            pub fn parse(text: &str) -> Option<Self> {
                let fits = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-_".contains(&b);
                (!text.is_empty() && text.bytes().all(fits)).then(|| Self(text.to_owned()))
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    )*};
}

name!(
    /// Failures with one cause or one footprint, which are tilted together or not at all.
    HazardFamily,
    /// A set of scenarios. A refusal and a receipt name it.
    SetId
);
