mod payloads;

use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use defmt::{println, warn};
use embassy_stm32::can::Frame;

use crate::can::{devices::Device, get_frame_id};
use payloads::*;

static IS_FIRMWARE_PRINTED: AtomicBool = AtomicBool::new(false);
static IS_LOCKED_OUT: AtomicBool = AtomicBool::new(true);
static IS_ENABLED: AtomicBool = AtomicBool::new(false);
static HAS_FAULT: AtomicBool = AtomicBool::new(false);
static VSM_STATE: AtomicU8 = AtomicU8::new(0);
static IS_CAN_MODE: AtomicBool = AtomicBool::new(false);

pub struct MotorController;

impl Device for MotorController {
    fn name(&self) -> &'static str {
        "Motor Controller"
    }

    fn read(&self, frame: &Frame) {
        match get_frame_id(frame) {
            // Temperatures1
            0x0a0 => {
                let Some(temps) = self.decode::<Temperatures1>(frame) else {
                    warn!("{}: Incomplete temperatures (1) payload", self.name());
                    return;
                };

                println!(
                    "Module A temp: {}\nModule B temp: {}\nModule C temp: {}\nGate Board Driver Temp: {}",
                    temps.module_a, temps.module_b, temps.module_c, temps.gate_board_driver
                );
            }
            // Temperatures2
            0x0a1 => {
                let Some(temps) = self.decode::<Temperatures2>(frame) else {
                    warn!("{}: Incomplete temperatures (2) payload", self.name());
                    return;
                };
                println!(
                    "Control board temp: {}\nRTD1 temp: {}\nRTD2 temp: {}\nRTD3/Stall Burst Model temp: {}",
                    temps.control_board, temps.rtd_one, temps.rtd_two, temps.rtd_three
                );
            }
            // Temperatures3
            0x0a2 => {
                let Some(temps) = self.decode::<Temperatures3>(frame) else {
                    warn!("{}: Incomplete temperatures (3) payload", self.name());
                    return;
                };
                println!(
                    "RTD4 temp: {}\nRTD5 temp: {}\nMotor temp: {}\nTorque shudder: {}",
                    temps.rtd_four, temps.rtd_five, temps.motor, temps.torque_shudder
                );
            }
            // Analog Inputs
            0x0a3 => {}
            // Digital inputs
            0x0a4 => {}
            // Motor pos
            0x0a5 => {}
            // Currents info
            0x0a6 => {}
            // Voltages info
            0x0a7 => {
                let Some(voltages) = self.decode::<Voltages>(frame) else {
                    warn!("{}: Incomplete voltages payload", self.name());
                    return;
                };

                println!(
                    "DC bus voltage: {}\nOutput voltage: {}\nVAB/Vd voltage: {}\nVBC/Vq voltage: {}",
                    voltages.dc_bus, voltages.output, voltages.vab_vd, voltages.vbc_vq
                );
            }
            // Flux
            0x0a8 => {}
            // Internal voltages
            0x0a9 => {}
            // States
            0x0aa => {
                let Some(states) = self.decode::<States>(frame) else {
                    warn!("{}: Incomplete states payload", self.name());
                    return;
                };

                let is_can_mode = states.cmd_mode_flags & 0x01 == 0;

                IS_LOCKED_OUT.store(states.enable_flags & 0x80 != 0, Ordering::Relaxed);
                IS_ENABLED.store(states.enable_flags & 0x01 != 0, Ordering::Relaxed);
                VSM_STATE.store(states.vsm_state, Ordering::Relaxed);
                IS_CAN_MODE.store(is_can_mode, Ordering::Relaxed);

                println!(
                    "VSM state: {}\nInverter state: {}\nCommand mode: {}\nInverter enabled: {}\nEnable lockout: {}\nDirection: {}",
                    states.vsm_state,
                    states.inverter_state,
                    if is_can_mode { "CAN" } else { "VSM" },
                    states.enable_flags & 0x01 != 0,
                    states.enable_flags & 0x80 != 0,
                    states.direction_flags & 0x01
                );
            }
            // Fault codes
            0x0ab => {
                let Some(faults) = self.decode::<FaultCodes>(frame) else {
                    warn!("{}: Incomplete fault codes payload", self.name());
                    return;
                };

                HAS_FAULT.store(
                    faults.post_faults != 0 || faults.run_faults != 0,
                    Ordering::Relaxed,
                );

                println!(
                    "POST faults: 0x{:08x}\nRun faults: 0x{:08x}",
                    faults.post_faults, faults.run_faults
                );
            }
            // Torque timer
            0x0ac => {}
            // Modulation flux weak
            0x0ad => {}
            // Firmware
            0x0ae => {
                let Some(firmware) = self.decode::<Firmware>(frame) else {
                    warn!("{}: Incomplete firmware info payload", self.name());
                    return;
                };
                // Only print once
                if IS_FIRMWARE_PRINTED.swap(true, Ordering::Relaxed) {
                    return;
                }

                println!(
                    "Motor Controller:
                    \n\tEEPROM: v{:x}
                    \n\tSoftware: v{:x}
                    \n\tDate: {:02x}/{:02x}/{:x}",
                    firmware.eeprom_version,
                    firmware.software_version,
                    firmware.month,
                    firmware.day,
                    firmware.year
                );
            }
            // Diagnostics
            0x0af => {}
            // High speed
            0x0b0 => {}
            // Command req
            0x0c0 => {
                let &[
                    torque_cmd_p0,
                    torque_cmd_p1,
                    speed_cmd_p0,
                    speed_cmd_p1,
                    direction,
                    inverter_mode,
                    torque_limit_p0,
                    torque_limit_p1,
                ] = frame.data()
                else {
                    warn!("{}: Incomplete cmd payload", self.name());
                    return;
                };

                println!(
                    "Torque cmd: {}\nSpeed cmd: {}\nDirection: {}\nInverter mode: 0x{:02x}\nTorque limit: {}",
                    u16::from_le_bytes([torque_cmd_p0, torque_cmd_p1]),
                    u16::from_le_bytes([speed_cmd_p0, speed_cmd_p1]),
                    direction,
                    inverter_mode,
                    u16::from_le_bytes([torque_limit_p0, torque_limit_p1])
                );
            }
            // Param req
            0x0c1 => {
                let &[address_p0, address_p1, mode, _, data_p0, data_p1, _, _] = frame.data()
                else {
                    warn!("{}: Incomplete param payload", self.name());
                    return;
                };

                println!(
                    "Param req: 0x{:02x}\nMode: {}\nData: {}",
                    u16::from_le_bytes([address_p0, address_p1]),
                    mode,
                    u16::from_le_bytes([data_p0, data_p1])
                );
            }
            // Param res
            0x0c2 => {
                let Some(res) = self.decode::<ParamRes>(frame) else {
                    warn!("{}: Incomplete param response payload", self.name());
                    return;
                };

                println!(
                    "Param res: 0x{:02x}\nWrite success: {}\nData: {}",
                    res.address, res.is_write_success, res.data
                );
            }

            _ => {}
        }
    }
}

