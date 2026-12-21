use cortex_m::peripheral::SYST;
use cortex_m::peripheral::syst::SystClkSource;
use embedded_hal::delay::DelayNs;


pub struct SysTickTimer {
    syst: SYST,
    clock_hz: u32,
}

impl SysTickTimer {

    pub fn new(mut syst: SYST, clock_hz:u32) -> Self {
        syst.set_clock_source(SystClkSource::Core);

        SysTickTimer { syst, clock_hz }
    }
    // Tratar Overflow
    fn delay_ticks(&mut self, ticks: u32) {
        // SysTick é 24 bits (máx: 16_777_215)
        let mut remaining = ticks;

        if ticks == 0 {
            return;
        }

        while remaining > 0 {
            let current = remaining.min(0x00FF_FFFF);

            self.syst.set_reload(current - 1);
            self.syst.clear_current();
            self.syst.enable_counter();

            while !self.syst.has_wrapped() {}

            self.syst.disable_counter();

            remaining -= current;
        }
    }
}

impl DelayNs for SysTickTimer {
    fn delay_ns(&mut self, ns: u32) {
        let ticks = ((self.clock_hz as u64 * ns as u64)
            / 1_000_000_000) as u32;

        if ticks > 0 {
            self.delay_ticks(ticks);
        }
    }

    fn delay_us(&mut self, us: u32) {
        let ticks = ((self.clock_hz as u64 * us as u64)
            / 1_000_000) as u32;

        if ticks > 0 {
            self.delay_ticks(ticks);
        }
    }

    fn delay_ms(&mut self, ms: u32) {
        let ticks = ((self.clock_hz as u64 * ms as u64)
            / 1_000) as u32;

        if ticks > 0 {
            self.delay_ticks(ticks);
        }
    }
}

