# Mini project · Evaluating click predictions
from math import exp
rows = [(-2, 0), (-1, 0), (0, 1), (0.5, 0), (1, 1), (2, 1)]
def evaluate(cutoff):
    # Keep the labels of all predicted clicks.
    chosen = [y for z, y in rows if 1 / (1 + exp(-z)) >= cutoff]
    actual = sum(y for z, y in rows)
    assert chosen and actual > 0
    return sum(chosen) / len(chosen), sum(chosen) / actual

result = [*evaluate(0.5), *evaluate(0.7)]
print(*result)
