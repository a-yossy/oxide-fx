use oxide_fx_dsp::Gain;

fn main() {
    let gain = Gain::new(2.0);

    let mut buffer = [0.0_f32, 0.1, 0.2, 0.3, -0.1, -0.2, -0.3];

    println!("oxide-fx");
    println!("Input:  {buffer:?}");

    gain.process_block(&mut buffer);

    println!("Output: {buffer:?}");
}
