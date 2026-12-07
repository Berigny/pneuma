//! Closed lists of names: an enum whose values the profile writes as fixed
//! names, with `ALL` in the contract's order.

/// An enum of named values: `ALL`, the name of each value through the
/// given accessor, and `from_name`. The variants are declared in the order
/// `ALL` lists them, so a value's index in `ALL` is its discriminant.
macro_rules! named {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident by $accessor:ident {
            $( $(#[$vmeta:meta])* $variant:ident = $text:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        $vis enum $name {
            $( $(#[$vmeta])* $variant, )+
        }

        impl $name {
            /// Every value, in the contract's order.
            pub const ALL: [$name; [$(stringify!($variant)),+].len()] = [$($name::$variant),+];

            /// The name the profile writes for this value.
            pub fn $accessor(self) -> &'static str {
                match self {
                    $( $name::$variant => $text, )+
                }
            }

            /// The value a name stands for, if any.
            pub fn from_name(name: &str) -> Option<$name> {
                $name::ALL.into_iter().find(|v| v.$accessor() == name)
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.$accessor())
            }
        }
    };
}

pub(crate) use named;
