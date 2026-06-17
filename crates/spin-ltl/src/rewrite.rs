//! Formula rewriting — port of `tl_rewrt.c` and the cache from `tl_cache.c`.
//!
//! [`push_negation`] (with the `Not` helper) pushes negations to the leaves via
//! the De Morgan / temporal dualities; [`rewrite`] is `canonical ∘ right_linked`.
//!
//! The memoization cache ([`in_cache`]/[`cached`]) is essential, not just an
//! optimization: its lookup uses the *order-independent* [`isequal`], so once an
//! AND/OR operand set has been canonicalized, that exact canonical form (and its
//! operand order) is returned for every later occurrence — even one built in a
//! different order. This freezing of "first canonical form wins" is what makes
//! byte-identical output match the oracle on formulas where the same boolean
//! sub-expression recurs (e.g. nested `<->`). The cache is global+stateful in C
//! (reset once per run via `ini_cache`); we mirror that with a thread-local that
//! [`ini_cache`] clears at the start of each translation.

use std::cell::RefCell;

use crate::ast::{Node, NodeType};
use crate::norm::{canonical_node, isequal};

/// One memoized canonicalization: `before` (as first seen) → `after` (its
/// canonical form). `same` records that `before` was already canonical
/// (`after == before`), letting `in_cache` return a structurally-identical query
/// unchanged.
struct CacheEntry {
    before: Node,
    after: Node,
    same: bool,
}

thread_local! {
    static CACHE: RefCell<Vec<CacheEntry>> = const { RefCell::new(Vec::new()) };
}

/// `ini_cache`: clear the canonicalization cache. Must run at the start of every
/// translation so runs are independent.
pub fn ini_cache() {
    CACHE.with(|c| c.borrow_mut().clear());
}

/// `in_cache`: look up `n` by *order-independent* `isequal`. On a hit, return the
/// cached canonical form (or `n` itself when it already matches a canonical
/// entry structurally). This is what freezes the first canonical order.
fn in_cache(n: &Node) -> Option<Node> {
    CACHE.with(|c| {
        for d in c.borrow().iter() {
            if isequal(Some(&d.before), Some(n)) {
                if d.same && d.before == *n {
                    // ismatch: n is structurally identical to a canonical entry.
                    return Some(n.clone());
                }
                return Some(d.after.clone());
            }
        }
        None
    })
}

/// `cached`: canonicalize `n` (via [`canonical_node`]) and memoize it.
fn cached(n: Node) -> Node {
    if let Some(m) = in_cache(&n) {
        return m;
    }
    let before = n.clone();
    let after = canonical_node(n);
    if before == after {
        // ismatch(before, after): the input was already canonical.
        CACHE.with(|c| {
            c.borrow_mut().insert(
                0,
                CacheEntry {
                    before: before.clone(),
                    after: before.clone(),
                    same: true,
                },
            )
        });
        before
    } else {
        let ret = after.clone();
        CACHE.with(|c| {
            c.borrow_mut().insert(
                0,
                CacheEntry {
                    before,
                    after,
                    same: false,
                },
            )
        });
        ret
    }
}

/// The `rewrite(n)` macro from `tl.h`: `canonical(right_linked(n))`.
pub fn rewrite(n: Node) -> Node {
    canonical(right_linked(n))
}

/// Port of `right_linked`: re-associate `AND`/`OR` chains to the right, so
/// `(a && b) && c` becomes `a && (b && c)`, recursively. This gives chains a
/// canonical shape before `canonical`/`Canonical` process them.
pub fn right_linked(mut n: Node) -> Node {
    if n.ntyp == NodeType::And || n.ntyp == NodeType::Or {
        while n.lft.as_ref().map(|l| l.ntyp) == Some(n.ntyp) {
            // tmp = n.lft; n.lft = tmp.rgt; tmp.rgt = n; n = tmp;
            let mut tmp = *n.lft.take().expect("same-type left child");
            n.lft = tmp.rgt.take();
            tmp.rgt = Some(Box::new(n));
            n = tmp;
        }
    }
    n.lft = n.lft.map(|l| Box::new(right_linked(*l)));
    n.rgt = n.rgt.map(|r| Box::new(right_linked(*r)));
    n
}

/// Port of `canonical`: cache lookup first (order-independent), else
/// canonicalize children bottom-up (rgt then lft, as in C) and memoize via
/// [`cached`] (which applies [`canonical_node`], i.e. `Canonical`).
pub fn canonical(mut n: Node) -> Node {
    if let Some(m) = in_cache(&n) {
        return m;
    }
    n.rgt = n.rgt.map(|r| Box::new(canonical(*r)));
    n.lft = n.lft.map(|l| Box::new(canonical(*l)));
    cached(n)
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

    #[test]
    fn not_eventually_is_always_not() {
        // !<>p => []!p : !(true U p) => false V !p
        let eventually_p = Node::bin(NodeType::Until, Node::truth(), p());
        assert_eq!(
            not(eventually_p),
            Node::bin(NodeType::Release, Node::falsehood(), not(p()))
        );
    }

    #[test]
    fn not_always_is_eventually_not() {
        // ![]p => <>!p : !(false V p) => true U !p
        let always_p = Node::bin(NodeType::Release, Node::falsehood(), p());
        assert_eq!(
            not(always_p),
            Node::bin(NodeType::Until, Node::truth(), not(p()))
        );
    }

    #[test]
    fn right_linked_reassociates_to_the_right() {
        // (a && b) && c => a && (b && c)
        let a = Node::pred("a");
        let b = Node::pred("b");
        let c = Node::pred("c");
        let left_leaning = Node::bin(
            NodeType::And,
            Node::bin(NodeType::And, a.clone(), b.clone()),
            c.clone(),
        );
        let right_leaning = Node::bin(NodeType::And, a, Node::bin(NodeType::And, b, c));
        assert_eq!(right_linked(left_leaning), right_leaning);
    }

    #[test]
    fn right_linked_leaves_mixed_chains_alone() {
        // (a && b) || c stays as-is (different outer/inner type).
        let a = Node::pred("a");
        let b = Node::pred("b");
        let c = Node::pred("c");
        let n = Node::bin(NodeType::Or, Node::bin(NodeType::And, a, b), c);
        assert_eq!(right_linked(n.clone()), n);
    }
}
