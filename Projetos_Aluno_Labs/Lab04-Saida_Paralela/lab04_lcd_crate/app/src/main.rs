#![no_std]
#![no_main]

mod systick_timer;

use panic_halt as _;
use cortex_m_rt::entry;

use stm32f1xx_hal::{
    pac,
    prelude::*
};

use embedded_hal::delay::DelayNs;
use systick_timer::SysTickTimer;


#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let cp = cortex_m::Peripherals::take().unwrap();

    // Clock
    let mut rcc = dp.RCC.constrain();

    // let mut delay = cp.SYST.delay(&rcc.clocks);
    let mut delay = SysTickTimer::new(cp.SYST, rcc.clocks.sysclk().raw());

    // GPIO
    let mut gpioa = dp.GPIOA.split(&mut rcc);
    let mut gpiob = dp.GPIOB.split(&mut rcc);

    // Pinos 
    let pa15 = gpioa.pa15;
    let pb3  = gpiob.pb3;
    let pb4  = gpiob.pb4;

    // AFIO
    let mut afio = dp.AFIO.constrain(&mut rcc);

    // Desabilita JTAG e libera PA15
    let (pa15, _pb3, _pb4) = afio.mapr.disable_jtag(
        pa15,
        pb3,
        pb4,
    );

    let rs = pa15.into_push_pull_output(&mut gpioa.crh);
    let en = gpioa.pa12.into_push_pull_output(&mut gpioa.crh);
    let d4 = gpioa.pa8.into_push_pull_output(&mut gpioa.crh);
    let d7 = gpioa.pa11.into_push_pull_output(&mut gpioa.crh);
    let d5 = gpioa.pa6.into_push_pull_output(&mut gpioa.crl);
    let d6 = gpioa.pa5.into_push_pull_output(&mut gpioa.crl);

    // Botoes - Configuração dos pinos como entrada Pull-Up
    let sw_up    = gpiob.pb12.into_pull_up_input(&mut gpiob.crh);
  

    // LCD
    let mut lcd = Lcd::new(rs, en, d4, d5, d6, d7);

    // Botoes - Estado Anterior
    let mut old_up:bool    = false;
    let mut old_down:bool   = false;
    let mut old_left:bool   = false;
    let mut old_right:bool  = false;

    lcd.init(&mut delay);   // Inicializacao LCD
    lcd.clear(&mut delay);  // Limpeza LCD Comando: 0x01

    //Logotipo Curso
    lcd.write_str("***-UNIFEI", &mut delay);
    //Logo UNIFEI
    lcd.load_custom_logo(&mut delay);
    lcd.write_unifei_logo(13, &mut delay);

    // Entenda como escrever no display - Posição cursor
    //lcd.set_cursor(1, 0, &mut delay);
    //lcd.write_str("Rust-STM32", &mut delay);

    // Escreva seu nome!
    //let texto:&str = "Nome";
    //lcd.write_str(texto, &mut delay); 

    // Placeholder para os Botoes 
    lcd.set_cursor(1, 0, &mut delay);
    lcd.write_str("SW:", &mut delay);

    loop {

        // TODO: Botoes
        // Botao UP:
        let pressionado_up = sw_up.is_low();
        if pressionado_up && !old_up {
            lcd.set_cursor(1, 3, &mut delay);
            lcd.data(b'U', &mut delay);
        }
        old_up = pressionado_up;
        

        // Delay de debounce Simples
        delay.delay_ms(20u32);
    }
}
