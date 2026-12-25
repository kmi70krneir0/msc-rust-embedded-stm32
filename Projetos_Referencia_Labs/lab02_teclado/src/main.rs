//! Teclado - Saida Digital - Debounce Atraso Fixo

#![deny(unsafe_code)]
#![no_std]
#![no_main]
#![allow(unused_imports)]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f1xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    let cp = cortex_m::Peripherals::take().unwrap();
    let dp = pac::Peripherals::take().unwrap();

    let mut rcc = dp.RCC.constrain();

    let mut gpioa = dp.GPIOA.split(&mut rcc); // Para led_d1
    let mut gpiob = dp.GPIOB.split(&mut rcc); // Para sw_1
    let mut gpioc = dp.GPIOC.split(&mut rcc); // Para pc13

    // a)
    //Não precisa ser mutável, já que não vamos modificar seu estado.
    let sw_1 = gpiob.pb10.into_pull_up_input(&mut gpiob.crh);

    let mut led_pc13 = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    // b)
    let mut led_d1 = gpioa.pa0.into_push_pull_output(&mut gpioa.crl);

    let mut delay = cp.SYST.delay(&rcc.clocks);

    loop {
        /// Parte 1:
        if sw_1.is_low() {
            led_pc13.set_low(); //a) Ligar led pc13
        // led_d1.set_high();  //b) Ligar led D1
        } else {
            led_pc13.set_high(); //a) Desligar led pc13
            // led_d1.set_low(); //b) ligar led D1
        }

	// Apresentacao metodo .toggle() (Crate stm32f1xx-hal)
        /*
	if sw_1.is_low() {
               led_d1.toggle(); //Alternar estado do Led.
        }
	*/
        /// Debounce por Atraso Fixo
        if sw_1.is_low() {
            // Aguarda o tempo necessário para o bounce desaparecer.
            delay.delay_ms(20_u16);

            // Verifica novamente o estado da chave.
            if sw_1.is_low() {
                led_d1.toggle();

                // Aguarda o botão ser liberado para evitar múltiplos acionamentos.
                while sw_1.is_low() {}
            }
        }
    }
}
