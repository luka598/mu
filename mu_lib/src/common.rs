use std::collections::HashMap;

pub type MuValue = u16;

//

pub fn f32_to_mu(x: f32, range: (f32, f32)) -> MuValue {
    ((x - range.0) / (range.1 - range.0) * MuValue::MAX as f32) as MuValue
}

pub fn mu_to_f32(x: MuValue, range: (f32, f32)) -> f32 {
    ((x as f32) / MuValue::MAX as f32) * (range.1 - range.0) + range.0
}

pub fn audioi16_to_mu(x: i16) -> MuValue {
    (x as i32 + 32768) as MuValue
}

pub fn audiof32_to_mu(x: f32) -> MuValue {
    // clamp to [-1.0, 1.0], map to [0, 65535]
    let x = x.clamp(-1.0, 1.0);
    ((x * 32767.0) + 32768.0).round() as MuValue
}

pub fn mu_to_audiof32(x: MuValue) -> f32 {
    (x as f32 - 32768.0) / 32768.0
}

//

pub static TICK_RATE: f32 = 48000.0;
pub static REGISTER_BUFFER_SIZE: usize = 1024;

pub fn tick_to_ms(n: u32) -> f32 {
    ((n as f32) / TICK_RATE) * 1_000.
}

pub trait DeviceInterface {
    fn tick(&mut self, steps: usize);
    fn meta(&self) -> &[String];
    fn write(&mut self, reg: &str, data: &MuValue);
    fn read(&mut self, reg: &str) -> &MuValue;
    fn read_buf(&mut self, reg: &str) -> &[MuValue];
}

pub struct Registers {
    names: Vec<String>,
    value_map: HashMap<String, MuValue>,
    buffer_map: HashMap<String, [MuValue; REGISTER_BUFFER_SIZE]>,
    head_map: HashMap<String, usize>,
}

impl Registers {
    pub fn new(names: &[&str]) -> Self {
        let mut r = Self {
            names: Vec::new(),
            value_map: HashMap::new(),
            buffer_map: HashMap::new(),
            head_map: HashMap::new(),
        };

        for name in names {
            r.names.push(name.to_string());
            r.value_map.insert(name.to_string(), 0);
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
        let reg_val = regs.value_map.get_mut(reg).expect(&format!("reg '{reg}' not found"));
        let reg_buf = regs.buffer_map.get_mut(reg).unwrap();
        let reg_head = regs.head_map.get_mut(reg).unwrap();

        *reg_val = *data;

        let idx = *reg_head;
        reg_buf[idx] = *data;
        *reg_head = (idx + 1).min(REGISTER_BUFFER_SIZE - 1);
    }

    // read last value
    fn reg_read(&mut self, reg: &str) -> &MuValue {
        let regs = self.reg_rw();
        let reg_val = regs.value_map.get(reg).expect(&format!("reg '{reg}' not found"));

        reg_val
    }

    // read full buffer | todo: don't reset buffer on read but use circular one with slices or smthing, also add overflow flag
    fn reg_read_buf(&mut self, reg: &str) -> &[MuValue] {
        let regs = self.reg_rw();
        let reg_buf = regs.buffer_map.get(reg).expect(&format!("reg '{reg}' not found"));
        let reg_head = regs.head_map.get_mut(reg).unwrap();

        let out = &reg_buf[0..*reg_head];
        *reg_head = 0;

        out
    }
}
