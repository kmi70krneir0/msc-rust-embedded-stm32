// #![deny(unsafe_code)]
// #![deny(warnings)]
#![no_main]
#![no_std]
#[allow(unused_imports)]

use panic_halt as _;

use rtic::app;
use rtic_monotonics::systick::prelude::*;
use stm32f1xx_hal::rcc::Config as RccConfig; // Renomeando import Config, para evitar redundancia 
use stm32f1xx_hal::{
    adc::Adc,
    pac,
    prelude::*,
    serial::{Config as SeriaConfig, Serial}, // Renomeando import Config, para evitar redundancia 
    timer::{Channel, Tim3NoRemap},
  
};
use stm32f1xx_hal::timer::PwmHz;
use heapless::String;
use core::fmt::Write;
use lcd_redpill_unifei::Lcd;
use stm32f1xx_hal::timer::CounterHz;
use embedded_hal::delay::DelayNs;

systick_monotonic!(Mono, 1000);

pub struct Tim2Delay {
    timer: CounterHz<pac::TIM2>,
}
impl DelayNs for Tim2Delay {
    fn delay_ns(&mut self, ns: u32) {
        self.delay_us((ns / 1000).max(1));
    }

    fn delay_us(&mut self, us: u32) {
       self.timer.start(us.Hz()).unwrap();
       while self.timer.wait().is_err() {}
    }

    fn delay_ms(&mut self, ms: u32) {
        for _ in 0..ms {
            self.delay_us(1000);
        }
    }
}
#[app(device = stm32f1xx_hal::pac, peripherals = true, dispatchers = [SPI1])]
mod app {
    use stm32f1xx_hal::{gpio::{ExtiPin}, timer::{Ch}};
    use stm32f1xx_hal::gpio::Edge;
    use stm32f1xx_hal::gpio::Alternate;
    use stm32f1xx_hal::gpio::PushPull;
    use super::*;

    #[shared]
    struct Shared {
        /*
        lcd: Lcd<
            stm32f1xx_hal::gpio::gpioa::PA15<stm32f1xx_hal::gpio::Output>,
            stm32f1xx_hal::gpio::gpioa::PA12<stm32f1xx_hal::gpio::Output>,
            stm32f1xx_hal::gpio::gpioa::PA8<stm32f1xx_hal::gpio::Output>,
            stm32f1xx_hal::gpio::gpioa::PA6<stm32f1xx_hal::gpio::Output>,
            stm32f1xx_hal::gpio::gpioa::PA5<stm32f1xx_hal::gpio::Output>,
            stm32f1xx_hal::gpio::gpioa::PA11<stm32f1xx_hal::gpio::Output>,
        >,
        */
        //tx: stm32f1xx_hal::serial::Tx<pac::USART1>,
        //delay: Tim2Delay,

    }

    #[local]
    struct Local {
        //sw_up: stm32f1xx_hal::gpio::gpiob::PB12<stm32f1xx_hal::gpio::Input<stm32f1xx_hal::gpio::PullUp>>,
        //sw_down: stm32f1xx_hal::gpio::gpiob::PB13<stm32f1xx_hal::gpio::Input<stm32f1xx_hal::gpio::PullUp>>,
        //sw_left: stm32f1xx_hal::gpio::gpiob::PB14<stm32f1xx_hal::gpio::Input<stm32f1xx_hal::gpio::PullUp>>,
        //sw_right: stm32f1xx_hal::gpio::gpiob::PB15<stm32f1xx_hal::gpio::Input<stm32f1xx_hal::gpio::PullUp>>,
        //adc: Adc<pac::ADC1>,
        //pot: stm32f1xx_hal::gpio::gpiob::PB1<stm32f1xx_hal::gpio::Analog>,
        //rx: stm32f1xx_hal::serial::Rx<pac::USART1>,
        //pwm: PwmHz<pac::TIM3, Tim3NoRemap, Ch<2>, stm32f1xx_hal::gpio::gpiob::PB0<Alternate<PushPull>>>

    }

