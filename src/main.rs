#![allow(clippy::too_many_arguments)]
#![allow(clippy::nursery::needless_type_cast)]

use std::{any::Any, env::args, path::PathBuf, str::FromStr, thread::sleep, time::Duration};

use elf::{ElfBytes, endian::LittleEndian};
use packed_bits::packed_bits;

const ADDRESS_SPACE: usize = (1_usize << 32) - 1;

type ADDRESS = [u8; 4];

packed_bits!(RawValue: u32 {});

enum Register {
    X0,
    X1,
    X2,
    X3,
    X4,
    X5,
    X6,
    X7,
    X8,
    X9,
    X10,
    X11,
    X12,
    X13,
    X14,
    X15,
    X16,
    X17,
    X18,
    X19,
    X20,
    X21,
    X22,
    X23,
    X24,
    X25,
    X26,
    X27,
    X28,
    X29,
    X30,
    X31,
    PC,
}

fn main() {
    let mut ags = args();
    let path = PathBuf::from_str(&ags.nth(1).expect("expect a valid file path"))
        .expect("invalid file path");

    let mut vm = VM::new(&path);

    loop {
        let instr = vm.fetch();
        let (opcode, instr) = vm.decode(instr);
        println!("{:?}, {:x}", opcode, instr.log_inner());
        vm.execute(opcode, instr);
        sleep(Duration::from_secs(1));
    }
}

// 1100011
#[derive(PartialEq, Debug)]
enum Opcode {
    Op = 0x33,
    OpImm = 0x13,
    Load = 0x3,
    Store = 0x23,
    Branch = 0x63,
    Jal = 0x6F,
    Jalr = 0x67,
    Lui = 0x37,
    Auipc = 0x17,
}

impl From<u32> for Opcode {
    fn from(value: u32) -> Self {
        match value {
            0x33 => Self::Op,
            0x13 => Self::OpImm,
            0x3 => Self::Load,
            0x23 => Self::Store,
            0x63 => Self::Branch,
            0x6F => Self::Jal,
            0x67 => Self::Jalr,
            0x37 => Self::Lui,
            0x17 => Self::Auipc,
            _ => unimplemented!("coming soon D:"),
        }
    }
}

struct VM {
    memory: Vec<u8>,
    register: [u32; 31],
    pc: usize,
}

impl VM {
    fn new(path: &PathBuf) -> Self {
        let buf = std::fs::read(path).expect("unable to read executable");
        let image = ElfBytes::<LittleEndian>::minimal_parse(buf.as_slice())
            .expect("couldn't read elf image");

        let pheader = image.segments().unwrap().get(0).unwrap();
        let section_header = image.section_header_by_name(".text").unwrap().unwrap();
        let text_section_data = image.section_data(&section_header).unwrap();

        // println!(
        //     "{:?}\n{:?}\n{:?}\n{:?}",
        //     pheader,
        //     image.section_data(&section_header),
        //     section_header,
        //     text_section_data.1
        // );

        Self {
            memory: text_section_data.0.to_vec(),
            register: [0; 31],
            pc: image.ehdr.e_entry as usize,
        }
    }

