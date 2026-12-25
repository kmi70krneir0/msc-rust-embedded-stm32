// Teclado - Entrada Digital - Debounce Atraso Fixo e Máquina de Estados

#![deny(unsafe_code)]
#![no_std]
#![no_main]
#![allow(unused_imports)]

use panic_halt as _;
use cortex_m_rt::entry;
use stm32f1xx_hal::{pac, prelude::*};

// TODO: Parte 2 - Declare aqui o tipo enumerado (enum) Estado { Solto, Pressionado } para a Máquina de Estados de Debounce

#[entry]
fn main() -> ! {
    let cp = cortex_m::Peripherals::take().unwrap();
    let dp = pac::Peripherals::take().unwrap();

    let mut rcc = dp.RCC.constrain();

    let mut gpioa = dp.GPIOA.split(&mut rcc); // Para led_d1
    let mut gpiob = dp.GPIOB.split(&mut rcc); // Para sw_1
    let mut gpioc = dp.GPIOC.split(&mut rcc); // Para pc13

    // TODO: Parte 2 - Converta um pino GPIO como entrada
    //Não precisa ser mutável, já que não vamos modificar seu estado.
    

    let mut led_pc13 = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    // TODO: Parte 2 - Acione um dos LEDs da Red Pill
    

    let mut delay = cp.SYST.delay(&rcc.clocks);

    // TODO: Parte 2 - Declare as variáveis de controle (estado_estavel, led_ligado, contador e constante AMOSTRAS_ESTAVEIS)

    loop {
        // TODO: Parte 1 - Acionamento dos LEDs
        
        // TODO: Parte 2 - Implemente o debounce por atraso fixo
        
        // TODO: Parte 2 - Implementar a Máquina de Estados de Debounce por software conforme orientado no guia
    }
}
