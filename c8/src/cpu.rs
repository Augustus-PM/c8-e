// chip-8 cpu

use font::FONT_SET;
use memory::*;
use rand;
use crate::{memory, font};

const OPCODE_SIZE: usize = 2; // 2 byte'lık opcode'lar olduğu için 

pub struct Cpu {
    vram: [[u8; CHIP8_WIDTH]; CHIP8_HEIGHT],
    vram_changed: bool,
    ram: [u8; CHIP8_MEMORY_SIZE],
    stack: [usize; 16],
    v: [u8; 16],
    i: usize,
    pc: usize,
    sp: usize,
    delay_timer: u8,
    sound_timer: u8,
    keypad: [bool; 16],
    keypad_waiting: bool,
    keypad_register: usize,
}

// output
pub struct OutputState {
    pub vram: [[u8; CHIP8_WIDTH]; CHIP8_HEIGHT],
    pub vram_changed: bool,
    pub beep: bool,
}

// program counter
enum PC {
    Next,
    Skip,
    Jump(usize),
}

impl PC {
    fn skip_if(condition: bool) -> PC {
        if condition {
            PC::Skip
        } else {
            PC::Next
        }
    }
}

// şimdi de cpu'nun instruction set'ini yazalım
impl Cpu {
    pub fn new() -> Self {
        let mut ram = [0; CHIP8_MEMORY_SIZE];
        // font set'i belleğe yükle
        for (i, &byte) in FONT_SET.iter().enumerate() {
            ram[i] = byte;
        }

        Self {
            vram: [[0; CHIP8_WIDTH]; CHIP8_HEIGHT],
            vram_changed: false,
            ram,
            stack: [0; 16],
            v: [0; 16],
            i: 0,
            pc: 0x200,
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
            keypad: [false; 16],
            keypad_waiting: false,
            keypad_register: 0,
        }
    }

    pub fn load(&mut self, data: &[u8]) {
        // CHIP8_MEMORY_SIZE sabitini CHIP8_MEMORY_SIZE + EXTRA_MEMORY_SIZE olarak değiştirdim.
        // bu sayede programın çalışması için gerekli olan minimum memory miktarıdır. bu memory'nin ilk 512 byte'ı chip-8 in kendisidir.
        // ekstra bir memory alanı ekledim. chip-8 512 byte'lık memory alanını kullanırken, ekstra memory alanını kullanmak isteyen programlar için özel koşullar ekledim.
        for (i, &byte) in data.iter().enumerate() {
            let addr = 0x200 + i;
            if addr < self.ram.len() {
                self.ram[addr] = byte;
            }
        }
    }

    pub fn tick(&mut self, keypad: [bool; 16]) -> OutputState {
        self.keypad = keypad;
        self.vram_changed = false;

        if self.keypad_waiting {
            for i in 0..keypad.len() {
                if keypad[i] {
                    self.keypad_waiting = false;
                    self.v[self.keypad_register] = i as u8;
                    break;
                }
            }
        } else {
            if self.delay_timer > 0 {
                self.delay_timer -= 1
            }
            if self.sound_timer > 0 {
                self.sound_timer -= 1
            }
            let opcode = self.get_opcode();
            self.run_opcode(opcode);
        }

        OutputState {
            vram: self.vram,
            vram_changed: self.vram_changed,
            beep: self.sound_timer > 0,
        }
    }

    fn get_opcode(&self) -> u16 {
        (self.ram[self.pc] as u16) << 8 | (self.ram[self.pc + 1] as u16)
    }

