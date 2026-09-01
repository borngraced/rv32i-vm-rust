// 1100011
#[derive(PartialEq, Debug)]
pub enum Opcode {
    Op = 0x33,
    OpImm = 0x13,
    Load = 0x3,
    Store = 0x23,
    Branch = 0x63,
    Jal = 0x6F,
    Jalr = 0x67,
    Lui = 0x37,
    Auipc = 0x17,
    System = 0x73,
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
            0x73 => Self::System,
            _ => unimplemented!("coming soon D:"),
        }
    }
}
