//! Equality, canonical string form, and AND/OR canonicalization.
//!
//! Ports the parts of `tl_cache.c` and `tl_rewrt.c` that the tableau relies on:
//!   * [`isequal`] — spin's structural equality (null acts as `true`; AND/OR
//!     compare order-independently via `sameform`/`sametrees`).
//!   * [`do_dump`] — the prefix-string canonical form (`DoDump`/`sdump`), used
//!     to dedup graph nodes.
//!   * [`canonical_node`] — `Canonical`: flatten an AND/OR, sort operands by
//!     their `do_dump` string, dedup, and apply truth/absorption simplifications.
//!   * [`anywhere`] — search for a subterm within AND/OR structure.
//!
//! The `tl_cache.c` memoization cache is intentionally omitted: it returns the
//! same value `Canonical` would compute, so it affects speed, not output.

use crate::ast::{Node, NodeType};

/// `sdump` (tl_trans.c): append the prefix-form of `n` to `out`.
fn sdump(n: &Node, out: &mut String) {
    match n.ntyp {
        NodeType::Pred => out.push_str(n.sym.as_deref().unwrap_or("")),
        NodeType::Until => {
            out.push('U');
            sdump(n.right(), out);
            sdump(n.left(), out);
        }
        NodeType::Release => {
            out.push('V');
            sdump(n.right(), out);
            sdump(n.left(), out);
        }
        NodeType::Or => {
            out.push('|');
            sdump(n.right(), out);
            sdump(n.left(), out);
        }
        NodeType::And => {
            out.push('&');
            sdump(n.right(), out);
            sdump(n.left(), out);
        }
        NodeType::Next => {
            out.push('X');
            sdump(n.left(), out);
        }
        NodeType::Cexpr => {
            out.push_str("c_expr {");
            sdump(n.left(), out);
            out.push('}');
        }
        NodeType::Not => {
            out.push('!');
            sdump(n.left(), out);
        }
        NodeType::True => out.push('T'),
        NodeType::False => out.push('F'),
        _ => out.push('?'),
    }
}

/// `DoDump` (tl_trans.c): the canonical string of a node. For a predicate this
/// is just its name; otherwise the `sdump` prefix form.
pub fn do_dump(n: &Node) -> String {
    if n.ntyp == NodeType::Pred {
        return n.sym.clone().unwrap_or_default();
    }
    let mut s = String::new();
    sdump(n, &mut s);
    s
}

/// `do_dump` for an optional node; `None` (a null obligation) dumps as the empty
/// string (matching C's `oldstring`/`nxtstring` being null for an empty list).
pub fn do_dump_opt(n: Option<&Node>) -> String {
    match n {
        Some(n) => do_dump(n),
        None => String::new(),
    }
}

/// `sameform` (tl_cache.c): a stronger equality that compares AND/OR trees
/// order-independently.
fn sameform(a: Option<&Node>, b: Option<&Node>) -> bool {
    match (a, b) {
        (None, None) => true,
        (None, _) | (_, None) => false,
        (Some(a), Some(b)) => {
            if a.ntyp != b.ntyp {
                return false;
            }
            if a.sym.is_some() && b.sym.is_some() && a.sym != b.sym {
                return false;
            }
            match a.ntyp {
                NodeType::True | NodeType::False => true,
                NodeType::Pred => a.sym == b.sym,
                NodeType::Not | NodeType::Next | NodeType::Cexpr => {
                    sameform(a.lft.as_deref(), b.lft.as_deref())
                }
                NodeType::Until | NodeType::Release => {
                    sameform(a.lft.as_deref(), b.lft.as_deref())
                        && sameform(a.rgt.as_deref(), b.rgt.as_deref())
                }
                NodeType::And | NodeType::Or => sametrees(a.ntyp, a, b),
                _ => false,
            }
        }
    }
}

/// `sametrees` (tl_cache.c): both AND/OR trees match as sets of leaves.
fn sametrees(ntyp: NodeType, a: &Node, b: &Node) -> bool {
    all_lfts(ntyp, Some(a), Some(b)) && all_lfts(ntyp, Some(b), Some(a))
}

