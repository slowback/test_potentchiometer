#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use esp_hal::clock::CpuClock;
use esp_hal::time::{Duration, Instant};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

extern crate alloc;

esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(_spawner: embassy_executor::Spawner) -> ! {
    // generator version: 1.2.0

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    esp_println::println!("Starting Potentiometer Test...");

    // 1. ตั้งค่า ADC ที่พิน 34
    let mut adc1_config = esp_hal::analog::adc::AdcConfig::new();
    let mut pot_pin =
        adc1_config.enable_pin(peripherals.GPIO34, esp_hal::analog::adc::Attenuation::_11dB);
    let mut adc1 = esp_hal::analog::adc::Adc::new(peripherals.ADC1, adc1_config);

    esp_println::println!("Ready! Please turn the knob...");

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 98768);

    loop {
        let raw_adc: u16 = loop {
            match adc1.read_oneshot(&mut pot_pin) {
                Ok(raw_adc) => break  raw_adc,
                Err(_) => continue,
            }
        };

        let bars = (raw_adc / 100) as usize; // หาร 100 เพื่อย่อสเกลให้วาดกราฟได้
        esp_println::println!("RAW ADC: {:<5} | {}", raw_adc, "█".repeat(bars));


        let delay_start = Instant::now();
        while delay_start.elapsed() < Duration::from_millis(500) {}
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.0.0/examples
}
