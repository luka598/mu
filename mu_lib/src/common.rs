use std::collections::HashMap;

pub type MuValue = u16;
pub static TICK_RATE: f32 = 48000.0;
pub static REGISTER_BUFFER_SIZE: usize = 1024;

pub fn tick_to_ms(n: u32) -> f32 {
    ((n as f32) / TICK_RATE) * 1_000.
}

pub trait DeviceInterface {
    fn tick(&mut self, steps: usize);
    fn meta(&self) -> &[String];
    fn write(&mut self, reg: &str, data: &MuValue);
    fn read(&mut self, reg: &str) -> &[MuValue];
}

pub struct Registers {
    names: Vec<String>,
    buffer_map: HashMap<String, [MuValue; REGISTER_BUFFER_SIZE]>,
    head_map: HashMap<String, usize>,
}

impl Registers {
    pub fn new(names: &[&str]) -> Self {
        let mut r = Self {
            names: Vec::new(),
            buffer_map: HashMap::new(),
            head_map: HashMap::new(),
        };

        for name in names {
            r.names.push(name.to_string());
            r.buffer_map.insert(name.to_string(), [0; REGISTER_BUFFER_SIZE as usize]);
            r.head_map.insert(name.to_string(), 0);
        }

        r
    }
}

pub trait RegisterDeviceInterface {
    fn reg_r<'a>(&'a self) -> &'a Registers;
    fn reg_rw<'a>(&'a mut self) -> &'a mut Registers;

    fn reg_meta(&self) -> &[String] {
        &self.reg_r().names
    }

    fn reg_write(&mut self, reg: &str, data: &MuValue) {
        let regs = self.reg_rw();
        let reg_buf = regs.buffer_map.get_mut(reg).expect(&format!("reg '{reg}' not found"));
        let reg_head = regs.head_map.get_mut(reg).unwrap();

        let idx = *reg_head;
        reg_buf[idx] = *data;
        *reg_head = (idx + 1).min(REGISTER_BUFFER_SIZE - 1);
    }

    fn reg_read<'a>(&'a mut self, reg: &str) -> &'a [MuValue] {
        let regs = self.reg_rw();
        let reg_buf = regs.buffer_map.get(reg).expect(&format!("reg '{reg}' not found"));
        let reg_head = regs.head_map.get_mut(reg).unwrap();

        let out = &reg_buf[0..*reg_head];

        *reg_head = 0;

        out
    }
}
