//! LTL parser — port of `tl_parse.c` (`tl_factor` / `tl_level` / `tl_formula`).
//!
//! Recursive-descent with two precedence levels (`prec[2][4]`), both left
//! associative. Level 0 binds tighter (`U` `V`); level 1 binds looser (`OR`
//! `AND` `IMPLIES` `EQUIV`). All operators within a level have equal
//! precedence, so e.g. `a && b || c` parses as `(a && b) || c`, and
//! `p && q U r` as `p && (q U r)`.
//!
//! The parser does not produce a raw parse tree: like spin it normalizes while
//! building — `[]p`→`false V p`, `<>p`→`true U p`, `p->q`→`!p||q`, `p<->q`
//! expanded, and `!` pushed to the leaves via [`push_negation`].

use crate::ast::{Node, NodeType};
use crate::lexer::{lex, Tok};
use crate::rewrite::{not, rewrite};

// prec[0] = tighter (operands of level 1); prec[1] = looser (the entry level).
const PREC: [&[NodeType]; 2] = [
    &[NodeType::Until, NodeType::Release],
    &[
        NodeType::Or,
        NodeType::And,
        NodeType::Implies,
        NodeType::Equiv,
    ],
];

/// Parse an LTL formula into a normalized [`Node`] tree.
pub fn parse(input: &str) -> Result<Node, String> {
    let toks = lex(input)?;
    let mut p = Parser {
        toks,
        idx: 0,
        cur: Tok::Eof,
    };
    let n = p.formula()?;
    if p.cur != Tok::Eof {
        return Err("syntax error".to_string());
    }
    Ok(n)
}

struct Parser {
    toks: Vec<Tok>,
    idx: usize,
    cur: Tok,
}

impl Parser {
    /// Consume and return the next token (the C `tl_yylex`).
    fn yylex(&mut self) -> Tok {
        let t = self.toks.get(self.idx).cloned().unwrap_or(Tok::Eof);
        self.idx += 1;
        t
    }

    /// `tl_formula`: load the first token, then parse the looser level.
    fn formula(&mut self) -> Result<Node, String> {
        self.cur = self.yylex();
        self.level(1)
    }

    /// `tl_level`: parse operators at precedence `nr`, left associative.
    fn level(&mut self, nr: i32) -> Result<Node, String> {
        if nr < 0 {
            return self.factor();
        }
        let mut ptr = self.level(nr - 1)?;
        while let Some(op) = self.cur_binop() {
            if !PREC[nr as usize].contains(&op) {
                break;
            }
            self.cur = self.yylex();
            let rhs = self.level(nr - 1)?;
            ptr = bin_simpler(Node::bin(op, ptr, rhs));
        }
        Ok(ptr)
    }

    /// Map the current token to its binary-operator node type, if any.
    fn cur_binop(&self) -> Option<NodeType> {
        match self.cur {
            Tok::Or => Some(NodeType::Or),
            Tok::And => Some(NodeType::And),
            Tok::Implies => Some(NodeType::Implies),
            Tok::Equiv => Some(NodeType::Equiv),
            Tok::Until => Some(NodeType::Until),
            Tok::Release => Some(NodeType::Release),
            _ => None,
        }
    }

    /// `tl_factor`: unary operators, atoms, and parenthesised subformulas.
    fn factor(&mut self) -> Result<Node, String> {
        let ptr = match self.cur.clone() {
            Tok::LParen => {
                let inner = self.formula()?;
                if self.cur != Tok::RParen {
                    return Err("expected ')'".to_string());
                }
                self.cur = self.yylex();
                inner
            }
            Tok::Not => {
                self.cur = self.yylex();
                let child = self.factor()?;
                not(child)
            }
            Tok::Always => {
                self.cur = self.yylex();
                let f = self.factor()?;
                Node::bin(NodeType::Release, Node::falsehood(), f)
            }
            Tok::Eventually => {
                self.cur = self.yylex();
                let f = self.factor()?;
                Node::bin(NodeType::Until, Node::truth(), f)
            }
            Tok::Next => {
                self.cur = self.yylex();
                let f = self.factor()?;
                Node::unary(NodeType::Next, f)
            }
            Tok::Cexpr => {
                self.cur = self.yylex();
                let f = self.factor()?;
                if f.ntyp != NodeType::Pred {
                    return Err("expected {...} after c_expr".to_string());
                }
                Node::unary(NodeType::Cexpr, f)
            }
            Tok::Ident(name) => {
                self.cur = self.yylex();
                Node::pred(name)
            }
            Tok::True => {
                self.cur = self.yylex();
                Node::truth()
            }
            Tok::False => {
                self.cur = self.yylex();
                Node::falsehood()
            }
            _ => return Err("expected predicate".to_string()),
        };
        Ok(ptr)
    }
}

