#![no_std]
#![no_main]

use cortex_m_rt::entry;
use mspm0l2228_hal::{uart::UartWrite, *};
use panic_halt as _;

use sample_process;

unsafe extern "C" {
    fn user_main() -> !;
}

#[entry]
fn main() -> ! {
    unsafe {
        user_main();
    }
}