/// `all_lfts` (tl_cache.c).
fn all_lfts(ntyp: NodeType, from: Option<&Node>, in_: Option<&Node>) -> bool {
    let Some(from) = from else {
        return true;
    };
    if from.ntyp != ntyp {
        return one_lft(ntyp, Some(from), in_);
    }
    if !one_lft(ntyp, from.lft.as_deref(), in_) {
        return false;
    }
    all_lfts(ntyp, from.rgt.as_deref(), in_)
}

/// `one_lft` (tl_cache.c).
fn one_lft(ntyp: NodeType, x: Option<&Node>, in_: Option<&Node>) -> bool {
    let Some(x) = x else {
        return true;
    };
    let Some(in_) = in_ else {
        return false;
    };
    if sameform(Some(x), Some(in_)) {
        return true;
    }
    if in_.ntyp != ntyp {
        return false;
    }
    if one_lft(ntyp, Some(x), in_.lft.as_deref()) {
        return true;
    }
    one_lft(ntyp, Some(x), in_.rgt.as_deref())
}

/// `isequal` (tl_cache.c): structural equality where a missing node behaves like
/// `true`, and AND/OR compare order-independently.
pub fn isequal(a: Option<&Node>, b: Option<&Node>) -> bool {
    match (a, b) {
        (None, None) => true,
        (None, Some(b)) => b.ntyp == NodeType::True,
        (Some(a), None) => a.ntyp == NodeType::True,
        (Some(a), Some(b)) => {
            if a.ntyp != b.ntyp {
                return false;
            }
            if a.sym.is_some() && b.sym.is_some() && a.sym != b.sym {
                return false;
            }
            if isequal(a.lft.as_deref(), b.lft.as_deref())
                && isequal(a.rgt.as_deref(), b.rgt.as_deref())
            {
                return true;
            }
            sameform(Some(a), Some(b))
        }
    }
}

/// `any_term` (tl_cache.c): is `srch` an AND-conjunct (or the whole) of `in_`?
fn any_term(srch: &Node, in_: Option<&Node>) -> bool {
    let Some(in_) = in_ else {
        return false;
    };
    if in_.ntyp == NodeType::And {
        return any_term(srch, in_.lft.as_deref()) || any_term(srch, in_.rgt.as_deref());
    }
    isequal(Some(in_), Some(srch))
}

/// `any_and` (tl_cache.c).
fn any_and(srch: &Node, in_: Option<&Node>) -> bool {
    let Some(_) = in_ else {
        return false;
    };
    if srch.ntyp == NodeType::And {
        return any_and(srch.left(), in_) && any_and(srch.right(), in_);
    }
    any_term(srch, in_)
}

/// `any_lor` (tl_cache.c): is `srch` an OR-disjunct (or the whole) of `in_`?
fn any_lor(srch: &Node, in_: Option<&Node>) -> bool {
    let Some(in_) = in_ else {
        return false;
    };
    if in_.ntyp == NodeType::Or {
        return any_lor(srch, in_.lft.as_deref()) || any_lor(srch, in_.rgt.as_deref());
    }
    isequal(Some(in_), Some(srch))
}

/// `anywhere(tok, srch, in)` (tl_cache.c): search for `srch` within `in_`'s
/// AND (`tok = And`) / OR (`tok = Or`) structure, or as a plain term (other).
pub fn anywhere(tok: NodeType, srch: &Node, in_: Option<&Node>) -> bool {
    match tok {
        NodeType::And => any_and(srch, in_),
        NodeType::Or => any_lor(srch, in_),
        _ => any_term(srch, in_),
    }
}

/// Collect the operands of a right-linked `tok` chain (flatten nested `tok`).
fn collect(tok: NodeType, n: Node, out: &mut Vec<Node>) {
    if n.ntyp == tok {
        let (l, r) = (*n.lft.expect("chain lft"), *n.rgt.expect("chain rgt"));
        collect(tok, l, out);
        collect(tok, r, out);
    } else {
        out.push(n);
    }
}

/// Rebuild a right-linked `tok` chain from operands (in order).
fn rebuild(tok: NodeType, mut ops: Vec<Node>) -> Node {
    let last = ops.pop().expect("non-empty");
    let mut acc = last;
    while let Some(op) = ops.pop() {
        acc = Node::bin(tok, op, acc);
    }
    acc
}

