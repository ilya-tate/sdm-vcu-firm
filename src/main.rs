#![no_std]
#![no_main]

use sdm_vcu_firm::can::devices::motor_controller::MotorController;
use sdm_vcu_firm::{can, init, pedals};

use defmt::{println, trace};
use embassy_executor::Spawner;

use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let init::Resources {
        mut wdg,
        can_props,
        mut ticker,
    } = init::setup(spawner);
    let mut tick: u32 = 0;
    let mut log: u32 = 0;

    // Super loop
    loop {
        wdg.pet();
        ticker.next().await;

        let pedals = pedals::state();
        MotorController.send_torque_cmd(pedals.torque);

        if tick.is_multiple_of(100) {
            println!("Requested torque: {}", pedals.torque);
            println!("Ready: {}", MotorController.is_ready());
            println!("Enabled: {}", MotorController.is_enabled());
            println!("CAN mode: {}", MotorController.is_can_mode());
            println!("VSM state: {}", MotorController.vsm_state());
        }

        // Error logger matches controller send rate
        if tick.is_multiple_of(200) {
            trace!("Log: {}", log);
            log += 1;
            can::log_bus_errs(&can_props);
        }
        tick = tick.wrapping_add(1);
    }
}
