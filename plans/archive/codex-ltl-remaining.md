# Remaining 4 fuzz failures (current state: 596/600). Reach 600/600.
# Run: bash tools/oracle/ltl_fuzz.sh 200 1 2 3   (keep cargo test -p spin-ltl green, clippy clean)
# The faithful addcan (norm.rs) and right_linked (translate.rs mk_red/mk_grn/has_clause) fixes are already in.

## Failure 1: ([](s) -> ((X(q) && (p -> false)) <-> q))
  classification: ISOMORPHIC (state-numbering only)

## Failure 2: (((<>(q) <-> (q V true)) -> ((s || true) -> <>(true))) || q)
  classification: ISOMORPHIC (state-numbering only)

## Failure 3: (<>(((s && q) || [](s))) || ((r <-> q) -> (p -> X(false))))
  classification: ISOMORPHIC (state-numbering only)

## Failure 4: ((((false U r) V (true V p)) -> []((r && q))) V (<>((true V q)) || X((r && q))))
  classification: STRUCTURALLY DIFFERENT

