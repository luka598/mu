use crate::common::{DeviceInterface, MuValue, RegisterDeviceInterface, Registers, TICK_RATE};
use std::f32::consts::TAU;

pub struct Synth {
    regs: Registers,
    t: f32,
}

impl Synth {
    pub fn new() -> Self {
        Self {
            regs: Registers::new(&["freq", "amp", "out"]),
            t: 0.0,
        }
    }
}

impl RegisterDeviceInterface for Synth {
    fn reg_r<'a>(&'a self) -> &'a Registers {
        &self.regs
    }

    fn reg_rw<'a>(&'a mut self) -> &'a mut Registers {
        &mut self.regs
    }
}

impl DeviceInterface for Synth {
    fn tick(&mut self, steps: usize) {
        let freq_buffer = self.read_buf("freq").to_owned();
        let freq = freq_buffer.last().map_or(0.0, |x| 24_000. * (*x as f32 / MuValue::MAX as f32));
        let amp_buffer = self.read_buf("amp").to_owned();
        let amp = amp_buffer.last().map_or(0.0, |x| 1. * (*x as f32 / MuValue::MAX as f32));

        for _ in 0..steps {
            let step = TAU * freq / TICK_RATE;

            let s = self.t.sin();

            self.write("out", &((32768.0 + amp * 32767.0 * s) as MuValue));

            self.t += step;
            if self.t >= TAU {
                self.t -= TAU;
            }
        }
    }

    // ---

    fn meta(&self) -> &[String] {
        self.reg_meta()
    }

    fn write(&mut self, reg: &str, data: &MuValue) {
        self.reg_write(reg, data)
    }

    fn read(&mut self, reg: &str) -> &MuValue {
        self.reg_read(reg)
    }

    fn read_buf(&mut self, reg: &str) -> &[MuValue] {
        self.reg_read_buf(reg)
    }
}
