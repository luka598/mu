use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, StreamConfig};
use mu_lib::common::{DeviceInterface, MuValue, TICK_RATE};
use mu_lib::modules::synth::Synth;

fn main() {
    let device = cpal::default_host().default_output_device().expect("no output device");

    let config = StreamConfig {
        channels: 2,
        sample_rate: TICK_RATE as u32,
        buffer_size: BufferSize::Default,
    };

    let mut synth = Synth::new();

    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [f32], _| {
                for frame in data.chunks_mut(2) {
                    synth.write("freq", &((440. / 24_000.0 * MuValue::MAX as f32) as MuValue));
                    synth.write("amp", &((0.30 * MuValue::MAX as f32) as MuValue));
                    synth.tick(1);
                    let value = synth.read("out").last().unwrap();
                    let v = (*value as f32 - 32768.0) / 32768.0;
                    frame[0] = v;
                    frame[1] = v;
                }
            },
            |err| eprintln!("audio error: {err}"),
            None,
        )
        .expect("failed to build stream");

    stream.play().unwrap();

    loop {
        std::thread::park();
    }
}
