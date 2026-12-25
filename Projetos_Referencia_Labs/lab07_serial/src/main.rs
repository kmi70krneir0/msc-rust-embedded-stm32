#![no_std]
#![no_main]

mod systick_timer;

use panic_halt as _;
use cortex_m_rt::entry;
use heapless::String;
use stm32f1xx_hal::{
    pac,
    prelude::*,
    adc::Adc,
    timer::{Channel, Tim3NoRemap},
    serial::{Config, Serial},
    hal::delay::DelayNs
};

use lcd_redpill_unifei::Lcd;

// Para escrita de strings formatadas na interface serial: write!, writeln!
use core::fmt::Write;

use systick_timer::SysTickTimer;


#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let cp = cortex_m::Peripherals::take().unwrap();

    let mut rcc = dp.RCC.constrain();

    //let mut delay = cp.SYST.delay(&rcc.clocks);
    let mut delay = SysTickTimer::new(cp.SYST, rcc.clocks.sysclk().raw());


    let mut adc = Adc::new(dp.ADC1, &mut rcc);

    // GPIO
    let mut gpioa = dp.GPIOA.split(&mut rcc);
    let mut gpiob = dp.GPIOB.split(&mut rcc); // Split GPIOB já pronto!

    let pa15 = gpioa.pa15;
    let pb3  = gpiob.pb3;
    let pb4  = gpiob.pb4;

    let pb0 = gpiob.pb0.into_alternate_push_pull(&mut gpiob.crl);

    let mut afio = dp.AFIO.constrain(&mut rcc);

    // Parte 1: Serial - USART1 - Modo: UART - PA9 (TX1) / PA10 (RX1)
    let tx = gpioa.pa9.into_alternate_push_pull(&mut gpioa.crh);
    let rx = gpioa.pa10;

    // PWM
    let mut pwm = dp.TIM3
        .pwm_hz::<Tim3NoRemap, _, _>(
            pb0,
            &mut afio.mapr,
            1.kHz(),
            &mut rcc,
        );

    // Parte 1: Serial - USART1 - Modo: UART
     let serial = Serial::new(
        dp.USART1,
        (tx, rx),
        Config::default().baudrate(9600.bps()),
        &mut rcc
    );

    // PWM
    pwm.enable(Channel::C3);

    // PWM
    let max = pwm.get_max_duty();
    pwm.set_duty(Channel::C3, max / 2); // 50% - Tocar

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

    let sw_up    = gpiob.pb12.into_pull_up_input(&mut gpiob.crh);
    let sw_down  = gpiob.pb13.into_pull_up_input(&mut gpiob.crh);
    let sw_left  = gpiob.pb14.into_pull_up_input(&mut gpiob.crh);
    let sw_right = gpiob.pb15.into_pull_up_input(&mut gpiob.crh);

    // LCD
    let mut lcd = Lcd::new(rs, en, d4, d5, d6, d7);

    //POTENCIOMETRO
    let mut pot = gpiob.pb1.into_analog(&mut gpiob.crl);

    let mut old_up:bool = false;
    let mut old_down:bool = false;
    let mut old_left:bool = false;
    let mut old_right:bool = false;

    lcd.init(&mut delay);
    lcd.clear(&mut delay);

    //Logotipo Curso
    lcd.write_str("***-UNIFEI", &mut delay);
    //Logo UNIFEI
    lcd.load_custom_logo(&mut delay);
    lcd.write_unifei_logo(13, &mut delay);

    lcd.set_cursor(1, 0, &mut delay);
    lcd.write_str("SW:", &mut delay);

    lcd.set_cursor(1, 5, &mut delay);
    lcd.write_str("AD:", &mut delay);
 
    // SERIAL
    // Fazendo Split (Separando) o periférico serial em duas partes independentes:
    // uma para transmissão (tx) e outra para recepção (rx)
    let (mut tx, mut rx) = serial.split();

    // lcd.clear(&mut delay); // Comando: 0x01

    //Parte 2
    let mut buffer_uart: String<16> = String::new();

    loop {

        let pressionado_up = sw_up.is_low();
        if pressionado_up && !old_up {
            lcd.set_cursor(1, 3, &mut delay);
            lcd.data(b'U', &mut delay);
        }
        old_up = pressionado_up;
        // Botao DOWN:
        let pressionado_down = sw_down.is_low();
        if pressionado_down && !old_down {
            lcd.set_cursor(1, 3, &mut delay);
            lcd.data(b'D', &mut delay);
        }
        old_down = pressionado_down;
        // Botao RIGHT:
        let pressionado_right = sw_right.is_low();
        if pressionado_right && !old_right {
            lcd.set_cursor(1, 3, &mut delay);
            lcd.data(b'R', &mut delay);
        }
        old_right = pressionado_right;
        // Botao LEFT:
        let pressionado_left = sw_left.is_low();
        if pressionado_left && !old_left {
            lcd.set_cursor(1, 3, &mut delay);
            lcd.data(b'L', &mut delay);
        }
        old_left = pressionado_left;

        // Delay de debounce Simples
        delay.delay_ms(20u32);

        let valor: u16 = adc.read(&mut pot).unwrap();

        // let tensao = (valor as f32 * 3.3) / 4095.0;

        let freq = 200 + ((valor as u32 * 2800) / 4095);

        pwm.set_period(freq.Hz());

        let mut buffer:String<16> = heapless::String::<16>::new();
        
	// write!(buffer, "{:4}", valor).ok();
        // write!(buffer, "{:.2}V", tensao).ok();
        write!(buffer, "{:04}Hz", freq).ok(); // Parte 2-Formatador de String (Não aloca memória no heap)

        lcd.set_cursor(1, 8, &mut delay);
        lcd.write_str(&buffer, &mut delay);
        delay.delay_ms(200u32); 

        //Parte 1 - Transimição TX
        writeln!(tx, "{}\r", buffer).ok(); // Já foi feito a formatação da variavel freq
        delay.delay_ms(1000u32);

        //Parte 2
	
        match rx.read() {

        	Ok(byte) => {

            		// Entrada deve ser alfanumerica
            		if byte.is_ascii() {

                		lcd.set_cursor(1, 3, &mut delay);
                		lcd.data(byte, &mut delay);
				
				writeln!(tx, "Recebido: {}\r", byte as char).ok(); // Eco serial (Serial Echo)
            		}
        	}
		
		Err(nb::Error::WouldBlock) => {
               	        // Aguardando!
			// Nenhum byte recebido ainda.
    			// O nb (non-blocking) evita bloqueio: o microcontrolador continua rodando normalmente.
                }

        	Err(_) => {
            		// Em caso de erro tratar aqui!
			writeln!(tx, "Erro na UART!\r").ok();
        	}
    	}
	

    }
}
