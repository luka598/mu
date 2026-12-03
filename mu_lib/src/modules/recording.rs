use crate::common::{DeviceInterface, MuValue, RegisterDeviceInterface, Registers, TICK_RATE};
use std::f32::consts::TAU;

pub struct Recording {
    regs: Registers,

    audio: Vec<MuValue>,
    volume: f32,
    t: usize,
}

impl Recording {
    pub fn new() -> Self {
        Self {
            regs: Registers::new(&["in_time", "in_recording", "in_audio", "out_audio"]),

            audio: Vec::new(),
            volume: 0.3,
            t: 0,
        }
    }
}

impl RegisterDeviceInterface for Recording {
    fn reg_r<'a>(&'a self) -> &'a Registers {
        &self.regs
    }

    fn reg_rw<'a>(&'a mut self) -> &'a mut Registers {
        &mut self.regs
    }
}

impl DeviceInterface for Recording {
    fn tick(&mut self, steps: usize) {
        let recording = *self.read("in_recording") != 0;
        let reset_time = *self.read("in_time") != 0;

        println!("is recording: {recording} | reset_time: {reset_time} | t: {:?}", self.t);

        if reset_time {
            self.t = 0
        }

        if recording {
            let in_audio = self.read_buf("in_audio").to_owned();

            for s in 0..steps {
                if self.audio.len() <= self.t {
                    self.audio.extend(std::iter::repeat(&(MuValue::MAX / 2)).take(1024));
                }

                // println!("<< {:?}", in_audio.get(s));
                self.audio[self.t] = *in_audio.get(s).unwrap_or(&(MuValue::MAX / 2));
                self.t += 1;
            }
        } else {
            for _ in 0..steps {
                if self.audio.len() <= self.t {
                    self.t = 0;
                }

                let v = (self.audio[self.t] as f32 * self.volume) as MuValue;
                // println!(">> {v}");

                self.write("out_audio", &v);
                self.t += 1;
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
