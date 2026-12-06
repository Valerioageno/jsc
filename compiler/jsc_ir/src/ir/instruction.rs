use std::fmt::{self, Display};

use jsc_abi::JSValue;

use crate::{FuncId, LocalId, Module, ModuleDisplay, Operand};

use super::{GlobalId, Ty};

#[derive(Clone, Debug, PartialEq)]
pub enum OpType {
    StrictEq,
    StrictNotEq,
    Div,
    LogicalAnd,
    LogicalOr,
}

impl Display for OpType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StrictEq => write!(f, "==="),
            Self::Div => write!(f, "/"),
            Self::StrictNotEq => write!(f, "!=="),
            Self::LogicalAnd => write!(f, "&&"),
            Self::LogicalOr => write!(f, "||"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UnaryOpType {
    LogicalNot,
}

impl Display for UnaryOpType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LogicalNot => write!(f, "!"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Instruction {
    /// Call a function
    Call {
        callee: FuncId,
        args: Vec<Operand>,
        destination: Option<LocalId>,
    },
    /// Create a local Value
    LocalBinding { local: LocalId, value: JSValue },
    /// Store a global from within a function
    StoreGlobal { global: GlobalId, value: Operand },
    ConvertType {
        value: Operand,
        destination: LocalId,
        target_ty: Ty,
    },
    BinaryOp {
        lhs: Operand,
        rhs: Operand,
        op_type: OpType,
        destination: LocalId,
    },
    UnaryOp {
        operand: Operand,
        op_type: UnaryOpType,
        destination: LocalId,
    },
}

impl Instruction {
    pub fn display<'a>(&'a self, module: &'a Module) -> ModuleDisplay<'a, Self> {
        ModuleDisplay::new(self, module)
    }

    pub fn new_local_binding(local: LocalId, value: JSValue) -> Self {
        Self::LocalBinding { local, value }
    }

    pub fn new_store_global(global: GlobalId, value: Operand) -> Self {
        Self::StoreGlobal { global, value }
    }
}

impl fmt::Display for ModuleDisplay<'_, Instruction> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.item() {
            Instruction::Call {
                callee,
                args,
                destination,
            } => {
                if let Some(dest) = destination {
                    let local = &self.module().locals()[*dest];
                    write!(f, "local {}: {} = ", local.name(), local.ty())?;
                }

                let callee = &self.module().functions()[*callee];

                write!(f, "call function {}(", callee.name())?;
                for (position, arg) in args.iter().enumerate() {
                    if position > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", arg.display(self.module()))?;
                }
                write!(f, "): {}", callee.return_type())
            }
            Instruction::LocalBinding { local, value } => {
                let local = &self.module().locals()[*local];
                writeln!(f, "local {}: {} = {}", local.name(), local.ty(), value)
            }
            Instruction::BinaryOp {
                lhs,
                rhs,
                op_type,
                destination,
            } => {
                let destination = &self.module().locals()[*destination];
                writeln!(
                    f,
                    "local {}: {} = {} {} {}",
                    destination.name(),
                    destination.ty(),
                    lhs.display(self.module()),
                    op_type,
                    rhs.display(self.module())
                )
            }
            Instruction::StoreGlobal { global, value } => {
                let global = &self.module().globals()[*global];

                let operand_location = match value {
                    Operand::Global(_) => "global",
                    _ => "local",
                };

                let operand: String = match value {
                    Operand::Global(id) => self.module().globals()[*id].name().to_string(),
                    Operand::Local(id) => self.module().locals()[*id].name().to_string(),
                    Operand::Value(val) => val.to_string(),
                    Operand::Str(val) => val.clone(),
                    Operand::Bool(val) => val.to_string(),
                    Operand::Func(id) => self.module().functions()[*id].name().to_string(),
                    Operand::Void => "void".to_string(),
                };

                writeln!(
                    f,
                    "global {} = store {operand_location} {}",
                    global.name(),
                    operand
                )
            }
            Instruction::ConvertType {
                value,
                destination,
                target_ty,
            } => {
                let destination = &self.module().locals()[*destination];

                writeln!(
                    f,
                    "local {}: {} = convert {}",
                    destination.name(),
                    target_ty,
                    value.display(self.module()),
                )
            }
            Instruction::UnaryOp {
                operand,
                op_type,
                destination,
            } => {
                let destination = &self.module().locals()[*destination];
                writeln!(
                    f,
                    "local {}: {} = {}{}",
                    destination.name(),
                    destination.ty(),
                    op_type,
                    operand.display(self.module())
                )
            }
        }
    }
}