    #[init]
    fn init(mut cx: init::Context) -> (Shared, Local) {
        let mut dp = cx.device;  
        let cp = cx.core; 
        // Setup clocks
        let mut flash = dp.FLASH.constrain();
        let mut rcc = dp.RCC.freeze(
            RccConfig::hse(8.MHz())
                .sysclk(64.MHz())
                .hclk(64.MHz())
                .pclk1(16.MHz())
                .pclk2(64.MHz()),
            &mut flash.acr,
        );
        

        Mono::start(cp.SYST, 36_000_000);
        
        // -------- DELAY TIMER (TIM2) --------
        let mut tim2 = dp.TIM2.counter_hz(&mut rcc);
        tim2.start(1.MHz()).unwrap(); // frequência fixa
        let mut delay = Tim2Delay { timer: tim2 };

        let mut gpioa = dp.GPIOA.split(&mut rcc);
        let mut gpiob = dp.GPIOB.split(&mut rcc);
        let mut afio = dp.AFIO.constrain(&mut rcc);

        // -------- LCD --------
        /*
        let (pa15, _, _) = afio.mapr.disable_jtag(
            gpioa.pa15,
            gpiob.pb3,
            gpiob.pb4,
        );
        let rs = pa15.into_push_pull_output(&mut gpioa.crh);
        let en = gpioa.pa12.into_push_pull_output(&mut gpioa.crh);
        let d4 = gpioa.pa8.into_push_pull_output(&mut gpioa.crh);
        let d5 = gpioa.pa6.into_push_pull_output(&mut gpioa.crl);
        let d6 = gpioa.pa5.into_push_pull_output(&mut gpioa.crl);
        let d7 = gpioa.pa11.into_push_pull_output(&mut gpioa.crh);
        let mut lcd = Lcd::new(rs, en, d4, d5, d6, d7);
        */
        lcd.init(&mut delay);

        //Logotipo Curso
        lcd.write_str("***-UNIFEI", &mut delay);
        //Logo UNIFEI
        lcd.load_custom_logo(&mut delay);
        lcd.write_unifei_logo(13, &mut delay);

        lcd.set_cursor(1, 0, &mut delay);
        lcd.write_str("SW:", &mut delay);

        lcd.set_cursor(1, 4, &mut delay);
        lcd.write_str("AD:", &mut delay);

        // -------- UART --------
        let tx_pin = gpioa.pa9.into_alternate_push_pull(&mut gpioa.crh);
        let rx_pin = gpioa.pa10;
        let serial = Serial::new(
            dp.USART1,
            (tx_pin, rx_pin),
            SeriaConfig::default().baudrate(9600.bps()),
            &mut rcc
        );
         let (tx, rx) = serial.split();

        // -------- PWM --------
        /*
        let pb0 = gpiob.pb0.into_alternate_push_pull(&mut gpiob.crl);
        //
        let mut pwm = dp.TIM3.pwm_hz(
            pb0,
            &mut afio.mapr,
            1.kHz(),
            &mut rcc,
        );
        */
        //pwm.enable(Channel::C3);
        
        //let max = pwm.get_max_duty();
        
        //pwm.set_duty(Channel::C3, max / 2);

         // -------- ADC --------
        //let adc = Adc::new(dp.ADC1, &mut rcc);
        //let pot = gpiob.pb1.into_analog(&mut gpiob.crl);

        // -------- BOTÕES --------
        /*
        let mut sw_up = gpiob.pb12.into_pull_up_input(&mut gpiob.crh);
        let mut sw_down = gpiob.pb13.into_pull_up_input(&mut gpiob.crh);
        let mut sw_left = gpiob.pb14.into_pull_up_input(&mut gpiob.crh);
        let mut sw_right = gpiob.pb15.into_pull_up_input(&mut gpiob.crh);
        */
        // Configura EXTI 
        /*
        sw_up.make_interrupt_source(&mut afio);
        sw_up.enable_interrupt(&mut dp.EXTI);
        sw_up.trigger_on_edge(&mut dp.EXTI, Edge::Rising);

        sw_down.make_interrupt_source(&mut afio);
        sw_down.enable_interrupt(&mut dp.EXTI);
        sw_down.trigger_on_edge(&mut dp.EXTI, Edge::Rising);

        sw_left.make_interrupt_source(&mut afio);
        sw_left.enable_interrupt(&mut dp.EXTI);
        sw_left.trigger_on_edge(&mut dp.EXTI, Edge::Rising);

        sw_right.make_interrupt_source(&mut afio);
        sw_right.enable_interrupt(&mut dp.EXTI);
        sw_right.trigger_on_edge(&mut dp.EXTI, Edge::Rising);
        */

        periodic::spawn().ok();

        (Shared { lcd, delay, tx}, 
            
        Local { 
            //adc,
            //pot,
            //pwm,
            //rx,
            //sw_up,
            //sw_down,
            //sw_left,
            //sw_right         
        })
         
    }

