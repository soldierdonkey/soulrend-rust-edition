//! The keys the game uses. A screen's file names them, so they are here, and
//! where each one is on the keyboard is in `game`.

use serde::Deserialize;

/// Makes `Key` and `Key::ALL` from one list.
macro_rules! keys {
    ($($key:ident,)*) => {
        /// A key the game uses, named by its place on a US keyboard.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
        pub enum Key {
            $($key,)*
        }
        impl Key {
            pub const ALL: &[Self] = &[$(Self::$key,)*];
        }
    };
}
keys! {
    W,
    A,
    S,
    D,
    R,
    E,
    Space,
    Escape,
    Comma,
    Period,
    ShiftLeft,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
}
