// chip-8 emülatörü 

pub mod cpu;
pub mod driver;
pub mod memory;
pub mod font;

extern crate sdl2;
extern crate rand;

use std::thread;
use std::time::Duration;
use std::env;

use driver::{DisplayDriver, AudioDriver, InputDriver, CartridgeDriver};
use cpu::*;
// file dialog için native file dialog kullanıldı.
use nfd2::Response;

fn main() {
    let sleep_duration = Duration::from_millis(2);

    let sdl_context = sdl2::init().unwrap();

    let args: Vec<String> = env::args().collect();
    let cartridge_filename: String = if args.len() > 1 {
        args[1].clone()
    } else {
        args[0].clone()
    };

    let cartridge_driver = CartridgeDriver::new(&cartridge_filename);
    let audio_driver = AudioDriver::new(&sdl_context);
    let mut display_driver = DisplayDriver::new(&sdl_context);
    let mut input_driver = InputDriver::new(&sdl_context);
    let mut cpu = Cpu::new();

    // if no rom is provided, open a file dialog
    if cartridge_filename == args[0] {
        let result = nfd2::open_file_dialog(None, None).expect("Error while opening file dialog");

        match result {
            Response::Okay(file_path) => {
                let cartridge_driver = CartridgeDriver::new(&file_path.to_string_lossy());
                cpu.load(&cartridge_driver.rom);
            },
            Response::OkayMultiple(_) => {
                panic!("Multiple files selected");
            },
            Response::Cancel => {
                panic!("User canceled");
            }
        }
    } else {
        cpu.load(&cartridge_driver.rom);
    }

    while let Ok(keypad) = input_driver.poll() {

        let output = cpu.tick(keypad);

        if output.vram_changed {
            display_driver.draw(&output.vram);
        }

        if output.beep {
            audio_driver.start();
        } else {
            audio_driver.stop();
        }

        thread::sleep(sleep_duration);
    }
}
// run the program with cargo run --release <rom>
