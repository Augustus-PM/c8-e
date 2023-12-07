use super::*;
const START_PC: usize = 0xF00;
const NEXT_PC: usize = START_PC + OPCODE_SIZE;
//const SKIPPED_PC: usize = START_PC + (2 * OPCODE_SIZE);
fn build_cpu() -> Cpu {
    let mut cpu = Cpu::new();
    cpu.pc = START_PC;
    cpu.v = [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7];
    cpu
}
#[test]
fn test_initial_state() {
    let cpu = Cpu::new();
    assert_eq!(cpu.pc, 0x200);
    assert_eq!(cpu.sp, 0);
    assert_eq!(cpu.stack, [0; 16]);
    // First char in font: 0
    assert_eq!(cpu.ram[0..5], [0xF0, 0x90, 0x90, 0x90, 0xF0]);
    // Last char in font: F
    assert_eq!(
        cpu.ram[FONT_SET.len() - 5..FONT_SET.len()],
        [0xF0, 0x80, 0xF0, 0x80, 0x80]
    );


}
#[test]
fn test_load_data() {
    let mut cpu = Cpu::new();
    cpu.load(&[1, 2, 3, 4, 5]);
    assert_eq!(cpu.ram[0x200], 1);
    assert_eq!(cpu.ram[0x201], 2);
    assert_eq!(cpu.ram[0x202], 3);
}

// CLS
#[test]
fn test_op_00e0() {
    let mut cpu = build_cpu();
    cpu.vram = [[128; CHIP8_WIDTH]; CHIP8_HEIGHT];
    cpu.run_opcode(0x00e0);

    for y in 0..CHIP8_HEIGHT {
        for x in 0..CHIP8_WIDTH {
            assert_eq!(cpu.vram[y][x], 0);
        }
    }
    assert_eq!(cpu.pc, NEXT_PC);
}
