use stm32f1xx_hal::{
    pac,
    prelude::*,
    timer::{CounterHz, Timer}
};
use stm32f1xx_hal::rcc::Rcc;

pub struct TimxTimer {
    timer: CounterHz<pac::TIM2>,
}

impl TimxTimer {

    pub fn new(tim2: pac::TIM2, rcc: &mut Rcc) -> Self {

        let timer = Timer::new(tim2, rcc).counter_hz();

        TimxTimer { timer }
    }

    // Define frequência em Hz
    pub fn start(&mut self, freq: u32) {
        self.timer.start(freq.Hz()).unwrap();
    }

    // Espera o evento (polling)
    pub fn wait(&mut self) {
        while self.timer.wait().is_err() {}
    }
}