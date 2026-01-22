#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::select::{Either, select};
use embassy_time::{Duration, Timer};
use microbit_bsp::{embassy_nrf::rng::Rng, *};
use rand_core::RngCore;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let board = Microbit::default();

    let mut display = board.display;
    let mut btn_a = board.btn_a;
    let mut btn_b = board.btn_b;

    let mut rng = Rng::new_blocking(board.rng);

    display.set_brightness(display::Brightness::MAX);

    defmt::info!("Application started.");
    loop {
        let random_ms = (rng.next_u32() % 4000) + 1000;

        defmt::info!("Pausing for {} ms", random_ms);

        Timer::after(Duration::from_millis(random_ms as u64)).await;

        defmt::info!("Resumed");

        match select(btn_a.wait_for_low(), btn_b.wait_for_low()).await {
            Either::First(_) => {
                defmt::info!("A pressed");
                display
                    .display(display::fonts::ARROW_LEFT, Duration::from_secs(1))
                    .await;
            }
            Either::Second(_) => {
                defmt::info!("B pressed");
                display
                    .display(display::fonts::ARROW_RIGHT, Duration::from_secs(1))
                    .await;
            }
        }
    }
}
