// Lab 03 Timer
#![deny(unsafe_code)]
#![no_std]
#![no_main]
#[allow(unused_imports)]

// Declaração do módulo externo
mod systick_timer;
mod timx_timer;

use panic_halt as _;
use cortex_m_rt::entry;
use stm32f1xx_hal::{
    pac,
    prelude::*,
    timer::Timer
};

use embedded_hal::delay::DelayNs;

// Traz a Struct para o escopo
use systick_timer::SysTickTimer;
use timx_timer::TimxTimer;

#[entry]
fn main() -> ! {
    let cp = cortex_m::Peripherals::take().unwrap();
    let dp = pac::Peripherals::take().unwrap(); // a partir da crate de acesso a periféricos(PAC)

    // let mut flash = dp.FLASH.constrain();
    let mut rcc = dp.RCC.constrain();

    // let clocks = rcc.cfgr.freeze(&mut flash.acr);

    let mut gpioa = dp.GPIOA.split(&mut rcc);

    let mut led_d1 = gpioa.pa0.into_push_pull_output(&mut gpioa.crl);

    // Parte 1:
    // Instanciando nossos Timers (Abstração criada no módulo): Systick & TIM2
    //SysTick:
    /* let sysclk = rcc.clocks.sysclk().raw();
    let mut timer_syst = SysTickTimer::new(cp.SYST, sysclk); */
    // Ou em uma linha:
    let mut timer_syst = SysTickTimer::new(cp.SYST, rcc.clocks.sysclk().raw());

    // Parte 2:
    //TIM2:
    // let mut timer_tim2 = TimxTimer::new(dp.TIM2, &mut rcc);

    // Parte 2:
    // Inicializa o TIM2 para gerar um evento na frequência de 2 Hz.
    // Isso significa que o timer irá "estourar" n vezes por segundo.
    // Cada estouro permitirá alternar o estado do LED.
    // timer_tim2.start(5); // Piscar a n Hz

    loop {

        (&mut led_d1).toggle();

        // Parte 1:
        (&mut timer_syst).delay_ms(1000);

        // Parte 2:
        // (&mut timer_tim2).wait();
    }
}