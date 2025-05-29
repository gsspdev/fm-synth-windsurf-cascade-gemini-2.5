use rodio::{OutputStream, Sink, Source};
use std::io::{self, BufRead};

mod envelope;
mod oscillator;

use crate::oscillator::{FmOscillator, Waveform};

fn main() {
    let (_stream, stream_handle) = OutputStream::try_default().unwrap();
    let sample_rate = 44100;

    // --- Oscillator Presets ---
    let preset1_sine_sine = FmOscillator::new(
        sample_rate, Waveform::Sine, Waveform::Sine,
        220.0, 440.0, 2.0, // C:A3, M:A4, MI:2
        0.01, 0.3, 0.5, 0.4 // A,D,S,R
    );

    let preset2_sine_square = FmOscillator::new(
        sample_rate, Waveform::Sine, Waveform::Square,
        220.0, 660.0, 10.0, // C:A3, M:E5, MI:10 (Bell-like)
        0.01, 0.3, 0.0, 0.3 // A,D,S,R (Percussive)
    );

    let preset3_saw_tri = FmOscillator::new(
        sample_rate, Waveform::Sawtooth, Waveform::Triangle,
        110.0, 55.0, 2.0, // C:A2, M:A1, MI:2 (Bass/Grit)
        0.05, 0.4, 0.7, 0.6 // A,D,S,R
    );

    println!("FM Synthesizer Ready!");

    let stdin = io::stdin();
    loop {
        println!("\nChoose a sound to play:");
        println!("  1: Sine / Sine (Classic FM)");
        println!("  2: Sine / Square (Bell-like)");
        println!("  3: Sawtooth / Triangle (Bass/Grit)");
        println!("  q: Quit");
        print!("Enter your choice: ");
        io::Write::flush(&mut io::stdout()).unwrap(); // Ensure prompt is shown before input

        let mut input = String::new();
        if stdin.lock().read_line(&mut input).is_err() {
            println!("Error reading input. Exiting.");
            break;
        }

        match input.trim() {
            "1" => {
                let mut osc_instance = preset1_sine_sine.clone();
                osc_instance.trigger();
                let sink = Sink::try_new(&stream_handle).unwrap();
                sink.append(osc_instance.amplify(0.20));
                sink.detach();
                println!("Playing: Sine / Sine");
            }
            "2" => {
                let mut osc_instance = preset2_sine_square.clone();
                osc_instance.trigger();
                let sink = Sink::try_new(&stream_handle).unwrap();
                sink.append(osc_instance.amplify(0.15));
                sink.detach();
                println!("Playing: Sine / Square");
            }
            "3" => {
                let mut osc_instance = preset3_saw_tri.clone();
                osc_instance.trigger();
                let sink = Sink::try_new(&stream_handle).unwrap();
                sink.append(osc_instance.amplify(0.10)); // Saw/Tri can be louder
                sink.detach();
                println!("Playing: Sawtooth / Triangle");
            }
            "q" | "Q" => {
                println!("Exiting...");
                break;
            }
            _ => {
                println!("Invalid choice. Please enter a number (1-3) or 'q'.");
            }
        }
    }
}
