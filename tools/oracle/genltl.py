import sys, random
random.seed(int(sys.argv[1]) if len(sys.argv)>1 else 0)
atoms = ['p','q','r','s']
def gen(depth):
    if depth<=0:
        return random.choice(atoms + ['true','false'])
    k = random.random()
    if k < 0.30:  # atom
        return random.choice(atoms)
    elif k < 0.55:  # unary temporal/neg
        op = random.choice(['[]','<>','X','!'])
        return f'{op}({gen(depth-1)})'
    else:  # binary
        op = random.choice(['U','V','->','<->','&&','||'])
        return f'({gen(depth-1)} {op} {gen(depth-1)})'
n = int(sys.argv[2]) if len(sys.argv)>2 else 200
for _ in range(n):
    print(gen(random.randint(1,4)))
