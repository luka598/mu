use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, StreamConfig};
use mu_lib::common::{DeviceInterface, MuValue, TICK_RATE, audioi16_to_mu, mu_to_audiof32};
use mu_lib::modules::recording;
use mu_lib::modules::synth::Synth;

fn main() {
    let device = cpal::default_host().default_output_device().expect("no output device");

    let config = StreamConfig {
        channels: 2,
        sample_rate: TICK_RATE as u32,
        buffer_size: BufferSize::Default,
    };

    let mut reader = hound::WavReader::open("sample.wav").unwrap();
    let samples: Vec<i16> = reader.samples().map(|x| x.unwrap()).collect();
    println!(" >> {:?}", samples);

    let mut sample = recording::Recording::new();    
    sample.write("in_time", &0);

    for chunk in samples.chunks(1000) {
        sample.write("in_recording", &1);
        for x in chunk {
            sample.write("in_audio", &audioi16_to_mu(*x));
        };
        sample.tick(1000);
    }
    sample.write("in_time", &1);
    sample.tick(1);
    sample.write("in_time", &0);
    sample.write("in_recording", &0);
    let mut synth = Synth::new();

    let mut buffer: Vec<u16> = vec![];
    let mut ptr: usize = 0;

    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [f32], _| {
                for frame in data.chunks_mut(2) {
                    if ptr >= buffer.len(){
                        sample.tick(1000);
                        buffer = sample.read_buf("out_audio").to_owned();
                        ptr = 0;
                    }
                    synth.write("freq", &((440. / 24_000.0 * MuValue::MAX as f32) as MuValue));
                    synth.write("amp", &((0.30 * MuValue::MAX as f32) as MuValue));
                    synth.tick(1);
                    let v1 = mu_to_audiof32(*synth.read("out"));

                    let v2 = mu_to_audiof32(*buffer.get(ptr).unwrap_or(&16000u16));
                    ptr += 1;

                    frame[0] = v1;
                    frame[1] = v2;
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
