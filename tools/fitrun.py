import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import fit
want = sys.argv[1].split(',') if len(sys.argv) > 1 else None
for f in fit.ALL:
    if want is None or f.__name__ in want: print(f.__name__, '|', f(), flush=True)
