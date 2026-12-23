# Cosine similarity and retrieval
from math import sqrt
def dot(a, b):
    return sum(x * y for x, y in zip(a, b))
def cosine(a, b):
    # Check the lengths before dividing.
    scale = sqrt(dot(a, a) * dot(b, b))
    assert scale > 0 and len(a) == len(b)
    return dot(a, b) / scale

q, a, b = [1, 1], [6, 0], [2, 2]
result = [dot(q, a), dot(q, b), cosine(q, a), cosine(q, b)]
print(*result)
