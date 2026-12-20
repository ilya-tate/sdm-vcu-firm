pub mod motor_controller;

use super::queue_frame;
use embassy_stm32::can::Frame;
use motor_controller::MotorController;

const DEVICES: &[&dyn Device] = &[&MotorController];

pub trait Device {
    fn name(&self) -> &'static str;
    fn read(&self, frame: &Frame);
    fn write(&self, payload: &dyn PayloadEncode) {
        queue_frame(payload.id(), &payload.encode());
    }
    fn decode<T: PayloadDecode>(&self, frame: &Frame) -> Option<T>
    where
        Self: Sized,
    {
        T::decode(frame.data())
    }
}

pub trait PayloadEncode {
    fn id(&self) -> u16;
    fn encode(&self) -> [u8; 8];
}

pub trait PayloadDecode: Sized {
    fn decode(data: &[u8]) -> Option<Self>;
}

// Decodes given number of u8s for can payloads
pub fn le_i16_decode<const N: usize>(data: &[u8]) -> Option<[i16; N]> {
    if data.len() != N * 2 {
        return None;
    }

    Some(core::array::from_fn(|i| {
        i16::from_le_bytes([data[2 * i], data[2 * i + 1]])
    }))
}

pub fn forward_frame(frame: &Frame) {
    for device in DEVICES {
        device.read(frame);
    }
}