/// `Canonical` (tl_rewrt.c): if `n` is an AND/OR, flatten it, sort operands by
/// their `do_dump` string, dedup, drop truth-identities, and apply absorption
/// (`a && (a||b) == a`, `a || (a&&b) == a`). Otherwise return `n` unchanged.
pub fn canonical_node(n: Node) -> Node {
    let tok = n.ntyp;
    if tok != NodeType::And && tok != NodeType::Or {
        return n;
    }

    // addcan: flatten + sort-by-DoDump + dedup.
    let mut ops = Vec::new();
    collect(tok, n, &mut ops);
    ops.sort_by_cached_key(do_dump);
    ops.dedup_by(|a, b| do_dump(a) == do_dump(b));

    let (true_t, false_t) = (NodeType::True, NodeType::False);
    let mut dflt: Option<Node> = None;
    let mut marked = vec![false; ops.len()];

    if tok == NodeType::And {
        for (i, op) in ops.iter().enumerate() {
            if op.ntyp == true_t {
                marked[i] = true;
                dflt = Some(Node::truth()); // && true is the identity
            } else if op.ntyp == false_t {
                return Node::falsehood(); // && false == false
            }
        }
    } else {
        for (i, op) in ops.iter().enumerate() {
            if op.ntyp == false_t {
                marked[i] = true;
                dflt = Some(Node::falsehood()); // || false is the identity
            } else if op.ntyp == true_t {
                return Node::truth(); // || true == true
            }
        }
    }

    // Pairwise: drop duplicates (isequal) and absorbed operands.
    let absorb = if tok == NodeType::And {
        NodeType::Or
    } else {
        NodeType::And
    };
    for m in 0..ops.len() {
        if marked[m] {
            continue;
        }
        for p in 0..ops.len() {
            if p == m || marked[p] || marked[m] {
                continue;
            }
            if isequal(Some(&ops[m]), Some(&ops[p])) || anywhere(absorb, &ops[m], Some(&ops[p])) {
                marked[p] = true;
            }
        }
    }

    let kept: Vec<Node> = ops
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !marked[*i])
        .map(|(_, n)| n)
        .collect();

    if kept.is_empty() {
        return dflt.expect("Canonical: empty with no default");
    }
    rebuild(tok, kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Node;

    fn pred(s: &str) -> Node {
        Node::pred(s)
    }

    #[test]
    fn isequal_null_is_true() {
        assert!(isequal(None, Some(&Node::truth())));
        assert!(isequal(Some(&Node::truth()), None));
        assert!(!isequal(None, Some(&pred("p"))));
    }

    #[test]
    fn isequal_and_is_order_independent() {
        let ab = Node::bin(NodeType::And, pred("a"), pred("b"));
        let ba = Node::bin(NodeType::And, pred("b"), pred("a"));
        assert!(isequal(Some(&ab), Some(&ba)));
    }

    #[test]
    fn do_dump_prefix_form() {
        // U with rgt then lft: "U" + dump(rgt=q) + dump(lft=p)
        let u = Node::bin(NodeType::Until, pred("p"), pred("q"));
        assert_eq!(do_dump(&u), "Uqp");
        assert_eq!(do_dump(&pred("foo")), "foo");
        assert_eq!(do_dump(&Node::unary(NodeType::Not, pred("p"))), "!p");
    }

    #[test]
    fn canonical_sorts_and_dedups_and() {
        // b && a && a  =>  a && b  (sorted, deduped)
        let n = Node::bin(
            NodeType::And,
            pred("b"),
            Node::bin(NodeType::And, pred("a"), pred("a")),
        );
        let c = canonical_node(n);
        assert_eq!(c, Node::bin(NodeType::And, pred("a"), pred("b")));
    }

    #[test]
    fn canonical_and_false_is_false() {
        let n = Node::bin(NodeType::And, pred("a"), Node::falsehood());
        assert_eq!(canonical_node(n), Node::falsehood());
    }

    #[test]
    fn canonical_or_absorption() {
        // a || (a && b) == a
        let n = Node::bin(
            NodeType::Or,
            pred("a"),
            Node::bin(NodeType::And, pred("a"), pred("b")),
        );
        assert_eq!(canonical_node(n), pred("a"));
    }

    #[test]
    fn canonical_and_absorption() {
        // a && (a || b) == a
        let n = Node::bin(
            NodeType::And,
            pred("a"),
            Node::bin(NodeType::Or, pred("a"), pred("b")),
        );
        assert_eq!(canonical_node(n), pred("a"));
    }
}
