// Hello World - Blink para STM32F103C8T6 – Pisca LED integrado PC13

// Diretivas de compilação para segurança e ambiente bare-metal
#![deny(unsafe_code)]  // Proíbe código inseguro, garantindo segurança em tempo de compilação
#![no_std]  // Remove dependência da biblioteca padrão (std), essencial para ambientes bare-metal
// ou sistemas embarcados sem sistema operacional
#![no_main] // Desabilita o ponto de entrada main padrão, permitindo definir o próprio ponto de entrada
#[allow(unused_imports)] // Evita aviso de import não usado da IDE, mas o panic_halt é necessário.
//O panic_halt é registrado automaticamente como panic handler no momento do link, sendo necessário
// para dizer ao compilador/linker o que fazer quando ocorrer um panic!

// Tratamento de panic
//Panic: Obrigatório!
//use panic_halt as _; // Define o panic handler para simplesmente parar a execução em caso de erro
use panic_rtt_target as _; // Define o panic handler para debug com RTT

// Importações essenciais

use cortex_m_rt::entry; // Importa o atributo entry do Cortex-M Runtime para definir o ponto de entrada
use stm32f1xx_hal::{ // Importa a HAL (Hardware Abstraction Layers) específica para STM32F1X
    pac,
    prelude::*
};

// RTT: Inicialização de recursos para envio de mensagens
use rtt_target::{rtt_init_print, rprintln};

#[entry] // Define o ponto de entrada principal
fn main() -> ! { // Retorna ! indicando que é uma função que nunca retorna (loop infinito)

    // Inicializa o canal RTT para mensagem ou ocorrência de panic
    rtt_init_print!();

    rprintln!("Sistema iniciado!!!");
    rprintln!("Demonstracao de RTT na Blue Pill.");
    
    // Obtendo acesso aos periféricos principais do Cortex-M (SYST,NVIC...)
    let cp = cortex_m::Peripherals::take().unwrap();

    // Obtenha acesso aos periféricos específicos do microcontrolador (GPIO,TIMERS,RCC...)
    let dp = pac::Peripherals::take().unwrap(); // a partir da crate de acesso a periféricos(PAC)

    /*Transformando o acesso de periféricos de baixo nível ao RCC(Reset and Clock Control)
    em uma interface segura e de alto nível (API)*/
    let mut rcc = dp.RCC.constrain(); //para configurar o sistema de clocks do microcontrolador.

    // Aquisição e split do periférico GPIOC para acesso individual aos pinos
    let mut gpioc = dp.GPIOC.split(&mut rcc);
    //Parte 2:
    let mut gpioa = dp.GPIOA.split(&mut rcc);

    /* Configuração do pino PC13 como saída push-pull:
    LED PRECISA ser mut porque vamos modificar seu estado com: led.set_high(),led.set_low(), led.toggle()
    - push-pull-output: Modo de saída digital padrão;
    - crl: Registro de configuração para pinos baixo de 0-7.;
    - crh: Registro de configuração para pinos altos de 8-15.*/
    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);
    let mut led_d1 = gpioa.pa0.into_push_pull_output(&mut gpioa.crl);

    /* Cria Timer de segundos baseado no SysTick (SYST) do microcontrolador:
    cp.SYST: referência ao periférico SysTick do Cortex-M.
    &rcc.clocks: informações sobre o clock do sistema, necessário para calcular a frequência do timer. */
    
    let mut delay = cp.SYST.delay(&rcc.clocks);
    let mut contador: i8 = 0;	

    loop {
        led.set_high(); // Logica Inversa
        rprintln!("INFO: LED ligado!");
        delay.delay_ms(5_000_u16); // Usando trait embedded_hal::DelayMs

        led.set_low(); // Logica Inversa
        rprintln!("INFO: LED desligado!");
        delay.delay(3.secs()); // Usando notação de duração: fugit
    
        contador += 1;

        // Simula uma falha após cinco ciclos
        if contador >= 5 {
            rprintln!("ERRO: Falha!");
            // Provoca um Panic intencional
            // panic-rtt-target enviara os detalhes ao canal RTT
            panic!("Falha de demonstracao: contador atingiu o limite");
        }
    }
}
