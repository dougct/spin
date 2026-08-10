chan q = [1] of { byte };
active proctype P() { q!1 }
never { do :: q!1 od }
