//! LTL AST — mirrors the `Node` struct in `tl.h` (`ntyp` + `sym` + `lft` + `rgt`).
//!
//! A struct-with-tag is used deliberately (rather than a pure Rust enum) so the
//! in-place tree rewrites of `tl_parse.c` / `tl_rewrt.c` port directly and
//! reviewably. Structural `PartialEq` doubles as the C `isequal` (it compares
//! `ntyp`, the predicate name in `sym`, and children recursively).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeType {
    True,
    False,
    Pred,
    Not,
    And,
    Or,
    Until,   // U_OPER
    Release, // V_OPER
    Next,    // NEXT
    Cexpr,   // CEXPR
    // Transient node types: produced by the grammar but eliminated while
    // parsing (ALWAYS→Release(false,_), EVENTUALLY→Until(true,_),
    // IMPLIES/EQUIV expanded by bin_simpler).
    Always,
    Eventually,
    Implies,
    Equiv,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub ntyp: NodeType,
    pub sym: Option<String>,
    pub lft: Option<Box<Node>>,
    pub rgt: Option<Box<Node>>,
}

impl Node {
    pub fn leaf(ntyp: NodeType) -> Node {
        Node {
            ntyp,
            sym: None,
            lft: None,
            rgt: None,
        }
    }

    pub fn truth() -> Node {
        Node::leaf(NodeType::True)
    }

    pub fn falsehood() -> Node {
        Node::leaf(NodeType::False)
    }

    pub fn pred(name: impl Into<String>) -> Node {
        Node {
            ntyp: NodeType::Pred,
            sym: Some(name.into()),
            lft: None,
            rgt: None,
        }
    }

    pub fn unary(ntyp: NodeType, lft: Node) -> Node {
        Node {
            ntyp,
            sym: None,
            lft: Some(Box::new(lft)),
            rgt: None,
        }
    }

    pub fn bin(ntyp: NodeType, lft: Node, rgt: Node) -> Node {
        Node {
            ntyp,
            sym: None,
            lft: Some(Box::new(lft)),
            rgt: Some(Box::new(rgt)),
        }
    }

    /// Left child (panics if absent — callers know the arity from `ntyp`).
    pub fn left(&self) -> &Node {
        self.lft.as_deref().expect("left child")
    }

    /// Right child (panics if absent).
    pub fn right(&self) -> &Node {
        self.rgt.as_deref().expect("right child")
    }
}