/// `bin_simpler` (Step 2.2 scope): the always-on normalization that eliminates
/// `IMPLIES` and `EQUIV`. The NO_OPT algebraic simplifications for U/V/AND/OR
/// are added in Step 2.3.
fn bin_simpler(node: Node) -> Node {
    match node.ntyp {
        NodeType::Implies => {
            // p -> q  ==  !p || q
            let l = *node.lft.expect("implies left");
            let r = *node.rgt.expect("implies right");
            rewrite(Node::bin(NodeType::Or, not(l), r))
        }
        NodeType::Equiv => {
            // p <-> q  ==  (p && q) || (!p && !q)
            let l = *node.lft.expect("equiv left");
            let r = *node.rgt.expect("equiv right");
            let a = rewrite(Node::bin(NodeType::And, l.clone(), r.clone()));
            let b = rewrite(Node::bin(NodeType::And, not(l), not(r)));
            rewrite(Node::bin(NodeType::Or, a, b))
        }
        _ => node,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p() -> Node {
        Node::pred("p")
    }
    fn q() -> Node {
        Node::pred("q")
    }
    fn r() -> Node {
        Node::pred("r")
    }
    fn np(name: &str) -> Node {
        Node::unary(NodeType::Not, Node::pred(name))
    }

    #[test]
    fn always_becomes_false_release() {
        // []p => false V p
        assert_eq!(
            parse("[]p").unwrap(),
            Node::bin(NodeType::Release, Node::falsehood(), p())
        );
    }

    #[test]
    fn eventually_becomes_true_until() {
        // <>p => true U p
        assert_eq!(
            parse("<>p").unwrap(),
            Node::bin(NodeType::Until, Node::truth(), p())
        );
    }

    #[test]
    fn next_is_preserved() {
        assert_eq!(parse("X p").unwrap(), Node::unary(NodeType::Next, p()));
    }

    #[test]
    fn implies_becomes_or_not() {
        // p -> q => !p || q
        assert_eq!(
            parse("p -> q").unwrap(),
            Node::bin(NodeType::Or, np("p"), q())
        );
    }

    #[test]
    fn equiv_expands() {
        // p <-> q => (p && q) || (!p && !q), then Canonical sorts the OR operands
        // by their do_dump string ("&!q!p" < "&qp"), giving (!p && !q) || (p && q).
        let expect = Node::bin(
            NodeType::Or,
            Node::bin(NodeType::And, np("p"), np("q")),
            Node::bin(NodeType::And, p(), q()),
        );
        assert_eq!(parse("p <-> q").unwrap(), expect);
    }

    #[test]
    fn negation_pushed_to_leaves() {
        // !(p U q) => !p V !q   (p U q is a group: contains a temporal op)
        assert_eq!(
            parse("!(p U q)").unwrap(),
            Node::bin(NodeType::Release, np("p"), np("q"))
        );
        // !(p V q) => !p U !q
        assert_eq!(
            parse("!(p V q)").unwrap(),
            Node::bin(NodeType::Until, np("p"), np("q"))
        );
        // !<>p => [](!p) => false V !p
        assert_eq!(
            parse("!<>p").unwrap(),
            Node::bin(NodeType::Release, Node::falsehood(), np("p"))
        );
        // De Morgan over an AND that arises from a group, not a paren-atom:
        // !(<>p && <>q) => []!p || []!q
        let always_not = |n: &str| Node::bin(NodeType::Release, Node::falsehood(), np(n));
        assert_eq!(
            parse("!(<>p && <>q)").unwrap(),
            Node::bin(NodeType::Or, always_not("p"), always_not("q"))
        );
    }

    #[test]
    fn negated_paren_boolean_stays_atomic() {
        // (p && q) is an atom, so !(p && q) is just NOT(atom) — no De Morgan.
        assert_eq!(
            parse("!(p && q)").unwrap(),
            Node::unary(NodeType::Not, Node::pred("p && q"))
        );
    }

    #[test]
    fn until_binds_tighter_than_and() {
        // p && q U r => p && (q U r)   (NOT (p && q) U r)
        assert_eq!(
            parse("p && q U r").unwrap(),
            Node::bin(NodeType::And, p(), Node::bin(NodeType::Until, q(), r()))
        );
        assert_eq!(parse("p && q U r").unwrap(), parse("p && (q U r)").unwrap());
    }

    #[test]
    fn equal_precedence_is_left_associative() {
        // Level 1: a && b || c => (a && b) || c, left associative.
        // (Note: we can't compare against parse("(a && b) || c") because
        // "(a && b)" is a paren-atom, not a grouped And.)
        assert_eq!(
            parse("a && b || c").unwrap(),
            Node::bin(
                NodeType::Or,
                Node::bin(NodeType::And, Node::pred("a"), Node::pred("b")),
                Node::pred("c")
            )
        );
        // Level 0: p U q V r => (p U q) V r, left associative.
        assert_eq!(
            parse("p U q V r").unwrap(),
            Node::bin(NodeType::Release, Node::bin(NodeType::Until, p(), q()), r())
        );
    }

    #[test]
    fn paren_boolean_is_atomic_predicate() {
        // (p && q) is a single predicate atom, distinct from And(p, q).
        assert_eq!(parse("(p && q)").unwrap(), Node::pred("p && q"));
        assert_ne!(parse("(p && q)").unwrap(), parse("p && q").unwrap());
    }

    #[test]
    fn trailing_token_is_error() {
        assert!(parse("p q").is_err());
    }
}
