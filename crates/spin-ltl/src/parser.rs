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
use crate::norm::isequal;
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
                build_always(f)
            }
            Tok::Eventually => {
                self.cur = self.yylex();
                let f = self.factor()?;
                build_eventually(f)
            }
            Tok::Next => {
                self.cur = self.yylex();
                let f = self.factor()?;
                build_next(f)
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

/// `[]f` with the `tl_factor` optimizations: `[]false/true` stay; `[][]p = []p`;
/// `[](p V q) = [] q`.
fn build_always(f: Node) -> Node {
    match f.ntyp {
        NodeType::False | NodeType::True => f,
        NodeType::Release => {
            if f.left().ntyp == NodeType::False {
                f // [][]p = []p
            } else {
                Node::bin(NodeType::Release, Node::falsehood(), *f.rgt.unwrap())
                // [](pVq)=[]q
            }
        }
        _ => Node::bin(NodeType::Release, Node::falsehood(), f),
    }
}

/// `<>f`: `<>false/true` stay; `<><>p = <>p`; `<>(p U q) = <> q`.
fn build_eventually(f: Node) -> Node {
    match f.ntyp {
        NodeType::True | NodeType::False => f,
        NodeType::Until => {
            if f.left().ntyp == NodeType::True {
                f // <><>p = <>p
            } else {
                Node::bin(NodeType::Until, Node::truth(), *f.rgt.unwrap()) // <>(pUq)=<>q
            }
        }
        _ => Node::bin(NodeType::Until, Node::truth(), f),
    }
}

/// `X f`: `X true = true`.
fn build_next(f: Node) -> Node {
    if f.ntyp == NodeType::True {
        f
    } else {
        Node::unary(NodeType::Next, f)
    }
}

/// `bin_simpler` (tl_parse.c): apply the parse-time simplification identities to
/// a freshly built binary node. IMPLIES/EQUIV are always eliminated; the U/V/
/// AND/OR algebraic rules are the `#ifndef NO_OPT` optimizations (on by default).
fn bin_simpler(node: Node) -> Node {
    match node.ntyp {
        NodeType::Until => bin_until(node),
        NodeType::Release => bin_release(node),
        NodeType::Implies => bin_implies(node),
        NodeType::Equiv => bin_equiv(node),
        NodeType::And => bin_and(node),
        NodeType::Or => bin_or(node),
        _ => node,
    }
}

fn bin_implies(node: Node) -> Node {
    if isequal(Some(node.left()), Some(node.right())) {
        return Node::truth();
    }
    let l = *node.lft.expect("implies left");
    let r = *node.rgt.expect("implies right");
    rewrite(Node::bin(NodeType::Or, not(l), r))
}

fn bin_equiv(node: Node) -> Node {
    if isequal(Some(node.left()), Some(node.right())) {
        return Node::truth();
    }
    let l = *node.lft.expect("equiv left");
    let r = *node.rgt.expect("equiv right");
    let a = rewrite(Node::bin(NodeType::And, l.clone(), r.clone()));
    let b = rewrite(Node::bin(NodeType::And, not(l), not(r)));
    rewrite(Node::bin(NodeType::Or, a, b))
}

fn bin_until(node: Node) -> Node {
    let (to_rgt, lassoc, rt_until, nxt);
    {
        let (l, r) = (node.left(), node.right());
        to_rgt = matches!(r.ntyp, NodeType::True | NodeType::False)
            || l.ntyp == NodeType::False
            || isequal(Some(l), Some(r));
        lassoc = l.ntyp == NodeType::Until && isequal(Some(l.left()), Some(r));
        rt_until = r.ntyp == NodeType::Until && r.left().ntyp == NodeType::True;
        nxt = r.ntyp == NodeType::Next && l.ntyp == NodeType::Next;
    }
    if to_rgt {
        return *node.rgt.unwrap();
    }
    if lassoc {
        // (p U q) U p  =>  q U p
        let r = *node.rgt.unwrap();
        let l = *node.lft.unwrap();
        return Node::bin(NodeType::Until, *l.rgt.unwrap(), r);
    }
    if rt_until {
        // p U (T U q)  =>  T U q
        return *node.rgt.unwrap();
    }
    if nxt {
        // X p U X q  =>  X (p U q)
        let l = *node.lft.unwrap();
        let r = *node.rgt.unwrap();
        return Node::unary(
            NodeType::Next,
            Node::bin(NodeType::Until, *l.lft.unwrap(), *r.lft.unwrap()),
        );
    }
    node
}

fn bin_release(node: Node) -> Node {
    let (to_rgt, r3, r4);
    {
        let (l, r) = (node.left(), node.right());
        to_rgt = matches!(r.ntyp, NodeType::False | NodeType::True)
            || l.ntyp == NodeType::True
            || isequal(Some(l), Some(r));
        r3 = l.ntyp == NodeType::False && r.ntyp == NodeType::Release;
        r4 = r.ntyp == NodeType::Release && r.left().ntyp == NodeType::False;
    }
    if to_rgt {
        return *node.rgt.unwrap();
    }
    if r3 {
        // F V (p V q)  =>  F V q
        let r = *node.rgt.unwrap();
        return Node::bin(NodeType::Release, Node::falsehood(), *r.rgt.unwrap());
    }
    if r4 {
        // p V (F V q)  =>  F V q
        let r = *node.rgt.unwrap();
        return Node::bin(NodeType::Release, Node::falsehood(), *r.rgt.unwrap());
    }
    node
}

fn bin_and(node: Node) -> Node {
    let (r1, r2, r3, r4, r5, r6, r7, r8, r9, r10);
    {
        let (l, r) = (node.left(), node.right());
        r1 = r.ntyp == NodeType::Until && isequal(Some(r.right()), Some(l));
        r2 = l.ntyp == NodeType::Until && isequal(Some(l.right()), Some(r));
        r3 = r.ntyp == NodeType::Release && isequal(Some(r.right()), Some(l));
        r4 = l.ntyp == NodeType::Release && isequal(Some(l.right()), Some(r));
        r5 = r.ntyp == NodeType::Until
            && l.ntyp == NodeType::Until
            && isequal(Some(r.right()), Some(l.right()));
        r6 = r.ntyp == NodeType::Release
            && l.ntyp == NodeType::Release
            && isequal(Some(r.left()), Some(l.left()));
        r7 = r.ntyp == NodeType::Next && l.ntyp == NodeType::Next;
        r8 = isequal(Some(l), Some(r)) || r.ntyp == NodeType::False || l.ntyp == NodeType::True;
        r9 = r.ntyp == NodeType::True || l.ntyp == NodeType::False;
        r10 = r.ntyp == NodeType::Until
            && l.ntyp == NodeType::Release
            && isequal(Some(l.right()), Some(r.right()));
    }
    if r1 {
        return *node.lft.unwrap(); // p && (q U p) = p
    }
    if r2 {
        return *node.rgt.unwrap();
    }
    if r3 {
        return *node.rgt.unwrap(); // p && (q V p) = q V p
    }
    if r4 {
        return *node.lft.unwrap();
    }
    if r5 {
        // (p U q) && (r U q) = (p && r) U q
        let l = *node.lft.unwrap();
        let r = *node.rgt.unwrap();
        return Node::bin(
            NodeType::Until,
            Node::bin(NodeType::And, *l.lft.unwrap(), *r.lft.unwrap()),
            *l.rgt.unwrap(),
        );
    }
    if r6 {
        // (p V q) && (p V r) = p V (q && r)
        let l = *node.lft.unwrap();
        let r = *node.rgt.unwrap();
        return Node::bin(
            NodeType::Release,
            *r.lft.unwrap(),
            Node::bin(NodeType::And, *l.rgt.unwrap(), *r.rgt.unwrap()),
        );
    }
    if r7 {
        // X p && X q = X (p && q)
        let l = *node.lft.unwrap();
        let r = *node.rgt.unwrap();
        return Node::unary(
            NodeType::Next,
            Node::bin(NodeType::And, *r.lft.unwrap(), *l.lft.unwrap()),
        );
    }
    if r8 {
        return *node.rgt.unwrap();
    }
    if r9 {
        return *node.lft.unwrap();
    }
    if r10 {
        return *node.lft.unwrap(); // (p V q) && (r U q) = p V q
    }
    node
}

fn bin_or(node: Node) -> Node {
    let (r1, r2, r3, r4, r5, r6, r7);
    {
        let (l, r) = (node.left(), node.right());
        r1 = r.ntyp == NodeType::Until && isequal(Some(r.right()), Some(l));
        r2 = r.ntyp == NodeType::Release && isequal(Some(r.right()), Some(l));
        r3 = r.ntyp == NodeType::Until
            && l.ntyp == NodeType::Until
            && isequal(Some(r.left()), Some(l.left()));
        r4 = isequal(Some(l), Some(r)) || r.ntyp == NodeType::False || l.ntyp == NodeType::True;
        r5 = r.ntyp == NodeType::True || l.ntyp == NodeType::False;
        r6 = r.ntyp == NodeType::Release
            && l.ntyp == NodeType::Release
            && isequal(Some(l.right()), Some(r.right()));
        r7 = r.ntyp == NodeType::Until
            && l.ntyp == NodeType::Release
            && isequal(Some(l.right()), Some(r.right()));
    }
    if r1 {
        return *node.rgt.unwrap(); // p || (q U p) = q U p
    }
    if r2 {
        return *node.lft.unwrap(); // p || (q V p) = p
    }
    if r3 {
        // (p U q) || (p U r) = p U (q || r)
        let l = *node.lft.unwrap();
        let r = *node.rgt.unwrap();
        return Node::bin(
            NodeType::Until,
            *r.lft.unwrap(),
            Node::bin(NodeType::Or, *l.rgt.unwrap(), *r.rgt.unwrap()),
        );
    }
    if r4 {
        return *node.lft.unwrap();
    }
    if r5 {
        return *node.rgt.unwrap();
    }
    if r6 {
        // (p V q) || (r V q) = (p || r) V q
        let l = *node.lft.unwrap();
        let r = *node.rgt.unwrap();
        return Node::bin(
            NodeType::Release,
            Node::bin(NodeType::Or, *l.lft.unwrap(), *r.lft.unwrap()),
            *r.rgt.unwrap(),
        );
    }
    if r7 {
        return *node.rgt.unwrap(); // (p V q) || (r U q) = r U q
    }
    node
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
