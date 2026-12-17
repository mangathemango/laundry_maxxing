#[cfg(target_os = "linux")]
use std::time::Duration;
#[cfg(target_os = "linux")]
use chrono::Local;
#[cfg(target_os = "linux")]
use colored_text::{self, Colorize};
#[cfg(target_os = "linux")]
use laundry_maxxing::laundry::LaundryMachine;
#[cfg(target_os = "linux")]
use rppal::gpio::{Gpio, OutputPin};

#[cfg(target_os = "linux")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", "Welcone to laundry maxxer".yellow());
    println!("{}: machine is free to use", "O".green());
    println!("{}: machine is in use (not available)", "X".red());
    println!("?: an error happened (check internet connection/turn off VPN)");

    let gpio = Gpio::new()?;
    let mut leds: Vec<OutputPin> = LaundryMachine::all()
        .iter()
        .map(|&machine| gpio.get(gpio_pin(machine)).map(|pin| pin.into_output_low()))
        .collect::<Result<_, _>>()?;

    let client = reqwest::Client::builder().no_proxy().build()?;
    loop {
        let local_time = Local::now().format("%T");
        print!("[{}] ", local_time.blue());
        print!("{} ", "(Washers)".yellow());
        for (&machine, led) in LaundryMachine::all().iter().zip(&mut leds) {
            // Add space before dryer
            if machine == LaundryMachine::Dryer {
                print!("{}", "  (Dryer) ".yellow());
            }

            match machine.check_availability(&client).await {
                Ok(is_free) => {
                    if is_free {
                        led.set_high();
                        print!("{}", "O".green())
                    } else {
                        led.set_low();
                        print!("{}", "X".red())
                    }
                }
                Err(error) => {
                    led.set_low();
                    print!("?");
                    eprintln!("\nFailed to check {machine:?}: {error}");
                }
            }
        }
        println!();
        tokio::time::sleep(Duration::from_secs(10)).await;
    }
}

#[cfg(target_os = "linux")]
fn gpio_pin(machine: LaundryMachine) -> u8 {
    match machine {
        LaundryMachine::Washer1 => 0,
        LaundryMachine::Washer2 => 5,
        LaundryMachine::Washer3 => 6,
        LaundryMachine::Washer4 => 13,
        LaundryMachine::Washer5 => 19,
        LaundryMachine::Dryer => 26,
    }
}

#[cfg(not(target_os = "linux"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    Err("led_display requires Linux on a Raspberry Pi".into())
}
