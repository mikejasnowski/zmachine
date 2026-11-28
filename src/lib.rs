/**
 * Main machine structure
 */

use std::io::{Read};
use std::fs::{File};
use std::mem;

use bytemuck::{Pod, Zeroable};


pub struct ZMachine {
    story_file: String,
    memory: Memory,
    processor: Processor,
    pc: PC,
}

impl ZMachine{
    pub fn new(story_file: String) -> ZMachine {
        // Initialize with empties for now
        let memory = Memory::default();
        let pc = PC::new();
        let processor = Processor::new();
        ZMachine{story_file, memory, processor, pc}
    }

    pub fn run_story(&mut self) {
        // Load memory
        self.memory = self.load_story();
    }

    /*
    * Loads a story file into memory
    */
    pub fn load_story(&self) -> Memory {

        println!("Loading Story: {}", self.story_file);

        // Read and construct header, memory and initial PC

        let header = Header::new().header_from_file(self.story_file.clone()).unwrap();
        // header.header_from_file(self.story_file.clone());

        println!("Story file loaded: {}", self.story_file);

        Memory{ header }
    }
}

/**
 * Core structures of the Z-Machine 
 **/

 // .z(x) files 64 bytes
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Pod, Zeroable)]
 pub struct Header {
    version: u8, // 1 byte
    flags1: [u8; 3], // 3 bytes
    base_hi_mem : [u8; 2],
    initial_pc: [u8; 2],
    dict_location: [u8; 2],
    obj_table_location: [u8; 2],
    global_var_table_location: [u8; 2],
    base_static_mem: [u8; 2],
    flags2: [u8; 10],
    abbrev_table_location: [u8; 2],
    length_of_file: [u8; 2], // length of story file
    checksum: [u8; 2],
    interpreter_num: [u8; 1],
    interpreter_version: [u8; 1],
    screen_height: u8,
    screen_width: u8,
    screen_width_units: [u8; 2],
    screen_height_unites: [u8; 2],
    font_width_units: u8,
    font_height_units: u8,
    routine_offsets: [u8; 2],
    static_string_offsets: [u8; 2],
    default_background_color: u8,
    default_foreground_color: u8,
    addr_terminating_char_table: [u8; 2],
    total_width_pixels: [u8; 2],
    standard_revision: [u8; 2],
    alphabet_table_addr: [u8; 2],
    header_ext_table_addr: [u8; 2],
    unused: [u8; 6]
 }

 impl Header {
    pub fn new() -> Header {
        // defaults for now
        Header::default()
    }

    // TODO: Needs FileNotFound handling
    // TODO: Needs to Return the actual result
    pub fn header_from_file(self, story_file: String) -> std::io::Result<Header> {
        let mut file = File::open(story_file.to_string())?;
        let mut buffer = [0u8; mem::size_of::<Header>()];
        file.read_exact(&mut buffer)?;

        let record: Header = bytemuck::cast(buffer);
        println!("{:?}", record);
        Ok(record)
    }
 }

 #[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_size() {
        // 64 is expected size
        assert_eq!(mem::size_of::<Header>(), 64);
    }

    #[test]
    fn story_version() {
        let zm = ZMachine::new("./resources/HelloWorld.z8".to_string());
        let mem = zm.load_story();
        assert_eq!(mem.header.version, 8);
    }
}

// Holds story file including: global variables, object tree, current routine and additional
#[derive(Default)]
pub struct Memory {
    header: Header,
}

impl Memory {
    pub fn new(header: Header) -> Memory {
        Memory {
            header
        }
    }
}

// Routine last executed
// Not stored in memory
pub struct Stack {

}

impl Stack {
    pub fn new() -> Stack {
        Stack {}
    }
}

// Instruction Processor
// Local variable values
// Temporary storage
//
// Interacts with PC and Memory
pub struct Processor {

}

impl Processor {
    pub fn new() -> Processor {
        Processor {}
    }
}

// Program Counter, interactions with Memory
// Not stored in memory
pub struct PC {

}

impl PC {
    pub fn new() -> PC {
        PC {}
    }
}