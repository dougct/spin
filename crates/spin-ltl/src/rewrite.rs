//! Formula rewriting — port of `tl_rewrt.c`.
//!
//! Step 2.2 lands [`push_negation`] (and the `Not` helper), which the parser
//! calls while building the normalized tree. Step 2.3 fills in the real
//! [`rewrite`] (`canonical ∘ right_linked`) and the algebraic simplifications;
//! for now `rewrite` is the identity, which preserves tree structure.

use crate::ast::{Node, NodeType};

/// `rewrite(n) = canonical(right_linked(n))` in C. Identity until Step 2.3.
pub fn rewrite(n: Node) -> Node {
    n
}

/// The `Not(a)` macro from `tl.h`: `push_negation(tl_nn(NOT, a, ZN))`.
pub fn not(a: Node) -> Node {
    push_negation(Node::unary(NodeType::Not, a))
}

/// Port of `push_negation`: given a `NOT` node, push the negation toward the
/// leaves using the De Morgan and temporal dualities, so negation ends up only
/// on predicates (and `c_expr`).
pub fn push_negation(n: Node) -> Node {
    debug_assert_eq!(n.ntyp, NodeType::Not);
    let child = *n.lft.expect("NOT has a left child");
    let ct = child.ntyp;
    let result = match ct {
        NodeType::True => Node::falsehood(), // !true => false
        NodeType::False => Node::truth(),    // !false => true
        NodeType::Not => *child.lft.expect("NOT child"), // !!p => p
        NodeType::Next => {
            // !X p => X !p
            Node::unary(NodeType::Next, not(*child.lft.expect("X child")))
        }
        NodeType::Release | NodeType::Until | NodeType::And | NodeType::Or => {
            // !(p V q) => !p U !q ; !(p U q) => !p V !q
            // !(p && q) => !p || !q ; !(p || q) => !p && !q
            let dual = match ct {
                NodeType::Release => NodeType::Until,
                NodeType::Until => NodeType::Release,
                NodeType::And => NodeType::Or,
                NodeType::Or => NodeType::And,
                _ => unreachable!(),
            };
            let p = *child.lft.expect("binary left");
            let q = *child.rgt.expect("binary right");
            Node::bin(dual, not(p), not(q))
        }
        // Predicate / c_expr: negation stays on the leaf.
        _ => Node::unary(NodeType::Not, child),
    };
    rewrite(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Node;

    fn p() -> Node {
        Node::pred("p")
    }
    fn q() -> Node {
        Node::pred("q")
    }

    #[test]
    fn double_negation() {
        assert_eq!(not(not(p())), p());
    }

    #[test]
    fn negate_truth_values() {
        assert_eq!(not(Node::truth()), Node::falsehood());
        assert_eq!(not(Node::falsehood()), Node::truth());
    }

    #[test]
    fn de_morgan() {
        // !(p && q) => !p || !q
        assert_eq!(
            not(Node::bin(NodeType::And, p(), q())),
            Node::bin(NodeType::Or, not(p()), not(q()))
        );
    }

    #[test]
    fn temporal_dual() {
        // !(p U q) => !p V !q
        assert_eq!(
            not(Node::bin(NodeType::Until, p(), q())),
            Node::bin(NodeType::Release, not(p()), not(q()))
        );
    }

    #[test]
    fn negate_next() {
        // !X p => X !p
        assert_eq!(
            not(Node::unary(NodeType::Next, p())),
            Node::unary(NodeType::Next, not(p()))
        );
    }

    #[test]
    fn predicate_negation_is_a_leaf_not() {
        assert_eq!(not(p()), Node::unary(NodeType::Not, p()));
    }
}