    fn run_opcode(&mut self, opcode: u16) {
        let nibbles = (
            (opcode & 0xF000) >> 12 as u8,
            (opcode & 0x0F00) >> 8 as u8,
            (opcode & 0x00F0) >> 4 as u8,
            (opcode & 0x000F) as u8,
        );
        let nnn = (opcode & 0x0FFF) as usize;
        let kk = (opcode & 0x00FF) as u8;
        let x = nibbles.1 as usize;
        let y = nibbles.2 as usize;
        let n = nibbles.3 as usize;

        let pc_change = match nibbles {
            (0x0, 0x0, 0xE, 0x0) => self.op_00e0(),
            (0x0, 0x0, 0xE, 0xE) => self.op_00ee(),
            (0x1, _, _, _) => self.op_1nnn(nnn),
            (0x2, _, _, _) => self.op_2nnn(nnn),
            (0x3, _, _, _) => self.op_3xkk(x, kk),
            (0x4, _, _, _) => self.op_4xkk(x, kk),
            (0x5, _, _, 0x0) => self.op_5xy0(x, y),
            (0x6, _, _, _) => self.op_6xkk(x, kk),
            (0x7, _, _, _) => self.op_7xkk(x, kk),
            (0x8, _, _, 0x0) => self.op_8xy0(x, y),
            (0x8, _, _, 0x1) => self.op_8xy1(x, y),
            (0x8, _, _, 0x2) => self.op_8xy2(x, y),
            (0x8, _, _, 0x3) => self.op_8xy3(x, y),
            (0x8, _, _, 0x4) => self.op_8xy4(x, y),
            (0x8, _, _, 0x5) => self.op_8xy5(x, y),
            (0x8, _, _, 0x6) => self.op_8xy6(x),
            (0x8, _, _, 0x7) => self.op_8xy7(x, y),
            (0x8, _, _, 0xE) => self.op_8xye(x),
            (0x9, _, _, 0x0) => self.op_9xy0(x, y),
            (0xA, _, _, _) => self.op_annn(nnn),
            (0xB, _, _, _) => self.op_bnnn(nnn),
            (0xC, _, _, _) => self.op_cxkk(x, kk),
            (0xD, _, _, _) => self.op_dxyn(x, y, n),
            (0xE, _, 0x9, 0xE) => self.op_ex9e(x),
            (0xE, _, 0xA, 0x1) => self.op_exa1(x),
            (0xF, _, 0x0, 0x7) => self.op_fx07(x),
            (0xF, _, 0x0, 0xA) => self.op_fx0a(x),
            (0xF, _, 0x1, 0x5) => self.op_fx15(x),
            (0xF, _, 0x1, 0x8) => self.op_fx18(x),
            (0xF, _, 0x1, 0xE) => self.op_fx1e(x),
            (0xF, _, 0x2, 0x9) => self.op_fx29(x),
            (0xF, _, 0x3, 0x3) => self.op_fx33(x),
            (0xF, _, 0x5, 0x5) => self.op_fx55(x),
            (0xF, _, 0x6, 0x5) => self.op_fx65(x),
            _ => PC::Next,
        };

        match pc_change {
            PC::Next => self.pc += OPCODE_SIZE,
            PC::Skip => self.pc += OPCODE_SIZE * 2,
            PC::Jump(addr) => self.pc = addr,
        }
    }

    fn op_00e0(&mut self) -> PC {
        for y in 0..self.vram.len() {
            for x in 0..self.vram[y].len() {
                self.vram[y][x] = 0;
            }
        }
        self.vram_changed = true;
        PC::Next
    }

    fn op_00ee(&mut self) -> PC {
        self.sp -= 1;
        PC::Jump(self.stack[self.sp])
    }

    fn op_1nnn(&mut self, nnn: usize) -> PC {
        PC::Jump(nnn)
    }

    fn op_2nnn(&mut self, nnn: usize) -> PC {
        self.stack[self.sp] = self.pc + OPCODE_SIZE;
        self.sp += 1;
        PC::Jump(nnn)
    }

    fn op_3xkk(&mut self, x: usize, kk: u8) -> PC {
        PC::skip_if(self.v[x] == kk)
    }

    fn op_4xkk(&mut self, x: usize, kk: u8) -> PC {
        PC::skip_if(self.v[x] != kk)
    }

    fn op_5xy0(&mut self, x: usize, y: usize) -> PC {
        PC::skip_if(self.v[x] == self.v[y])
    }

    fn op_6xkk(&mut self, x: usize, kk: u8) -> PC {
        self.v[x] = kk;
        PC::Next
    }

    fn op_7xkk(&mut self, x: usize, kk: u8) -> PC {
        self.v[x] = self.v[x].wrapping_add(kk);
        PC::Next
    }

    fn op_8xy0(&mut self, x: usize, y: usize) -> PC {
        self.v[x] = self.v[y];
        PC::Next
    }

    fn op_8xy1(&mut self, x: usize, y: usize) -> PC {
        self.v[x] |= self.v[y];
        PC::Next
    }

    fn op_8xy2(&mut self, x: usize, y: usize) -> PC {
        self.v[x] &= self.v[y];
        PC::Next
    }

