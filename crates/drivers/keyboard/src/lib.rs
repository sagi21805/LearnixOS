#![no_std]
#![feature(abi_x86_interrupt)]
#![feature(async_iterator)]
#![feature(const_trait_impl)]
#![feature(const_convert)]
#![feature(const_result_trait_fn)]

use common::enums::{CascadedPicInterruptLine, Port};
use executor::channel::{Channel, Sender};
use sync::once::Once;
use x86::{
    instructions::port::PortExt, interrupt_safe_mutex::InterruptSafeMutex,
    pic8259::PIC,
    structures::interrupt_descriptor_table::InterruptStackFrame,
};

use crate::ps2_keyboard::Keys;

pub mod ps2_keyboard;

/// Sends each scan code to [`Keys`]. Only [`keyboard_handler`] locks it.
static SCAN_CODES: Once<InterruptSafeMutex<Sender<'static, u8>>> =
    Once::uninit();

/// Connects the keyboard interrupt to `channel`, and returns the
/// keyboard's only reader.
pub fn init(channel: &'static mut Channel<u8>) -> Keys<'static> {
    let (sender, scan_codes) = channel.split();
    SCAN_CODES.init(InterruptSafeMutex::new(sender));
    Keys::new(scan_codes)
}

pub extern "x86-interrupt" fn keyboard_handler(
    _stack_frame: InterruptStackFrame,
) {
    // The controller holds its next byte until this read, so it always
    // runs.
    let scan_code = unsafe { Port::KeyboardData.inb() };
    if let Some(sender) = SCAN_CODES.get() {
        sender.lock().send(scan_code);
    }
    PIC.lock()
        .end_of_interrupt(CascadedPicInterruptLine::Keyboard);
}
