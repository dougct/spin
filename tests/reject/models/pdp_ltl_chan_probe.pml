chan q = [2] of { byte };
active proctype P() { q!1; q?_ }
ltl c { [] (len(q) <= 2) && <> empty(q) }
