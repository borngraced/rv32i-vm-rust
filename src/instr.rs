use packed_bits::packed_bits;

use crate::opcode::Opcode;

#[derive(Debug)]
pub enum BaseInstr {
    Rtype(Rtype),
    Itype(Itype),
    Stype(Stype),
    Utype(Utype),
    Btype(Btype),
    Jtype(Jtype),
}

impl BaseInstr {
    pub fn new(o: &Opcode, i: u32) -> Self {
        match o {
            Opcode::Op => BaseInstr::Rtype(Rtype::from_raw(i)),
            Opcode::OpImm | Opcode::Load | Opcode::Jalr => BaseInstr::Itype(Itype::from_raw(i)),
            Opcode::Store => BaseInstr::Stype(Stype::from_raw(i)),
            Opcode::Branch => BaseInstr::Btype(Btype::from_raw(i)),
            Opcode::Jal | Opcode::Jalr => BaseInstr::Jtype(Jtype::from_raw(i)),
            Opcode::Lui | Opcode::Auipc => BaseInstr::Utype(Utype::from_raw(i)),
            Opcode::System => BaseInstr::Itype(Itype::from_raw(i)),
        }
    }

    pub fn log_inner(&self) -> u32 {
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
    imm10_1:10,
    imm20: 1,
});

#[cfg(test)]
mod tests {
    use crate::sext;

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

    #[test]
    fn test_jtype() {
        let instr = 0xfe5ff0ef;
        let j = Jtype::from_raw(instr);

        assert_eq!(j.opcode(), 0x6f);
        assert_eq!(j.rd(), 0x01);
        assert_eq!(j.imm20(), 0x1);
        assert_eq!(j.imm19_12(), 0xff);
        assert_eq!(j.imm11(), 0x1);
        assert_eq!(j.imm10_1(), 0x3f2);

        let mut eaddr =
            (j.imm20() << 20) | (j.imm19_12() << 12) | (j.imm11() << 11) | (j.imm10_1() << 1);

        println!(
            "20:{:#x}; 19_12:{:#x}; 11:{:#x}; 10_1:{:#x}",
            j.imm20(),
            j.imm19_12(),
            j.imm11(),
            j.imm10_1()
        );
        println!("eaddr bin: {:b}, hex: {:x}", eaddr, eaddr);
        println!("SIGN BIT {}", j.imm20());

        let eaddr = sext(eaddr, 21);
        println!("eaddr: {:x}", eaddr);

        let mut eaddr2 = 0;
        eaddr2 |= j.imm20() << 20;
        eaddr2 |= (j.imm19_12() << 12);
        eaddr2 |= (j.imm11() << 11);
        eaddr2 |= (j.imm10_1() << 1);
        let eaddr2 = sext(eaddr2, 21);

        println!("eaddr2 {}", eaddr2 as i32);
    }
}
