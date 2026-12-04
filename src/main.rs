
// @Todo: Review package scoping, modules later
use zmachine::ZMachine;
use std::env;

fn main() {
    println!("Z-Machine!");

    // Command-Line arguments
    let args: Vec<String> = env::args().collect();

    // @Todo: Review self vs associated methods
    let mut zm = ZMachine::new(args[1].clone());
    // zm.load_story();
    // This should result in a loop or until the story is exited, see 5.4 Main Routine
    // See: https://zspec.jaredreisinger.com/05-routines
    zm.run_story(); 
}

