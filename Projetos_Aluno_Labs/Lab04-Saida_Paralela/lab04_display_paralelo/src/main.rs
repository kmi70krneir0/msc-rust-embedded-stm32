#![no_std]
#![no_main]

use panic_halt as _;
use cortex_m_rt::entry;

use stm32f1xx_hal::{
    pac,
    prelude::*
};

use hd44780_driver::HD44780;

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let cp = cortex_m::Peripherals::take().unwrap();

    // Clock
    let mut rcc = dp.RCC.constrain();

    let mut delay = cp.SYST.delay(&rcc.clocks);
   

    // LCD
    let mut lcd = HD44780::new_4bit( )
        .unwrap();

    lcd.reset(&mut delay).unwrap();
    lcd.clear(&mut delay).unwrap();
    
    // Usar o metodo write_str() para escrever no lcd
    // lcd.write_str("Hello World", &mut delay).unwrap();

    //let texto:&str = "UNIFEI";
    //let invertido: heapless::String<16> = texto.chars().rev().collect();

    //lcd.write_str(texto, &mut delay).unwrap();

    loop {}
}
