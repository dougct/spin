byte g;
active proctype P() { goto Inside; atomic { Inside: g = 1; g = 2 } }
