#![no_main]
#![no_std]

use defmt_rtt as _;
use panic_halt as _;

use cortex_m_rt::entry;
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::InputPin;
use microbit::board::Board;
use microbit::display::nonblocking::{Display, GreyscaleImage};
use microbit::hal::Delay;
use microbit::hal::rng::Rng;

#[derive(PartialEq, defmt::Format)]
enum CTA {
    A,
    B,
}

const LEFT_ARROW: GreyscaleImage = GreyscaleImage::new(&[
    [0, 0, 7, 0, 0],
    [0, 7, 0, 0, 0],
    [7, 7, 7, 7, 7],
    [0, 7, 0, 0, 0],
    [0, 0, 7, 0, 0],
]);

const RIGHT_ARROW: GreyscaleImage = GreyscaleImage::new(&[
    [0, 0, 7, 0, 0],
    [0, 0, 0, 7, 0],
    [7, 7, 7, 7, 7],
    [0, 0, 0, 7, 0],
    [0, 0, 7, 0, 0],
]);

#[entry]
fn main() -> ! {
    defmt::info!("Begin program");

    let mut board = Board::take().unwrap();

    let mut display = Display::new(board.TIMER1, board.display_pins);
    let mut rng = Rng::new(board.RNG);
    let mut delay = Delay::new(board.SYST);

    loop {
        delay.delay_ms(rng.random_u32() % 4000 + 1000);
        defmt::info!("Begin new loop");

        let cta = match rng.random_u32() % 2 {
            0 => {
                defmt::info!("CTA for A");
                display.show(&LEFT_ARROW);
                CTA::A
            }
            1 => {
                defmt::info!("CTA for B");
                display.show(&RIGHT_ARROW);
                CTA::B
            }
            _ => {
                // unreachable: the maths has failed somehow
                unreachable!()
            }
        };

        loop {
            display.handle_display_event();

            let pressed = match (
                board.buttons.button_a.is_low().unwrap(),
                board.buttons.button_b.is_low().unwrap(),
            ) {
                (true, false) => CTA::A,
                (false, true) => CTA::B,
                _ => {
                    // wait until you press
                    continue;
                }
            };

            if pressed == cta {
                defmt::info!("Press was correct: {}", pressed);
                break;
            } else {
                defmt::info!("Press was incorrect");
                break;
            }
        }
    }
}
