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

    // a) - GPIO
    let mut gpioa = dp.GPIOA.split(&mut rcc);
    let mut gpiob = dp.GPIOB.split(&mut rcc);

    // b) - Pegamos os pinos antes
    let pa15 = gpioa.pa15;
    let pb3  = gpiob.pb3;
    let pb4  = gpiob.pb4;

    // c) - AFIO
    let mut afio = dp.AFIO.constrain(&mut rcc);

    // d) - Desabilita JTAG e libera PA15 - Entrega comentado
    let (pa15, _pb3, _pb4) = afio.mapr.disable_jtag(
        pa15,
        pb3,
        pb4,
    );

    // e) - Agora configuramos como saída
    // CRL (0–7)
    let d5 = gpioa.pa6.into_push_pull_output(&mut gpioa.crl);
    let d6 = gpioa.pa5.into_push_pull_output(&mut gpioa.crl);
    // CRH (8-15)
    let rs = pa15.into_push_pull_output(&mut gpioa.crh);
    let en = gpioa.pa12.into_push_pull_output(&mut gpioa.crh);
    let d4 = gpioa.pa8.into_push_pull_output(&mut gpioa.crh);
    let d7 = gpioa.pa11.into_push_pull_output(&mut gpioa.crh);
    
    // LCD
    let mut lcd = HD44780::new_4bit(rs, en, d4, d5, d6, d7, &mut delay)
        .unwrap();

    lcd.reset(&mut delay).unwrap();
    lcd.clear(&mut delay).unwrap();
    
    // f) Usar o metodo write_str() para escrever no lcd
    // lcd.write_str("Hello World", &mut delay).unwrap();

    let texto:&str = "UNIFEI";
    let invertido: heapless::String<16> = texto.chars().rev().collect();

    lcd.write_str(texto, &mut delay).unwrap();

    loop {}
}
