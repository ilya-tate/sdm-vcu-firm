use core::sync::atomic::{AtomicU8, Ordering};

use crate::can::devices::{PayloadDecode, PayloadEncode, le_i16_decode};

pub const CMD_ID: u16 = 0x0c0;
pub const PARAM_ID: u16 = 0x0c1;

const ENABLE_LOCKOUT_FLAG: u8 = 0x80;
const INVERTER_ENABLED_FLAG: u8 = 0x01;
const COMMAND_MODE_FLAG: u8 = 0x01;

static ROLLING_COUNTER: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy)]
pub struct Temperatures1 {
    pub module_a: i16,
    pub module_b: i16,
    pub module_c: i16,
    pub gate_board_driver: i16,
}

impl PayloadDecode for Temperatures1 {
    fn decode(data: &[u8]) -> Option<Self> {
        let [module_a, module_b, module_c, gate_board_driver] = le_i16_decode(data)?;

        Some(Self {
            module_a,
            module_b,
            module_c,
            gate_board_driver,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Temperatures2 {
    pub control_board: i16,
    pub rtd_one: i16,
    pub rtd_two: i16,
    pub rtd_three: i16,
}

impl PayloadDecode for Temperatures2 {
    fn decode(data: &[u8]) -> Option<Self> {
        let [control_board, rtd_one, rtd_two, rtd_three] = le_i16_decode(data)?;

        Some(Self {
            control_board,
            rtd_one,
            rtd_two,
            rtd_three,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Temperatures3 {
    pub rtd_four: i16,
    pub rtd_five: i16,
    pub motor: i16,
    pub torque_shudder: i16,
}

impl PayloadDecode for Temperatures3 {
    fn decode(data: &[u8]) -> Option<Self> {
        let [rtd_four, rtd_five, motor, torque_shudder] = le_i16_decode(data)?;

        Some(Self {
            rtd_four,
            rtd_five,
            motor,
            torque_shudder,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Voltages {
    pub dc_bus: i16,
    pub output: i16,
    pub vab_vd: i16,
    pub vbc_vq: i16,
}

impl PayloadDecode for Voltages {
    fn decode(data: &[u8]) -> Option<Self> {
        let [dc_bus, output, vab_vd, vbc_vq] = le_i16_decode(data)?;

        Some(Self {
            dc_bus,
            output,
            vab_vd,
            vbc_vq,
        })
    }
}

#[derive(Clone, Copy)]
pub struct States {
    pub vsm_state: u8,
    pub inverter_state: u8,
    pub cmd_mode_flags: u8,
    pub enable_flags: u8,
    pub direction_flags: u8,
}

impl States {
    pub fn is_locked_out(&self) -> bool {
        self.enable_flags & ENABLE_LOCKOUT_FLAG != 0
    }

    pub fn is_enabled(&self) -> bool {
        self.enable_flags & INVERTER_ENABLED_FLAG != 0
    }

    pub fn is_can_mode(&self) -> bool {
        self.cmd_mode_flags & COMMAND_MODE_FLAG == 0
    }
}

impl PayloadDecode for States {
    fn decode(data: &[u8]) -> Option<Self> {
        let &[
            vsm_state,
            _,
            inverter_state,
            _,
            _,
            cmd_mode_flags,
            enable_flags,
            direction_flags,
        ] = data
        else {
            return None;
        };

        Some(Self {
            vsm_state,
            inverter_state,
            cmd_mode_flags,
            enable_flags,
            direction_flags,
        })
    }
}

#[derive(Clone, Copy)]
pub struct FaultCodes {
    pub post_faults: u32,
    pub run_faults: u32,
}

impl PayloadDecode for FaultCodes {
    fn decode(data: &[u8]) -> Option<Self> {
        let &[
            post_fault_lo_p0,
            post_fault_lo_p1,
            post_fault_hi_p0,
            post_fault_hi_p1,
            run_fault_lo_p0,
            run_fault_lo_p1,
            run_fault_hi_p0,
            run_fault_hi_p1,
        ] = data
        else {
            return None;
        };

        Some(Self {
            post_faults: u32::from_le_bytes([
                post_fault_lo_p0,
                post_fault_lo_p1,
                post_fault_hi_p0,
                post_fault_hi_p1,
            ]),
            run_faults: u32::from_le_bytes([
                run_fault_lo_p0,
                run_fault_lo_p1,
                run_fault_hi_p0,
                run_fault_hi_p1,
            ]),
        })
    }
}

#[derive(Clone, Copy)]
pub struct Firmware {
    pub eeprom_version: u16,
    pub software_version: u16,
    pub month: u8,
    pub day: u8,
    pub year: u16,
}

impl PayloadDecode for Firmware {
    fn decode(data: &[u8]) -> Option<Self> {
        let &[
            eeprom_version_p0,
            eeprom_version_p1,
            software_version_p0,
            software_version_p1,
            date_month_day_p0,
            date_month_day_p1,
            date_year_p0,
            date_year_p1,
        ] = data
        else {
            return None;
        };

        Some(Self {
            eeprom_version: u16::from_le_bytes([eeprom_version_p0, eeprom_version_p1]),
            software_version: u16::from_le_bytes([software_version_p0, software_version_p1]),
            month: date_month_day_p1,
            day: date_month_day_p0,
            year: u16::from_le_bytes([date_year_p0, date_year_p1]),
        })
    }
}

// PARAM STUFF

// Defined which motor controller
// value to read/write
#[derive(Clone, Copy)]
pub enum ParamAddr {
    FaultClear = 0x14,
    InverterRunMode = 0x8e,
    InverterCmdMode = 0x8f,
    CanCmdMsgActive = 0x92,
    CanTimeout = 0xac,
}

#[derive(Clone, Copy)]
enum ParamMode {
    Read = 0x00,  // From motor controller
    Write = 0x01, // From VCU
}

#[derive(Clone, Copy)]
pub struct ParamPayload {
    address: ParamAddr,
    mode: ParamMode,
    reserved_head: u8,
    data: u16,
    reserved_tail: u16,
}

impl PayloadEncode for ParamPayload {
    fn id(&self) -> u16 {
        PARAM_ID
    }

    fn encode(&self) -> [u8; 8] {
        let address = (self.address as u16).to_le_bytes();
        let data = self.data.to_le_bytes();
        let reserved_tail = self.reserved_tail.to_le_bytes();

        [
            // Address
            address[0],
            address[1],
            // Mode
            self.mode as u8,
            // Reserved
            self.reserved_head,
            // Data
            data[0],
            data[1],
            // Reserved
            reserved_tail[0],
            reserved_tail[1],
        ]
    }
}

impl ParamPayload {
    pub const FAULT_CLEAR: Self = Self::write(ParamAddr::FaultClear, 0);

    // NOTE: Reserved blocks of param payloads always 0
    pub const fn read(address: ParamAddr) -> Self {
        Self {
            address,
            mode: ParamMode::Read,
            reserved_head: 0x00,
            data: 0,
            reserved_tail: 0,
        }
    }
    const fn write(address: ParamAddr, data: u16) -> Self {
        Self {
            address,
            mode: ParamMode::Write,
            reserved_head: 0x00,
            data,
            reserved_tail: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct ParamReq {
    pub address: u16,
    pub mode: u8,
    pub data: u16,
}

impl PayloadDecode for ParamReq {
    fn decode(data: &[u8]) -> Option<Self> {
        let &[address_p0, address_p1, mode, _, data_p0, data_p1, _, _] = data else {
            return None;
        };

        Some(Self {
            address: u16::from_le_bytes([address_p0, address_p1]),
            mode,
            data: u16::from_le_bytes([data_p0, data_p1]),
        })
    }
}

#[derive(Clone, Copy)]
pub struct ParamRes {
    pub address: u16,
    pub is_write_success: bool,
    pub data: u16,
}

impl PayloadDecode for ParamRes {
    fn decode(data: &[u8]) -> Option<Self> {
        let &[
            // Addr
            address_p0,
            address_p1,
            // Successful write check as int
            is_write_success,
            // Reserved (0)
            _,
            // Data
            data_p0,
            data_p1,
            // Reserved (0)
            _,
            _,
        ] = data
        else {
            return None;
        };

        Some(Self {
            address: u16::from_le_bytes([address_p0, address_p1]),
            is_write_success: is_write_success == 1,
            data: u16::from_le_bytes([data_p0, data_p1]),
        })
    }
}

// CMD STUFF

#[derive(Clone, Copy)]
pub struct CmdReq {
    pub torque_cmd: u16,
    pub speed_cmd: u16,
    pub direction: u8,
    pub inverter_mode: u8,
    pub torque_limit: u16,
}

impl PayloadDecode for CmdReq {
    fn decode(data: &[u8]) -> Option<Self> {
        let &[
            torque_cmd_p0,
            torque_cmd_p1,
            speed_cmd_p0,
            speed_cmd_p1,
            direction,
            inverter_mode,
            torque_limit_p0,
            torque_limit_p1,
        ] = data
        else {
            return None;
        };

        Some(Self {
            torque_cmd: u16::from_le_bytes([torque_cmd_p0, torque_cmd_p1]),
            speed_cmd: u16::from_le_bytes([speed_cmd_p0, speed_cmd_p1]),
            direction,
            inverter_mode,
            torque_limit: u16::from_le_bytes([torque_limit_p0, torque_limit_p1]),
        })
    }
}

#[derive(Clone, Copy)]
pub enum Direction {
    // Reverse disallowed by rules,
    // otherweise would be 0x00
    Forward = 0x01,
}

#[derive(Clone, Copy)]
pub enum InverterMode {
    Disable = 0x00,
    Enable = 0x01,
    Discharge = 0x02,
    Speed = 0x04,
}

#[derive(Clone, Copy)]
pub struct CmdPayload {
    torque_cmd: u16,
    speed_cmd: u16,
    direction: Direction,
    inverter_mode: InverterMode,
    torque_limit: u16,
}

impl PayloadEncode for CmdPayload {
    fn id(&self) -> u16 {
        CMD_ID
    }

    fn encode(&self) -> [u8; 8] {
        let torque_cmd = self.torque_cmd.to_le_bytes();
        let speed_cmd = self.speed_cmd.to_le_bytes();
        let torque_limit = self.torque_limit.to_le_bytes();

        [
            // Torque
            torque_cmd[0],
            torque_cmd[1],
            // Speed
            speed_cmd[0],
            speed_cmd[1],
            // Direction
            self.direction as u8,
            // Inverter mode
            self.inverter_mode as u8
                | (ROLLING_COUNTER.fetch_add(1, Ordering::Relaxed) & 0x0f) << 4,
            // Torque limit
            torque_limit[0],
            torque_limit[1],
        ]
    }
}

impl CmdPayload {
    pub const START: Self = Self {
        torque_cmd: 0,
        speed_cmd: 0,
        direction: Direction::Forward,
        inverter_mode: InverterMode::Enable,
        torque_limit: 0,
    };

    pub const STOP: Self = Self {
        torque_cmd: 0,
        speed_cmd: 0,
        direction: Direction::Forward,
        inverter_mode: InverterMode::Disable,
        torque_limit: 0,
    };

    pub const fn torque(torque_cmd: u16) -> Self {
        Self {
            torque_cmd,
            speed_cmd: 0,
            direction: Direction::Forward,
            inverter_mode: InverterMode::Enable,
            torque_limit: 0,
        }
    }
}