    fn op_8xy3(&mut self, x: usize, y: usize) -> PC {
        self.v[x] ^= self.v[y];
        PC::Next
    }

    fn op_8xy4(&mut self, x: usize, y: usize) -> PC {
        let (res, overflow) = self.v[x].overflowing_add(self.v[y]);
        self.v[x] = res;
        self.v[0xF] = overflow as u8;
        PC::Next
    }

    fn op_8xy5(&mut self, x: usize, y: usize) -> PC {
        let (res, overflow) = self.v[x].overflowing_sub(self.v[y]);
        self.v[x] = res;
        self.v[0xF] = !overflow as u8;
        PC::Next
    }

    fn op_8xy6(&mut self, x: usize) -> PC {
        self.v[0xF] = self.v[x] & 0x1;
        self.v[x] >>= 1;
        PC::Next
    }

    fn op_8xy7(&mut self, x: usize, y: usize) -> PC {
        let (res, overflow) = self.v[y].overflowing_sub(self.v[x]);
        self.v[x] = res;
        self.v[0xF] = !overflow as u8;
        PC::Next
    }

    fn op_8xye(&mut self, x: usize) -> PC {
        self.v[0xF] = self.v[x] >> 7;
        self.v[x] <<= 1;
        PC::Next
    }

    fn op_9xy0(&mut self, x: usize, y: usize) -> PC {
        PC::skip_if(self.v[x] != self.v[y])
    }

    fn op_annn(&mut self, nnn: usize) -> PC {
        self.i = nnn;
        PC::Next
    }

    fn op_bnnn(&mut self, nnn: usize) -> PC {
        PC::Jump(nnn + self.v[0] as usize)
    }

    fn op_cxkk(&mut self, x: usize, kk: u8) -> PC {
        self.v[x] = rand::random::<u8>() & kk;
        PC::Next
    }

    fn op_dxyn(&mut self, x: usize, y: usize, n: usize) -> PC {
        self.v[0xF] = 0;
        for byte in 0..n {
            let y = (self.v[y] as usize + byte) % CHIP8_HEIGHT;
            for bit in 0..8 {
                let x = (self.v[x] as usize + bit) % CHIP8_WIDTH;
                let color = (self.ram[self.i + byte] >> (7 - bit)) & 0x1;
                self.v[0xF] |= color & self.vram[y][x];
                self.vram[y][x] ^= color;
            }
        }
        self.vram_changed = true;
        PC::Next
    }

    fn op_ex9e(&mut self, x: usize) -> PC {
        PC::skip_if(self.keypad[self.v[x] as usize])
    }

    fn op_exa1(&mut self, x: usize) -> PC {
        PC::skip_if(!self.keypad[self.v[x] as usize])
    }

    fn op_fx07(&mut self, x: usize) -> PC {
        self.v[x] = self.delay_timer;
        PC::Next
    }

    fn op_fx0a(&mut self, x: usize) -> PC {
        self.keypad_waiting = true;
        self.keypad_register = x;
        PC::Next
    }

    fn op_fx15(&mut self, x: usize) -> PC {
        self.delay_timer = self.v[x];
        PC::Next
    }

    fn op_fx18(&mut self, x: usize) -> PC {
        self.sound_timer = self.v[x];
        PC::Next
    }

    fn op_fx1e(&mut self, x: usize) -> PC {
        self.i += self.v[x] as usize;
        PC::Next
    }

    fn op_fx29(&mut self, x: usize) -> PC {
        self.i = self.v[x] as usize * 5;
        PC::Next
    }

    fn op_fx33(&mut self, x: usize) -> PC {
        self.ram[self.i] = self.v[x] / 100;
        self.ram[self.i + 1] = (self.v[x] / 10) % 10;
        self.ram[self.i + 2] = self.v[x] % 10;
        PC::Next
    }

    fn op_fx55(&mut self, x: usize) -> PC {
        for i in 0..=x {
            self.ram[self.i + i] = self.v[i];
        }
        PC::Next
    }

    fn op_fx65(&mut self, x: usize) -> PC {
        for i in 0..=x {
            self.v[i] = self.ram[self.i + i];
        }
        PC::Next
    }
}

#[cfg(test)]
#[path = "./processor_test.rs"]
mod processor_test;
