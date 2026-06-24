//! Exact pretty-print pins for small models outside the corpus, via the public
//! `spin_pp::pretty_print`. Each expected string is ground truth captured from
//! the C oracle (`spin -pp < model`) and verified to match the port before being
//! committed. These complement the `corpus_pp` ratchet (which compares the whole
//! corpus against captured goldens) with hand-checkable, self-contained cases
//! exercising the `if`/`else`/`do` layout, `mtype`/`chan` declarations, and the
//! oracle's exact spacing (`->`, `[ N ]`, the trailing-space-before-newline quirk
//! in `fi `/`od `/block bodies).

use spin_pp::pretty_print;

fn pp(src: &str) -> String {
    pretty_print(src).expect("pretty_print")
}

#[test]
fn if_else_layout() {
    let out = pp("byte x = 5;\ninit {\n  if\n  :: x > 0 -> x = 2\n  :: else -> x = 3\n  fi\n}\n");
    assert_eq!(
        out,
        "byte x = 5;\ninit\n{\n   if\n   :: x > 0->x = 2\n   :: else\n      ->x = 3\n   fi \n}\n"
    );
}

#[test]
fn mtype_chan_proctype_decls() {
    let out =
        pp("mtype = { a, b, c };\nchan ch = [2] of { mtype };\nactive proctype P() {\n  ch!a\n}\n");
    assert_eq!(
        out,
        "mtype =\n{\n   a, b, c \n}\n;\nchan ch = [ 2 ] of {\n   mtype \n}\n;\nactive proctype P()\n{\n   ch!a \n}\n"
    );
}

#[test]
fn do_loop_layout() {
    let out = pp("init {\n  int i = 0;\n  do\n  :: i < 10 -> i++\n  :: else -> break\n  od\n}\n");
    assert_eq!(
        out,
        "init\n{\n   int i = 0;\n   do\n   :: i < 10->i ++\n   :: else\n      ->break\n   od \n}\n"
    );
}
