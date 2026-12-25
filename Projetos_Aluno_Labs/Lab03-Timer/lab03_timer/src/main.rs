// Lab 03 - Timer
#![deny(unsafe_code)]
#![no_std]
#![no_main]
#[allow(unused_imports)]

// Declaração dos Módulo Externos
// TODO: Parte 1 - Declarar o módulo Systick

// TODO: Parte 2 - Declarar o módulo timx_timer


use panic_halt as _;
use cortex_m_rt::entry;
use stm32f1xx_hal::{
    pac,
    prelude::*,
    timer::Timer
};

use embedded_hal::delay::DelayNs;

// TODO: Parte 1 - Trazer Systick para o escopo

// TODO: Parte 2 - Trazer TimxTimer para o escopo


#[entry]
fn main() -> ! {
    let cp = cortex_m::Peripherals::take().unwrap();
    let dp = pac::Peripherals::take().unwrap(); // a partir da crate de acesso a periféricos(PAC)

    // let mut flash = dp.FLASH.constrain();
    let mut rcc = dp.RCC.constrain();

    // let clocks = rcc.cfgr.freeze(&mut flash.acr);

    let mut gpioa = dp.GPIOA.split(&mut rcc);

    let mut led_d1 = gpioa.pa0.into_push_pull_output(&mut gpioa.crl);

    // Instanciando nossos Timers (Abstração criada no módulo): Systick & TIM2
    // TODO: Parte 1 - Instanciar e inicializar o Systick utilizando a struct Systick conforme o guia

    // TODO: Parte 2 - Instanciar e inicializar o TIM2 utilizando a struct TimxTimer conforme o guia

    loop {

        (&mut led_d1).toggle();

        // TODO: Parte 1 - Gere atraso com delay_ms()

        // TODO: Parte 2 - Substituir o SysTick pelo método wait() ou delay_ms() do TIM2
    }
}
