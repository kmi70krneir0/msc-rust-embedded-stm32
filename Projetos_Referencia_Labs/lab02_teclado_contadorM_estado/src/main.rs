//Teclado - Saida Digital - Debounde: Maquina de Estados

#![deny(unsafe_code)]
#![no_std]
#![no_main]
#![allow(unused_imports)]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f1xx_hal::{pac, prelude::*, timer::Timer};

// Parte 2:
#[derive(Clone, Copy, PartialEq)]
enum Estado {
    Solto,
    Pressionado,
}

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();

    let mut rcc = dp.RCC.constrain();

    let mut gpioa = dp.GPIOA.split(&mut rcc); // Para led_d1
    let mut gpiob = dp.GPIOB.split(&mut rcc); // Para sw_1

    //Não precisa ser mutável, já que não vamos modificar seu estado.
    let sw_1 = gpiob.pb10.into_pull_up_input(&mut gpiob.crh);
    let mut led_d1 = gpioa.pa0.into_push_pull_output(&mut gpioa.crl);

    // Parte 2:
    let mut estado_estavel: Estado = Estado::Solto;
    let mut led_ligado = false;
    let mut contador: u8 = 0;
    const AMOSTRAS_ESTAVEIS: u8 = 100;

    loop {
        // Parte 2: Debounce
        // Leitura instantânea do botão
        let botao: Estado = if sw_1.is_low() {
            Estado::Pressionado
        } else {
            Estado::Solto
        };

        match botao {
            Estado::Pressionado => {
                if contador < AMOSTRAS_ESTAVEIS {
                    contador += 1;
                } else if estado_estavel == Estado::Solto {
                    estado_estavel = Estado::Pressionado;
                    // O Toggle vai acontecer somente na transição confirmada
                    led_ligado = !led_ligado;
                    if led_ligado {
                        led_d1.set_high();
                    } else {
                        led_d1.set_low();
                    }
                }
            }
            Estado::Solto => {
                if contador > 0 {
                    contador -= 1;
                } else {
                    estado_estavel = Estado::Solto;
                }
            }
        }
    }
}
