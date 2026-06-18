//! Expression AST — `spin.y`'s `expr` (802-874) and `varref`/`cmpnd`/`pfld`/`sfld`
//! (538-572). The C builds these as `Lextok` nodes whose `ntyp` is the operator's
//! char code or token constant; here each is a typed variant.

/// Binary operators, with the `spin.y` `ntyp` they correspond to in comments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,    // '+'
    Sub,    // '-'
    Mul,    // '*'
    Div,    // '/'
    Mod,    // '%'
    BitAnd, // '&'
    BitXor, // '^'
    BitOr,  // '|'
    Eq,     // EQ
    Ne,     // NE
    Gt,     // GT
    Lt,     // LT
    Ge,     // GE
    Le,     // LE
    And,    // AND (&&)
    Or,     // OR  (||)
    Shl,    // LSHIFT
    Shr,    // RSHIFT
}

/// Prefix unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    BitNot, // '~'
    Neg,    // unary '-' (UMIN)
    Not,    // '!'  (NEG; the SND token doubles as boolean negation)
}

/// A ProMeLa expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    /// `CONST` integer (also `true`/`false`/`skip`/char literals after lexing).
    Const(i64),
    /// A variable reference (`varref`).
    Var(VarRef),
    /// Binary operation (precedence handled by the parser).
    Bin(BinOp, Box<Expr>, Box<Expr>),
    /// Prefix unary operation.
    Un(UnOp, Box<Expr>),
    /// Conditional expression `( cond -> then : else )` (`spin.y:826`).
    Cond(Box<Expr>, Box<Expr>, Box<Expr>),
}

/// A variable reference: a `name`, an optional `[index]`, and an optional
/// `.field` subreference. Mirrors `cmpnd : pfld sfld` where `pfld` is `NAME` or
/// `NAME '[' expr ']'` and `sfld` is `'.' cmpnd`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarRef {
    pub name: String,
    pub index: Option<Box<Expr>>,
    pub field: Option<Box<VarRef>>,
}

impl VarRef {
    /// A plain scalar reference `name`.
    pub fn scalar(name: impl Into<String>) -> Self {
        VarRef {
            name: name.into(),
            index: None,
            field: None,
        }
    }
}
