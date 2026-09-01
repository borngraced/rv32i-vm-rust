#![allow(clippy::too_many_arguments)]
#![allow(clippy::nursery::needless_type_cast)]

pub mod instr;
use instr::*;
pub mod opcode;
use opcode::*;
pub mod register;

use elf::{ElfBytes, abi::PT_LOAD, endian::LittleEndian, segment::ProgramHeader};
use std::{any::Any, env::args, path::PathBuf, str::FromStr, thread::sleep, time::Duration};

const ADDRESS_SPACE: usize = (1_usize << 32) - 1;

type ADDRESS = [u8; 4];

fn main() {
    let mut ags = args();
    let path = PathBuf::from_str(&ags.nth(1).expect("expect a valid file path"))
        .expect("invalid file path");

    let mut vm = VM::new(&path);

    loop {
        let instr = vm.fetch();
        let (opcode, instr) = vm.decode(instr);
        // println!("{:x?}, {:?}", opcode, instr);
        vm.execute(opcode, instr);
        // sleep(Duration::from_secs(1));
    }
}

struct VM {
    memory: Vec<u8>,
    register: [u32; 31],
    pc: u32,
}

impl VM {
    fn new(path: &PathBuf) -> Self {
        let buf = std::fs::read(path).expect("unable to read executable");
        let image = ElfBytes::<LittleEndian>::minimal_parse(buf.as_slice())
            .expect("couldn't read elf image");

        let pheader = image.segments();
        let section_header = image.section_header_by_name(".text").unwrap().unwrap();
        let text_section_data = image.section_data(&section_header).unwrap();

        let load_phdrs = image
            .segments()
            .unwrap()
            .iter()
            .filter(|phdr| phdr.p_type == PT_LOAD)
            .collect::<Vec<_>>();

        // println!(
        //     "{:?}\n{:?}\n{:?}\n{:?}",
        //     load_phdr,
        //     image.section_data(&section_header),
        //     section_header,
        //     text_section_data.1
        // );

        Self {
            memory: text_section_data.0.to_vec(),
            register: [0; 31],
            pc: image.ehdr.e_entry as u32,
        }
    }

    fn read_memory(&self, addr: u32) -> u32 {
        let addr = addr as usize;
        let mut data: u32 = self.memory[addr + 3] as u32;
        data <<= 8;
        data |= self.memory[addr + 2] as u32;
        data <<= 8;
        data |= self.memory[addr + 1] as u32;
        data <<= 8;
        data |= self.memory[addr + 0] as u32;

        data
    }

    fn write_memory(&mut self, addr: u32, value: u32) {
        let addr = addr.to_le_bytes();
        let value = value.to_le_bytes();
        self.memory[addr[0] as usize] = value[0];
        self.memory[addr[1] as usize] = value[1];
        self.memory[addr[2] as usize] = value[2];
        self.memory[addr[3] as usize] = value[3];
    }

    fn update_pc(&mut self) {
        self.pc += 4;
    }

    fn fetch(&self) -> u32 {
        self.read_memory(self.pc)
    }

    fn decode(&self, i: u32) -> (Opcode, BaseInstr) {
        let op_code = Opcode::from(i & 0x7F);
        let instr = BaseInstr::new(&op_code, i);

        (op_code, instr)
    }

    fn panic_if_addr_is_unaligned(&self, addr: u32, boundary: u32) {
        if addr & (boundary as u32 - 1) != 0 {
            panic!("unaligned memory access")
        }
    }

