#![no_std]
#![no_main]

use cortex_m_rt::entry;
use mspm0l2228_hal::{uart::UartWrite, *};
use panic_halt as _;

#[unsafe(no_mangle)]
pub extern "C" fn user_main() -> ! {
    let peripherals = pac::Peripherals::take().unwrap();
    let iomux_ph = iomux::Iomux::new(peripherals.iomux);
    let dma_ph = dma::Dma::new(peripherals.dma);
    let dma_channels = dma_ph.chans();
    let rx = iomux::PA11;
    let tx = iomux::PA10;
    let uart0_ph = uart::Uart0::new(
        peripherals.uart0,
        &iomux_ph,
        dma_channels.chan2,
        115200,
        rx,
        tx,
    );

    for _ in 0..10 {
        uart0_ph.write_byte(b'A');
    }
    uart0_ph.write_byte(b'E');

    loop {}
}
