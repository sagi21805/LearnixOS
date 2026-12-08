use alloc::boxed::Box;

use common::enums::PS2ScanCode;
use executor::{ForEach, Handle, channel::Channel};
use keyboard::ps2_keyboard::Keys;
use libk::{okprintln, print};
use vga_display::SCREEN;

/// The console task, which hands each key to [`Console`].
pub type ConsoleTask = ForEach<Keys<'static>, Console>;

/// Connects the keyboard and returns the console task that reads it.
pub fn init() -> ConsoleTask {
    let buffer: Box<[u8]> = Box::new([0u8; 4096]);
    let buffer_address = buffer.as_ptr();
    let channel = Box::leak(Box::new(Channel::new(buffer)));
    okprintln!("Initialized Keyboard at {:p}", buffer_address);
    ForEach::new(keyboard::init(channel), Console)
}

/// Prints what the user types and scrolls on the arrow keys.
///
/// Up and down scroll one line, left and right scroll 24.
pub struct Console;

impl Handle<Result<&'static str, PS2ScanCode>> for Console {
    fn handle(&mut self, key: Result<&'static str, PS2ScanCode>) {
        match key {
            Ok(text) => print!("{}", text),
            Err(PS2ScanCode::UpArrow) => SCREEN.lock().scroll_view_up(1),
            Err(PS2ScanCode::DownArrow) => {
                SCREEN.lock().scroll_view_down(1)
            }
            Err(PS2ScanCode::LeftArrow) => {
                SCREEN.lock().scroll_view_up(24)
            }
            Err(PS2ScanCode::RightArrow) => {
                SCREEN.lock().scroll_view_down(24)
            }
            Err(_) => {}
        }
    }
}