impl MotorController {
    // Params

    pub fn clear_faults(&self) {
        self.write(&ParamPayload::FAULT_CLEAR);
    }

    pub fn read_config(&self) {
        use ParamAddr::{CanCmdMsgActive, CanTimeout, InverterCmdMode, InverterRunMode};
        const CONFIG_CHECKS: [ParamAddr; 4] = [
            InverterRunMode,
            InverterCmdMode,
            CanCmdMsgActive,
            CanTimeout,
        ];

        for address in CONFIG_CHECKS {
            self.write(&ParamPayload::read(address));
        }
    }

    // Cmds
    pub fn send_start_cmd(&self) {
        self.write(&CmdPayload::START);
    }

    pub fn send_stop_cmd(&self) {
        self.write(&CmdPayload::STOP);
    }

    pub fn send_torque_cmd(&self, torque: u16) {
        if !self.is_ready() {
            self.send_stop_cmd();
            return;
        }

        // TODO: Add checks for direction, inverter mode,  and faults
        self.write(&CmdPayload::torque(torque));
    }

    pub fn is_ready(&self) -> bool {
        !IS_LOCKED_OUT.load(Ordering::Relaxed) && !HAS_FAULT.load(Ordering::Relaxed)
    }

    pub fn is_enabled(&self) -> bool {
        IS_ENABLED.load(Ordering::Relaxed)
    }

    pub fn is_can_mode(&self) -> bool {
        IS_CAN_MODE.load(Ordering::Relaxed)
    }

    pub fn vsm_state(&self) -> u8 {
        VSM_STATE.load(Ordering::Relaxed)
    }
}