    // =====================================
    // TASK PERIÓDICA (ADC + PWM + LCD + TX)
    // =====================================
    #[task(shared=[lcd, delay, tx], local=[adc, pot, pwm], priority=1)]
    async fn periodic(mut cx: periodic::Context) {

        loop {

            let valor: u16 = cx.local.adc.read(cx.local.pot).unwrap();
            let freq = 200 + ((valor as u32 * 2800) / 4095);

            //cx.local.pwm.set_period(freq.Hz());

            let mut buffer: String<16> = String::new();
            write!(buffer, "{:04}Hz", freq).ok();
            /*
            (&mut cx.shared.lcd, &mut cx.shared.delay).lock(|lcd, delay| {
                lcd.set_cursor(1, 7, delay);
                lcd.write_str(&buffer, delay);
            });
            */
            /*
            cx.shared.tx.lock(|tx| {
                writeln!(tx, "{}\r", buffer).ok();
            });
            */
            //Mono::delay(50.millis()).await;
        }
    }

    // ==============================
    // EXTI (BOTÕES)
    // ==============================
    #[task(binds = EXTI15_10, shared=[lcd, delay], local=[sw_up, sw_down, sw_left, sw_right])]
    fn buttons(cx: buttons::Context) {
        /*
        (cx.shared.lcd, cx.shared.delay).lock(|lcd, delay| {

            if cx.local.sw_up.check_interrupt() {
                cx.local.sw_up.clear_interrupt_pending_bit();
                lcd.set_cursor(1, 3, delay);
                lcd.data(b'U', delay);
            }

            if cx.local.sw_down.check_interrupt() {
                cx.local.sw_down.clear_interrupt_pending_bit();
                lcd.set_cursor(1, 3, delay);
                lcd.data(b'D', delay);
            }

            if cx.local.sw_left.check_interrupt() {
                cx.local.sw_left.clear_interrupt_pending_bit();
                lcd.set_cursor(1, 3, delay);
                lcd.data(b'L', delay);
            }

            if cx.local.sw_right.check_interrupt() {
                cx.local.sw_right.clear_interrupt_pending_bit();
                lcd.set_cursor(1, 3, delay);
                lcd.data(b'R', delay);
            }

        }); */
    }

    // ==============================
    // USART RX
    // ==============================
    #[task(binds=USART1, shared=[lcd,delay, tx], local=[rx], priority=2)]
    fn usart1(mut cx: usart1::Context) {
        /*
        if let Ok(byte) = cx.local.rx.read() {

            if byte.is_ascii() {

                (cx.shared.lcd, cx.shared.delay).lock(|lcd, delay| {
                    lcd.set_cursor(1, 3, delay);
                    lcd.data(byte, delay);
                });

                cx.shared.tx.lock(|tx| {
                    writeln!(tx, "Recebido: {}\r", byte as char).ok();
                });
            }
        }
    } */

}
