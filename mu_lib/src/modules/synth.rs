use crate::common::{MuValue, TICK_RATE, TICK_SIZE};
use std::{collections::HashMap, f32::consts::TAU};

pub struct Registers {
    map: HashMap<String, [MuValue; TICK_SIZE]>,
}

impl Registers {
    pub fn new(names: &[&str]) -> Self {
        let mut r = Self { map: HashMap::new() };

        for name in names {
            r.map.insert(name.to_string(), [0; TICK_SIZE as usize]);
        }

        r
    }
}

pub trait DeviceInterface {
    fn reg_r<'a>(&'a self) -> &'a Registers;
    fn reg_rw<'a>(&'a mut self) -> &'a mut Registers;

    fn write<'a>(&mut self, reg: &str, data: &'a [MuValue]) {
        let regs = self.reg_rw();
        let reg = regs.map.get_mut(reg).expect(&format!("reg '{reg}' not found"));
        reg.copy_from_slice(data);
    }

    fn read<'a>(&'a self, reg: &str) -> &'a [MuValue] {
        let regs = self.reg_r();
        let reg = regs.map.get(reg).expect(&format!("reg '{reg}' not found"));
        reg
    }
}

// --------------

pub struct Synth {
    regs: Registers,
    //---
    t: f32,
}

impl Synth {
    pub fn new() -> Self {
        Self {
            regs: Registers::new(&["freq", "out"]),
            //---
            t: 0.0,
        }
    }

    pub fn tick(&mut self) {
        let freq_buffer = self.read("freq").to_owned();
        let mut out_buffer = [0 as MuValue; TICK_SIZE];

        for i in 0..TICK_SIZE {
            let freq = 24_000. * (freq_buffer[i as usize] as f32 / MuValue::MAX as f32);
            let step = TAU * freq / TICK_RATE;

            let s = self.t.sin();
            out_buffer[i as usize] = (32768.0 + 0.3 * 32767.0 * s) as MuValue;

            self.t += step;
            if self.t >= TAU {
                self.t -= TAU;
            }
        }

        self.write("out", &out_buffer);
    }
}

impl DeviceInterface for Synth {
    fn reg_r<'a>(&'a self) -> &'a Registers {
        &self.regs
    }

    fn reg_rw<'a>(&'a mut self) -> &'a mut Registers {
        &mut self.regs
    }
}