#![no_main]
#![no_std]

use defmt_rtt as _;
use panic_halt as _;

use cortex_m_rt::entry;
use embedded_hal::digital::InputPin;
use microbit::board::Board;
use microbit::display::nonblocking::{Display, GreyscaleImage};

fn left_arrow() -> GreyscaleImage {
    GreyscaleImage::new(&[
        [0, 0, 7, 0, 0],
        [0, 7, 0, 0, 0],
        [7, 7, 7, 7, 7],
        [0, 7, 0, 0, 0],
        [0, 0, 7, 0, 0],
    ])
}

fn right_arrow() -> GreyscaleImage {
    GreyscaleImage::new(&[
        [0, 0, 7, 0, 0],
        [0, 0, 0, 7, 0],
        [7, 7, 7, 7, 7],
        [0, 0, 0, 7, 0],
        [0, 0, 7, 0, 0],
    ])
}

#[entry]
fn main() -> ! {
    let mut board = Board::take().unwrap();

    let mut display = Display::new(board.TIMER1, board.display_pins);

    loop {
        if board.buttons.button_a.is_low().unwrap() {
            display.show(&left_arrow());
        } else if board.buttons.button_b.is_low().unwrap() {
            display.show(&right_arrow());
        }

        display.handle_display_event();
    }
}
