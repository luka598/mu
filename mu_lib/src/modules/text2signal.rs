use crate::common::{DeviceInterface, MuValue, RegisterDeviceInterface, Registers, f32_to_mu};

pub struct Text2Signal {
    regs: Registers,
}

impl Text2Signal {
    pub fn new() -> Self {
        Self {
            regs: Registers::new(&["in", "out_active", "out_freq"]),
        }
    }
}

impl RegisterDeviceInterface for Text2Signal {
    fn reg_r<'a>(&'a self) -> &'a Registers {
        &self.regs
    }

    fn reg_rw<'a>(&'a mut self) -> &'a mut Registers {
        &mut self.regs
    }
}

impl DeviceInterface for Text2Signal {
    fn tick(&mut self, steps: usize) {
        let text_buffer: Vec<char> = self.read_buf("in").iter().map(|x| (*x & 0xff) as u8 as char).collect();
        let last_seq = match text_buffer.last_chunk::<4>() {
            Some([' ', ' ', ' ', ' ']) => {
                self.write("out_active", &0);
                return;
            }
            Some(x) => x,
            None => return,
        };

        let (base_freq, base_octave) = match last_seq[..2] {
            ['C', ' '] => (261.63, 0),
            ['B', '#'] => (261.63, 1),
            ['C', '#'] | ['D', 'b'] => (277.18, 0),
            ['D', ' '] => (293.66, 0),
            ['D', '#'] | ['E', 'b'] => (311.13, 0),
            ['E', ' '] | ['F', 'b'] => (329.63, 0),
            ['E', '#'] | ['F', ' '] => (349.23, 0),
            ['F', '#'] | ['G', 'b'] => (369.99, 0),
            ['G', ' '] => (392.00, 0),
            ['G', '#'] | ['A', 'b'] => (415.30, 0),
            ['A', ' '] => (440.00, 0),
            ['A', '#'] | ['B', 'b'] => (466.16, 0),
            ['B', ' '] => (493.88, 0),
            ['C', 'b'] => (493.88, -1),
            _ => return,
        };
        let Some(octave) = last_seq[2].to_digit(10) else { return };

        let freq = base_freq * 2f32.powi(octave as i32 + base_octave - 4);

        self.write("out_active", &1);
        self.write("out_freq", &f32_to_mu(freq, (0., 24_000.)));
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