    fn execute(&mut self, opcode: Opcode, instr: BaseInstr) {
        match instr {
            BaseInstr::Rtype(r) => {
                let rd = r.rd() as usize;
                let rs1 = self.register[r.rs1() as usize];
                let rs2 = self.register[r.rs2() as usize];

                match (r.func7(), r.func3()) {
                    // ADD
                    (0x0, 0x0) => {
                        self.register[rd] = rs1 + rs2;
                        println!("ADD {:x}, {:x}, {:x}", r.rd(), r.rs1(), r.rs2());
                    }
                    // SUB
                    (0x40, 0x0) => {
                        self.register[rd] = rs1 - rs2;
                        println!("SUB {:x}, {:x}, {:x}", r.rd(), r.rs1(), r.rs2());
                    }
                    // SLL
                    (0x0, 0x1) => {
                        self.register[rd] = rs1 << rs2;
                        println!("SLL {:x}, {:x}, {:x}", r.rd(), r.rs1(), r.rs2());
                    }
                    // SLT
                    (0x0, 0x2) => {
                        if rs1 < rs2 {
                            self.register[rd] = 1;
                        } else {
                            self.register[rd] = 0;
                        }
                        println!("SLT {:x}, {:x}, {:x}", r.rd(), r.rs1(), r.rs2());
                    }
                    // SLTU
                    (0x0, 0x3) => {
                        if sext(rs1, 5) < sext(rs2, 5) {
                            self.register[rd] = 1;
                        } else {
                            self.register[rd] = 0;
                        }
                        println!("SLTU {:x}, {:x}, {:x}", r.rd(), r.rs1(), sext(rs2, 5));
                    }
                    // XOR
                    (0x0, 0x4) => {
                        self.register[rd] = rs1 ^ rs2;
                        println!("SLTU {:x}, {:x}, {:x}", r.rd(), r.rs1(), r.rs2());
                    }
                    // SRL
                    (0x0, 0x5) => {
                        self.register[rd] = rs1 >> rs2;
                        println!("SRL {:x}, {:}, {:x}", r.rd(), r.rs1(), r.rs2());
                    }
                    // SRA
                    (0x40, 0x5) => {
                        if (rs1 >> 31) & 1 == 1 {
                            self.register[rd] = (rs1 >> rs2) | (-1 << (32 - rs1 as i32)) as u32;
                        } else {
                            self.register[rd] = rs1 >> rs2;
                        }
                        println!("SRA {:x}, {:}, {:}", r.rd(), r.rs1(), rs2);
                    }
                    // OR
                    (0x0, 0x6) => {
                        self.register[rd] = rs1 | rs2;
                        println!("OR {:x}, {:}, {:}", r.rd(), r.rs1(), r.rs2());
                    }
                    // AND
                    (0x0, 0x7) => {
                        self.register[rd] = rs1 & rs2;
                        println!("AND {:x}, {:x}, {:x}", r.rd(), r.rs1(), r.rs2());
                    }
                    _ => unimplemented!("coming soon D:"),
                }
                self.update_pc();
            }
            BaseInstr::Itype(i) => {
                let rd = i.rd() as usize;
                let rs1 = i.rs1() as usize;
                let imm = sext(i.imm11_0(), 12);
                match (opcode, i.func3()) {
                    // ADDI
                    (Opcode::OpImm, 0x0) => {
                        self.register[rd] = self.register[rs1].wrapping_add_signed(imm);
                        println!("ADDI {:x}, {:x}, {}", i.rd(), i.rs1(), imm);
                    }
                    // SLTI .. SLTIU
                    (Opcode::OpImm, 0x2 | 0x3) => {
                        if (self.register[rs1] as i32) < imm {
                            self.register[rd] = 1;
                        } else {
                            self.register[rd] = 0;
                        }
                        println!("SLTI(U) {:x}, {:x}, {}", i.rd(), i.rs1(), imm);
                    }
                    // SLLI .. SLLIU
                    (Opcode::OpImm, 0x1) => {
                        self.register[rd] = self.register[rs1] << imm;
                        println!("SLLII(U) {:x}, {:x}, {}", i.rd(), i.rs1(), imm);
                    }
                    // XORI
                    (Opcode::OpImm, 0x4) => {
                        self.register[rd] = (self.register[rs1] as i32 ^ imm) as u32;
                        println!("XORI {:x}, {:x}, {}", i.rd(), i.rs1(), imm);
                    }
                    // ORI
                    (Opcode::OpImm, 0x6) => {
                        self.register[rd] = (self.register[rs1] as i32 | imm) as u32;
                        println!("ORI {}, {:x}, {:x}", i.rd(), i.rs1(), imm);
                    }
                    // ANDI
                    (Opcode::OpImm, 0x7) => {
                        self.register[rd] = (self.register[rs1] as i32 & imm) as u32;
                        println!("ANDI {:x}, {:x}, {:x}", i.rd(), i.rs1(), imm);
                    }

                    // LOAD BYTE
                    (Opcode::Load, 0x0) => {
                        if i.rd() == 0 {
                            panic!("can't load x0");
                        }
                        let eaddr = self.register[rs1].wrapping_add_signed(imm);
                        self.register[rd] = self.read_memory(eaddr) & 0xFF;

                        println!("LB {:x}, {:x}, {}", i.rd(), i.rs1(), imm);
                    }
                    // LOAD HALF WORD
                    (Opcode::Load, 0x1) => {
                        if i.rd() == 0 {
                            panic!("can't load x0");
                        }
                        let eaddr = self.register[rs1].wrapping_add_signed(imm);
                        self.panic_if_addr_is_unaligned(eaddr, 2);

                        self.register[rd] = self.read_memory(eaddr) & 0xFFFF;

                        println!("LH {:x}, {:x}, {}", i.rd(), i.rs1(), imm);
                    }
                    // LOAD WORD
                    (Opcode::Load, 0x2) => {
                        if i.rd() == 0 {
                            panic!("can't load x0");
                        }

                        let eaddr = self.register[rs1].wrapping_add_signed(imm);
                        self.panic_if_addr_is_unaligned(eaddr, 4);

                        self.register[rd] = self.read_memory(eaddr);
                        println!("LW {:x}, {:x}, {}", i.rd(), i.rs1(), imm);
                    }
                    // LOAD BYTE UNSIGNED
                    (Opcode::Load, 0x4) => {
                        if i.rd() == 0 {
                            panic!("can't load x0");
                        }

                        let eaddr = self.register[rs1].wrapping_add_signed(imm);
                        self.register[rd] = zext(self.read_memory(eaddr) & 0xFF, 8);

                        println!("LWU {:x}, {:x}, {}", i.rd(), i.rs1(), imm);
                    }
                    // LOAD HALF WORD UNSIGNED
                    (Opcode::Load, 0x5) => {
                        if i.rd() == 0 {
                            panic!("can't load x0");
                        }

                        let eaddr = self.register[rs1].wrapping_add_signed(imm);
                        self.panic_if_addr_is_unaligned(eaddr, 2);

                        self.register[rd] = zext(self.read_memory(eaddr) & 0xFFFF, 16);
                        println!("LHU {:x}, {:x}, {}", i.rd(), i.rs1(), imm);
                    }
                    (Opcode::Jalr, 0x0) => {
                        let mut eaddr = self.register[rs1].wrapping_add_signed(imm);
                        eaddr &= 0xFFFFFFFE; // turn off lsb
                        self.register[rd] = self.pc as u32 + 4;
                        self.pc = self.pc.wrapping_add_signed(eaddr as i32);
                        println!("JALR {}", imm);
                        return;
                    }
                    _ => unimplemented!("coming soon D:"),
                }

                self.update_pc();
            }
            BaseInstr::Stype(s) => {
                let mut eaddr = (s.imm11_5() << 5) | (s.imm4_0());
                let eaddr = self.register[s.rs1() as usize].wrapping_add_signed(sext(eaddr, 12));
                let (op, bytes) = match s.func3() {
                    // STORE BYTE
                    0x0 => ("SB", 0xFF),
                    // STORE HALF WORD
                    0x1 => {
                        self.panic_if_addr_is_unaligned(eaddr, 2);
                        ("SH", 0xFFFF)
                    }
                    // STORE WORD
                    0x2 => {
                        self.panic_if_addr_is_unaligned(eaddr, 4);
                        ("SW", 0xFFFFFFFF)
                    }
                    _ => unimplemented!("coming soon D:"),
                };

                self.write_memory(eaddr, self.register[s.rs2() as usize] & bytes);

                println!("{op} {:x} {:x} {eaddr:x}", s.rs1(), s.rs2());

                self.update_pc();
            }
            BaseInstr::Btype(b) => {
                let rs1 = b.rs1() as usize;
                let rs2 = b.rs2() as usize;
                let mut eaddr = b.imm12();
                eaddr <<= 1;
                eaddr |= b.imm11();
                eaddr <<= 6;
                eaddr |= b.imm10_5();
                eaddr <<= 4;
                eaddr |= b.imm4_1();
                let eaddr = sext(eaddr, 12);

                self.panic_if_addr_is_unaligned(eaddr as u32, 2);
                self.panic_if_addr_is_unaligned(eaddr as u32, 4);

                let branch = |op: &str, pc: &mut u32, cond| {
                    if cond {
                        *pc = pc.wrapping_add_signed(eaddr);
                    } else {
                        *pc = pc.wrapping_add(4);
                    }
                    println!("{op} {rs1:x} {rs2:x} {eaddr:x}");
                };

                match b.func3() {
                    // BEQ branch equal
                    0x0 => branch(
                        "BEQ",
                        &mut self.pc,
                        self.register[rs1] == self.register[rs2],
                    ),
                    // BNE branch not eqaul
                    0x1 => branch(
                        "BNE",
                        &mut self.pc,
                        self.register[rs1] != self.register[rs2],
                    ),
                    // BLT branch less than + unsigned(BLTU)
                    0x4 | 0x6 => {
                        branch("BLT", &mut self.pc, self.register[rs1] < self.register[rs2])
                    }
                    // BGE branch greater than + unsigned(BGEU)
                    0x5 | 0x7 => {
                        branch("BEG", &mut self.pc, self.register[rs1] > self.register[rs2])
                    }
                    _ => unimplemented!(),
                };
            }
            BaseInstr::Jtype(j) => {
                let mut eaddr: i32 = sext(
                    (j.imm20() << 20)
                        | (j.imm19_12() << 12)
                        | (j.imm11() << 11)
                        | (j.imm10_1() << 1),
                    21,
                ) as i32;

                self.register[j.rd() as usize] = self.pc.wrapping_add(4) as u32;
                self.pc = self.pc.wrapping_add_signed(eaddr);
                println!("JAL {}", eaddr);
                return;
            }
            BaseInstr::Utype(u) => {
                if opcode == Opcode::Lui {
                    self.register[u.rd() as usize] = sext(u.imm31_12() << 12, 20) as u32
                } else if opcode == Opcode::Auipc {
                    self.register[u.rd() as usize] =
                        self.pc.wrapping_add_signed(sext(u.imm31_12() << 12, 20))
                } else {
                    unimplemented!("utype not recognized");
                }

                self.update_pc();
            }
        }
    }
}

fn sext(mut val: u32, bits_count: u32) -> i32 {
    if ((val >> (bits_count - 1)) & 0x1) == 1 {
        val |= (0xFFFFFFFF << bits_count);
    }

    val as i32
}

fn zext(val: u32, bits_count: u32) -> u32 {
    if ((bits_count >> (bits_count - 1)) & 0x1) == 0 {
        val | (0x00000000 >> bits_count)
    } else {
        val
    }
}
