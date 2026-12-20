use core::cell::Cell;
use defmt::println;
use embassy_stm32::Peri;
use embassy_stm32::adc::{Adc, SampleTime};
use embassy_stm32::peripherals::{ADC1, PA0, PA1, PB0};
use embassy_sync::blocking_mutex::{Mutex, raw::ThreadModeRawMutex};
use embassy_time::{Duration, Ticker};

// Brake checking
const BRAKE_THRESH: u8 = 10;

// APPS checking
const APPS_DIFF_THRESH: u8 = 150;

// Sensor
const MAX_RANGE: u16 = 100;
const MAX_TORQUE: u16 = 1000;

// Task loop
const TICK: Duration = Duration::from_millis(10);

#[derive(Clone, Copy)]
pub struct PedalState {
    pub torque: u16,
}

impl PedalState {
    pub const INITIAL: Self = Self { torque: 0 };

    pub fn from_readings(apps1: Option<u8>, apps2: Option<u8>, brake: Option<u8>) -> Self {
        Self {
            torque: torque(throttle(apps1, apps2, brake)),
        }
    }
}

static STATE: Mutex<ThreadModeRawMutex, Cell<PedalState>> =
    Mutex::new(Cell::new(PedalState::INITIAL));

pub fn state() -> PedalState {
    STATE.lock(Cell::get)
}

pub struct Resources {
    pub adc: Adc<'static, ADC1>,
    pub apps1: Peri<'static, PA0>,
    pub apps2: Peri<'static, PA1>,
    pub brake: Peri<'static, PB0>,
}

// TOOO:
// Calibrate test values for PedalSensor instances

pub struct PedalSensor {
    min: u16,
    max: u16,
    deadzone: u16,
}

pub static APPS1: PedalSensor = PedalSensor {
    min: 100,
    max: 3000,
    deadzone: 10,
};

pub static APPS2: PedalSensor = PedalSensor {
    min: 100,
    max: 3000,
    deadzone: 10,
};

pub static BRAKE: PedalSensor = PedalSensor {
    min: 100,
    max: 3000,
    deadzone: 10,
};

impl PedalSensor {
    pub const fn percent(&self, raw: u16) -> Option<u8> {
        // Out of sensor range
        if raw < self.min.saturating_sub(MAX_RANGE) || raw > self.max.saturating_add(MAX_RANGE) {
            return None;
        }

        // Within deadzone
        let start = self.min + self.deadzone;
        if raw <= start {
            return Some(0);
        }

        // Fully pressed
        if raw >= self.max {
            return Some(100);
        }

        // Read whatever input
        Some(((raw - start) as u32 * 100 / (self.max - start) as u32) as u8)
    }
}

pub const fn torque(percent: u8) -> u16 {
    (percent as u32 * MAX_TORQUE as u32 / 100) as u16
}

pub fn throttle(apps1: Option<u8>, apps2: Option<u8>, brake: Option<u8>) -> u8 {
    match (apps1, apps2, brake) {
        (Some(apps1), Some(apps2), Some(brake)) => {
            let is_throttle_allowed =
                brake < BRAKE_THRESH && apps1.abs_diff(apps2) <= APPS_DIFF_THRESH;
            if is_throttle_allowed {
                apps1.min(apps2)
            } else {
                0
            }
        }
        _ => 0,
    }
}

#[embassy_executor::task]
pub async fn pedal_processor(mut resources: Resources) -> ! {
    let mut ticker = Ticker::every(TICK);
    let mut tick: u32 = 0;

    loop {
        ticker.next().await;

        let apps1_read = resources
            .adc
            .blocking_read(&mut resources.apps1, SampleTime::CYCLES24_5);
        let apps2_read = resources
            .adc
            .blocking_read(&mut resources.apps2, SampleTime::CYCLES24_5);
        let brake_read = resources
            .adc
            .blocking_read(&mut resources.brake, SampleTime::CYCLES24_5);

        let apps1 = APPS1.percent(apps1_read);
        let apps2 = APPS2.percent(apps2_read);
        let brake = BRAKE.percent(brake_read);

        let state = PedalState::from_readings(apps1, apps2, brake);
        STATE.lock(|cell| cell.set(state));

        if tick.is_multiple_of(100) {
            println!("APPS1: {} raw, {}%", apps1_read, apps1);
            println!("APPS2: {} raw, {}%", apps2_read, apps2);
            println!("Brake: {} raw, {}%", brake_read, brake);
            println!(
                "Invalid sensors: APPS1={}, APPS2={}, Brake={}",
                apps1.is_none(),
                apps2.is_none(),
                brake.is_none()
            );
            println!("Requested torque: {}", state.torque);
        }
        tick = tick.wrapping_add(1);
    }
}
