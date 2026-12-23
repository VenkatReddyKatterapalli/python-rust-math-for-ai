# From a score to a probability
from math import exp
def sigmoid(score):
    # Use only small example scores in this direct formula.
    return 1 / (1 + exp(-score))

result = [sigmoid(z) for z in [-2, 0, 2]]
print(*result)
