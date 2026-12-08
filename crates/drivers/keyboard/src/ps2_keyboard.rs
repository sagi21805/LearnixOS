use core::{
    async_iter::AsyncIterator,
    pin::Pin,
    task::{Context, Poll, ready},
};

use bitfields::bitfields;
use common::enums::PS2ScanCode;
use executor::channel::Receiver;

#[bitfields]
pub struct KeyboardFlags {
    pub lshift_pressed: B1,
    pub rshift_pressed: B1,
    pub lctrl_pressed: B1,
    pub superkey_pressed: B1,
    pub capslock_pressed: B1,
}

/// The keyboard's keys, each as the text it types, or as the key itself
/// when it types none.
pub struct Keys<'a> {
    scan_codes: Receiver<'a, u8>,
    modifiers: KeyboardFlags,
}

impl AsyncIterator for Keys<'_> {
    type Item = Result<&'static str, PS2ScanCode>;

    fn poll_next(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        let code = ready!(Pin::new(&mut this.scan_codes).poll_next(cx));
        Poll::Ready(code.map(|code| this.decode(code)))
    }
}

impl<'a> Keys<'a> {
    /// Keys that read `scan_codes`, with no modifier pressed.
    pub(crate) fn new(scan_codes: Receiver<'a, u8>) -> Self {
        Self {
            scan_codes,
            modifiers: KeyboardFlags::new(),
        }
    }

    /// Updates the modifiers that `code` changes, then returns the text
    /// it types.
    fn decode(&mut self, code: u8) -> Result<&'static str, PS2ScanCode> {
        let key = PS2ScanCode::from(code);
        self.update_modifiers(&key);
        self.text(key)
    }

    /// Records a modifier's press or release, and toggles caps lock.
    fn update_modifiers(&mut self, key: &PS2ScanCode) {
        match key {
            PS2ScanCode::LeftShift => {
                self.modifiers.set_lshift_pressed(true);
            }
            PS2ScanCode::ReleasedLeftShift => {
                self.modifiers.set_lshift_pressed(false)
            }
            PS2ScanCode::RightShift => {
                self.modifiers.set_rshift_pressed(true)
            }
            PS2ScanCode::ReleasedRightShift => {
                self.modifiers.set_rshift_pressed(false)
            }
            PS2ScanCode::LeftCtrl => {
                self.modifiers.set_lctrl_pressed(true)
            }
            PS2ScanCode::ReleasedLeftCtrl => {
                self.modifiers.set_lctrl_pressed(false)
            }
            PS2ScanCode::SuperKey => {
                self.modifiers.set_superkey_pressed(true)
            }
            PS2ScanCode::ReleasedSuperKey => {
                self.modifiers.set_superkey_pressed(false)
            }
            PS2ScanCode::CapsLock => {
                self.modifiers.set_capslock_pressed(
                    self.modifiers.is_capslock_pressed() ^ true,
                );
            }
            _ => {}
        }
    }

    /// The text `key` types under the current modifiers, or `key` when
    /// it types none.
    ///
    /// TODO change in the future to just return the
    /// relevant ascii code and not a long str
    fn text(&self, key: PS2ScanCode) -> Result<&'static str, PS2ScanCode> {
        let str = if self.modifiers.is_lshift_pressed()
            || self.modifiers.is_rshift_pressed()
            || self.modifiers.is_capslock_pressed()
        {
            key.to_str_shifted()
        } else {
            key.to_str()
        };
        if str.is_empty() { Err(key) } else { Ok(str) }
    }
}