    fn read_memory(&self, addr: usize) -> u32 {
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

    fn fetch(&self) -> u32 {
        self.read_memory(self.pc)
    }

    fn decode(&self, i: u32) -> (Opcode, BaseInstr) {
        // println!("code: {i:x}");
        let op_code = Opcode::from(i & 0x7F);

        match op_code {
            Opcode::Op => (op_code, BaseInstr::Rtype(Rtype::from_raw(i))),
            Opcode::OpImm | Opcode::Load | Opcode::Jalr => {
                (op_code, BaseInstr::Itype(Itype::from_raw(i)))
            }
            Opcode::Store => (op_code, BaseInstr::Stype(Stype::from_raw(i))),
            Opcode::Branch => (op_code, BaseInstr::Btype(Btype::from_raw(i))),
            Opcode::Jal => (op_code, BaseInstr::Jtype(Jtype::from_raw(i))),
            Opcode::Lui | Opcode::Auipc => (op_code, BaseInstr::Utype(Utype::from_raw(i))),
        }
    }

    fn execute(&mut self, opcode: Opcode, instr: BaseInstr) {
        match instr {
            BaseInstr::Rtype(r) => {
                let rd = r.rd() as usize;
                match (r.func7(), r.func3()) {
                    // ADD
                    (0x0, 0x0) => self.register[rd] = r.rs1() + r.rs2(),
                    // SUB
                    (0x40, 0x0) => self.register[rd] = r.rs1() - r.rs2(),
                    // SLL
                    (0x0, 0x1) => self.register[rd] = r.rs1() << r.rs2(),
                    // SLT
                    (0x0, 0x2) => {
                        if r.rs1() < r.rs2() {
                            self.register[rd] = 1;
                        } else {
                            self.register[rd] = 0;
                        }
                    }
                    // SLTU
                    (0x0, 0x3) => {
                        if sext(r.rs1(), 5) < sext(r.rs2(), 5) {
                            self.register[rd] = 1;
                        } else {
                            self.register[rd] = 0;
                        }
                    }
                    // XOR
                    (0x0, 0x4) => self.register[rd] = r.rs1() ^ r.rs2(),
                    // SRL
                    (0x0, 0x5) => self.register[rd] = r.rs1() >> r.rs2(),
                    // SRA
                    (0x40, 0x5) => self.register[rd] = r.rs1() >> sext(r.rs2(), 5),
                    // OR
                    (0x0, 0x6) => self.register[rd] = r.rs1() | r.rs2(),
                    // AND
                    (0x0, 0x7) => self.register[rd] = r.rs1() & r.rs2(),
                    _ => unimplemented!("coming soon D:"),
                }
            }
            BaseInstr::Itype(i) => {
                let rd = i.rd() as usize;
                let imm = sext(i.imm11_0(), 12);
                println!("op:{opcode:?}, func3:{}", i.func3());
                match (opcode, i.func3()) {
                    // ADDI
                    (Opcode::OpImm, 0x0) => self.register[rd] = i.rs1() + imm,
                    // SLTI .. SLTIU
                    (Opcode::OpImm, 0x2 | 0x3) => {
                        if i.rs1() < imm {
                            self.register[rd] = 1;
                        } else {
                            self.register[rd] = 0;
                        }
                    }
                    // XORI
                    (Opcode::OpImm, 0x4) => self.register[rd] = i.rs1() ^ imm,
                    // ORI
                    (Opcode::OpImm, 0x6) => self.register[rd] = i.rs1() | imm,
                    // ANDI
                    (Opcode::OpImm, 0x7) => self.register[rd] = i.rs1() & imm,

                    // LOAD BYTE
                    (Opcode::Load, 0x0) => {
                        let eaddr = i.rs1().wrapping_add(imm) as usize;
                        self.register[rd] = self.read_memory(eaddr) & 0xFF
                    }
                    // LOAD HALF WORD
                    (Opcode::Load, 0x1) => {
                        let eaddr = i.rs1().wrapping_add(imm) as usize;
                        self.register[rd] = self.read_memory(eaddr) & 0xFFFF
                    }
                    // LOAD WORD
                    (Opcode::Load, 0x2) => {
                        let eaddr = i.rs1().wrapping_add(imm) as usize;
                        self.register[rd] = self.read_memory(eaddr)
                    }
                    // LOAD BYTE UNSIGNED
                    (Opcode::Load, 0x4) => {
                        let eaddr = i.rs1().wrapping_add(imm) as usize;
                        self.register[rd] = zext(self.read_memory(eaddr) & 0xFF, 8)
                    }
                    // LOAD HALF WORD UNSIGNED
                    (Opcode::Load, 0x5) => {
                        let eaddr = i.rs1().wrapping_add(imm) as usize;
                        self.register[rd] = zext(self.read_memory(eaddr) & 0xFFFF, 16)
                    }
                    (Opcode::Jal, 0x0) => {
                        let mut eaddr = i.rs1().wrapping_add(imm) as usize;
                        eaddr &= 0xFFFFFFFE; // turn off lsb
                        self.register[rd] = self.pc as u32 + 4;
                        self.pc += eaddr;
                    }
                    _ => unimplemented!("coming soon D:"),
                }
            }
            BaseInstr::Stype(s) => {
                let bytes = match s.func3() {
                    // STORE BYTE
                    0x0 => 0xFF,
                    // STORE HALF WORD
                    0x1 => 0xFFFF,
                    // STORE WORD
                    0x2 => 0xFFFFFFFF,
                    _ => unimplemented!("coming soon D:"),
                };

                let mut eaddr = s.imm11_5();
                eaddr <<= 4;
                eaddr &= s.imm4_0();
                let eaddr = s.rs1().wrapping_add(sext(eaddr, 12));
                self.write_memory(eaddr, s.rs2() & bytes);
            }
            BaseInstr::Btype(b) => {
                let rs1 = b.rs1() as usize;
                let rs2 = b.rs2() as usize;
                let mut eaddr = b.imm12();
                eaddr <<= 1;
                eaddr &= b.imm11();
                eaddr <<= 6;
                eaddr &= b.imm10_5();
                eaddr <<= 4;
                eaddr &= b.imm4_1();
                eaddr = sext(eaddr, 12);

                let branch = |pc: &mut usize, cond| {
                    if cond {
                        *pc = pc.wrapping_add(eaddr as usize);
                    } else {
                        *pc = pc.wrapping_add(4);
                    }
                };

                match b.func3() {
                    // BEQ branch equal
                    0x0 => branch(&mut self.pc, self.register[rs1] == self.register[rs2]),
                    // BNE branch not eqaul
                    0x1 => branch(&mut self.pc, self.register[rs1] != self.register[rs2]),
                    // BLT branch less than + unsigned(BLTU)
                    0x4 | 0x6 => branch(&mut self.pc, self.register[rs1] < self.register[rs2]),
                    // BGE branch greater than + unsigned(BGEU)
                    0x5 | 0x7 => branch(&mut self.pc, self.register[rs1] > self.register[rs2]),
                    _ => unimplemented!(),
                };
            }
            BaseInstr::Jtype(j) => {
                let mut eaddr = j.imm20();
                eaddr <<= 8;
                eaddr &= j.imm19_12();
                eaddr <<= 1;
                eaddr &= j.imm11();
                eaddr <<= 10;
                eaddr &= j.immm10_1();
                eaddr = sext(eaddr, 20);

                self.register[j.rd() as usize] = self.pc as u32 + 4;
                self.pc += eaddr as usize;
            }
            BaseInstr::Utype(u) => {
                if opcode == Opcode::Lui {
                    self.register[u.rd() as usize] = sext(u.imm31_12() << 12, 20)
                } else if opcode == Opcode::Auipc {
                    self.register[u.rd() as usize] = self.pc as u32 + sext(u.imm31_12() << 12, 20)
                } else {
                    unimplemented!("utype not recognized");
                }
            }
        }

        self.pc += 4;
    }
}

fn sext(val: u32, bits_count: u32) -> u32 {
    if ((bits_count >> (bits_count - 1)) & 0x1) == 1 {
        val | (0xFFFFFFFF >> bits_count)
    } else {
        val
    }
}

fn zext(val: u32, bits_count: u32) -> u32 {
    if ((bits_count >> (bits_count - 1)) & 0x1) == 0 {
        val | (0x00000000 >> bits_count)
    } else {
        val
    }
}

#[derive(Debug)]
enum BaseInstr {
    Rtype(Rtype),
    Itype(Itype),
    Stype(Stype),
    Utype(Utype),
    Btype(Btype),
    Jtype(Jtype),
}

impl BaseInstr {
    fn log_inner(&self) -> u32 {
        match self {
            BaseInstr::Rtype(rtype) => rtype.get_raw(),
            BaseInstr::Itype(itype) => itype.get_raw(),
            BaseInstr::Stype(stype) => stype.get_raw(),
            BaseInstr::Utype(utype) => utype.get_raw(),
            BaseInstr::Btype(btype) => btype.get_raw(),
            BaseInstr::Jtype(jtype) => jtype.get_raw(),
        }
    }
}

packed_bits!(Rtype: u32{
    opcode: 7,
    rd: 5,
    func3: 3,
    rs1: 5,
    rs2: 5,
    func7: 7,
});

packed_bits!(Itype: u32{
    opcode: 7,
    rd: 5,
    func3: 3,
    rs1: 5,
    imm11_0: 12,
});

packed_bits!(Stype: u32{
    opcode: 7,
    imm4_0: 5,
    func3: 3,
    rs1: 5,
    rs2: 5,
    imm11_5: 7,
});

packed_bits!(Utype: u32{
    opcode: 7,
    rd: 5,
    imm31_12: 20,
});

packed_bits!(Btype: u32{
    opcode: 7,
    imm11:1,
    imm4_1:4,
    func3: 3,
    rs1: 5,
    rs2: 5,
    imm10_5: 6,
    imm12: 1,
});

packed_bits!(Jtype: u32{
    opcode: 7,
    rd: 5,
    imm19_12: 8,
    imm11: 1,
    immm10_1:10,
    imm20: 1,
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_itype() {
        // addi x6, x5, 10 0x00A28313
        let instr = 0x00A28313;
        let itype = Itype::from_raw(instr);

        println!("HIII {:b}", Itype::from_raw(0x1305a002).opcode());

        assert_eq!(itype.imm11_0(), 10);
        assert_eq!(itype.rs1(), 5);
        assert_eq!(itype.func3(), 0);
        assert_eq!(itype.rd(), 6);
        assert_eq!(itype.opcode(), 19); // 0x13
    }

    #[test]
    fn test_rtype() {
        // add x3, x1, x2 <-> 0x002081B3
        let instr = 0x002081B3;
        let rtype = Rtype::from_raw(instr);

        assert_eq!(rtype.func7(), 0);
        assert_eq!(rtype.rs2(), 2);
        assert_eq!(rtype.rs1(), 1);
        assert_eq!(rtype.func3(), 0);
        assert_eq!(rtype.rd(), 3);
        assert_eq!(rtype.opcode(), 51); // 0x33
    }

    #[test]
    fn test_stype() {
        // sw x2, 8(x1) <-> 0x0020A423
        // Offset is 8, split into: imm11_5 = 0, rmm4_0 (imm4_0) = 8
        let instr = 0x0020A423;
        let stype = Stype::from_raw(instr);

        assert_eq!(stype.imm11_5(), 0);
        assert_eq!(stype.rs2(), 2);
        assert_eq!(stype.rs1(), 1);
        assert_eq!(stype.func3(), 2);
        assert_eq!(stype.imm4_0(), 8); // Maps to bits 7..=11
        assert_eq!(stype.opcode(), 35); // 0x23
    }

    #[test]
    fn test_utype() {
        // lui x10, 0x12345 <-> 0x12345537
        let instr = 0x12345537;
        let utype = Utype::from_raw(instr);

        assert_eq!(utype.imm31_12(), 0x12345);
        assert_eq!(utype.rd(), 10);
        assert_eq!(utype.opcode(), 55);
    }
}
