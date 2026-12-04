/**
 * Main machine structure
 */

use std::io::{Read};
use std::fs::{File};
use std::mem;

use bytemuck::{Pod, Zeroable};


/**
 * numbers: A byte (8 bits), a word (2 bytes, 16 bits)<--first byte is most significant
 *
 **/
pub struct ZMachine {
    story_file: String,
    memory: Memory,
    processor: Processor,
    pc: PC, // Needs to resolve to x6 in header where main routine and initial PC are stored
    global_variables: GlobalVariables,
}

impl ZMachine{
    pub fn new(story_file: String) -> ZMachine {
        // Initialize with empties for now
        let memory = Memory::default();
        let pc = PC::default();
        let processor = Processor::default();
        let global_variables = GlobalVariables::default();
        ZMachine{story_file, memory, processor, pc, global_variables}
    }

    pub fn run_story(&mut self) {
        // Load memory
        self.memory = self.load_story();
        // Load initial PC
        self.pc = PC::new(self.memory.header.initial_pc);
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
    base_hi_mem : u16,
    initial_pc: u16,
    dict_location: u16,
    obj_table_location: u16,
    global_var_table_location: u16,
    base_static_mem: u16,
    flags2: [u8; 10],
    abbrev_table_location: u16,
    length_of_file: u16, // length of story file
    checksum: u16,
    interpreter_num: u8,
    interpreter_version: u8,
    screen_height: u8,
    screen_width: u8,
    screen_width_units: u16,
    screen_height_unites: u16,
    font_width_units: u8,
    font_height_units: u8,
    routine_offsets: u16,
    static_string_offsets: u16,
    default_background_color: u8,
    default_foreground_color: u8,
    addr_terminating_char_table: u16,
    total_width_pixels: u16,
    standard_revision: u16,
    alphabet_table_addr: u16,
    header_ext_table_addr: u16,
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

    #[test]
    fn initial_pc(){
        let zm = ZMachine::new("./resources/HelloWorld.z8".to_string());
        let mem = zm.load_story();
        assert_eq!(mem.header.initial_pc, 47505);
    }
}

// Holds story file including: global variables, object tree, current routine and additional
#[derive(Default)]
pub struct Memory {
    header: Header,
    //@TODO - Need rest of memory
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
#[derive(Default)]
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
#[derive(Default)]
pub struct Processor {

}

impl Processor {
    pub fn new() -> Processor {
        Processor {}
    }
}

// Program Counter, interactions with Memory
// Not stored in memory
#[derive(Default)]
pub struct PC {
    value: u16,
}

impl PC {
    pub fn new(value: u16) -> PC {
        PC {
            value
        }
    }
}

// Global variable table
#[derive(Default)]
pub struct GlobalVariables {

}

impl GlobalVariables {
    pub fn new() -> GlobalVariables {
        GlobalVariables {}
    }
}