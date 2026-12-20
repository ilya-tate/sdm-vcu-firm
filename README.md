# SDM EV: _**Vehicle Control Unit Firmware**_

Formula SAE Electric Vehicle VCU firmware. Made for Sun Devil Motorsports EV at Arizona State University.

## Status

- A custom PCB using the STM32-G4 is currently in development
- CAN 2.0 frame decoding/encoding functional
- Communication w/ PM100dx motor controller functional
- Pedal input to motor functional

## Documentation

- Rust: [Embedded Rust Book](https://docs.rust-embedded.org/book)
- Framework: [Embassy Book](https://embassy.dev/book)
- HAL: [embassy-stm32](https://docs.embassy.dev/embassy-stm32)
- Runtime: [embassy-executor](https://docs.embassy.dev/embassy-executor)
- Debugger: [probe-rs](https://probe.rs/docs/getting-started/probe-setup/)

## Hardware References

- Dev Board: [NUCLEO-G474RE](https://www.st.com/en/evaluation-tools/nucleo-g474re.html)
- Microcontroller Family: [STM32G4](https://www.st.com/en/microcontrollers-microprocessors/stm32g4-series.html)
- Dev Board Microcontroller: [STM32G474RE](https://www.st.com/en/microcontrollers-microprocessors/stm32g474re.html)

## Pinout

| Pin  | Board Pin  | Peripheral | Connects To                  |
| ---- | ---------- | ---------- | ---------------------------- |
| PA0  | CN8-1 (A0) | ADC1       | Accelerator pedal position 1 |
| PA1  | CN8-2 (A1) | ADC1       | Accelerator pedal position 2 |
| PB0  | CN8-4 (A3) | ADC1       | Brake pedal position         |
| PA11 | CN10-14    | FDCAN1.RX  | CAN transceiver Rx           |
| PA12 | CN10-12    | FDCAN1.TX  | CAN transceiver Tx           |
|      | CN7-16     |            | CAN transceiver Vcc          |
|      | CN7-20     |            | CAN transceiver Gnd          |

## Motor Controller
> PM100dx

### Configuration

| Parameter                         | Address | Set             |
| --------------------------------- | ------- | --------------- |
| Inverter command mode             | 0x8f    | 0 (CAN)         |
| Inverter run mode                 | 0x8e    | 0 (torque)      |
| CAN command message active        | 0x92    | 1 (enabled)     |
| CAN timeout                       | 0xac    | 333 (~1 s)      |
| CAN bit rate                      | 0x93    | 500 (kbps)      |
| CAN ID offset                     | 0x8d    | 0x0a0 (default) |
| CAN extended message ID           | 0x90    | 0 (standard)    |
| CAN inverter enable switch active | 0x9f    | 0 (disabled)    |

> CAN parameter addresses, the RMS GUI uses its own (e.g. inverter command mode is 0x011B)

**Inverter command mode**

| Value | Mode |
| ----- | ---- |
| 0     | CAN  |
| 1     | VSM  |

**Inverter run mode**

| Value | Mode   |
| ----- | ------ |
| 0     | Torque |
| 1     | Speed  |

### States

#### Inverter

**Inverter Mode**

| Value        | Mode      |
| ------------ | --------- |
| 0            | Disable   |
| 1            | Enable    |
| 2            | Discharge |
| 4            | Speed     |
| **Expected** | 0 -> 1    |

> Bits of byte 5 in the command message (0x0c0), the top 4 bits are the rolling counter

**VSM State**

| Value        | State               |
| ------------ | ------------------- |
| 0            | Start               |
| 1            | Pre-charge init     |
| 2            | Pre-charge active   |
| 3            | Pre-charge complete |
| 4            | Wait                |
| 5            | Ready               |
| 6            | Motor running       |
| 7            | Fault               |
| 14           | Shutdown in process |
| 15           | Recycle power       |
| **Expected** | 4 -> 5 -> 6         |

**Flags**

| Value        | Locked Out | Enabled  | CAN mode |
| ------------ | ---------- | -------- | -------- |
| 0            | Unlocked   | Disabled | VSM      |
| 1            | Locked out | Enabled  | CAN      |
| **Expected** | 1 -> 0     | 0 -> 1   | 1        |

> Firmware CAN mode flag reversed: 1 = CAN, 0 = VSM 

#### Faults

**Has Fault**

| Value        | State        |
| ------------ | ------------ |
| 0            | No fault     |
| 1            | Fault active |
| **Expected** | 0            |

> Clear with clear faults = 0 in the RMS GUI or a VCU restart,
> and power cycle after EEPROM changes

**POST Faults**

| Hex Value  | Fault                                    |
| ---------- | ---------------------------------------- |
| 0x00000001 | Hardware gate/desaturation               |
| 0x00000002 | Hardware over-current                    |
| 0x00000004 | Accelerator short                        |
| 0x00000008 | Accelerator open                         |
| 0x00000010 | Current sensor lo                        |
| 0x00000020 | Current sensor hi                        |
| 0x00000040 | Module temperature lo                    |
| 0x00000080 | Module temperature hi                    |
| 0x00000100 | Control PCB temperature lo               |
| 0x00000200 | Control PCB temperature hi               |
| 0x00000400 | Gate drive PCB temperature lo            |
| 0x00000800 | Gate drive PCB temperature hi            |
| 0x00001000 | 5V sense voltage lo                      |
| 0x00002000 | 5V sense voltage hi                      |
| 0x00004000 | 12V sense voltage lo                     |
| 0x00008000 | 12V sense voltage hi                     |
| 0x00010000 | 2.5V sense voltage lo                    |
| 0x00020000 | 2.5V sense voltage hi                    |
| 0x00040000 | 1.5V sense voltage lo                    |
| 0x00080000 | 1.5V sense voltage hi                    |
| 0x00100000 | DC bus voltage hi                        |
| 0x00200000 | DC bus voltage lo                        |
| 0x00400000 | Pre-charge timeout                       |
| 0x00800000 | Pre-charge voltage failure               |
| 0x01000000 | EEPROM checksum invalid                  |
| 0x02000000 | EEPROM data out of range                 |
| 0x04000000 | EEPROM update required                   |
| 0x08000000 | Hardware DC bus over-voltage during init |
| 0x40000000 | Brake short                              |
| 0x80000000 | Brake open                               |

**Run Faults**

| Hex Value  | Fault                            |
| ---------- | -------------------------------- |
| 0x00000001 | Motor speed too high             |
| 0x00000002 | Over-current                     |
| 0x00000004 | Over-voltage                     |
| 0x00000008 | Inverter temp too high           |
| 0x00000010 | Accelerator input short          |
| 0x00000020 | Accelerator input open           |
| 0x00000040 | Direction command                |
| 0x00000080 | Inverter response time-out       |
| 0x00000100 | Hardware gate/desaturation       |
| 0x00000200 | Hardware over-current            |
| 0x00000400 | Under-voltage                    |
| 0x00000800 | CAN command message lost         |
| 0x00001000 | Motor temp too high              |
| 0x00010000 | Brake input short                |
| 0x00020000 | Brake input open                 |
| 0x00040000 | Module A temp too high           |
| 0x00080000 | Module B temp too high           |
| 0x00100000 | Module C temp too high           |
| 0x00200000 | PCB temp too high                |
| 0x00400000 | Gate drive board 1 temp too high |
| 0x00800000 | Gate drive board 2 temp too high |
| 0x01000000 | Gate drive board 3 temp too high |
| 0x02000000 | Current sensor                   |
| 0x08000000 | Hardware DC bus over-voltage     |
| 0x40000000 | Resolver not connected           |

> Active faults add together

> Ex. CAN command message lost + under-voltage = 0x00000c00 
