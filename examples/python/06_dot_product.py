# Vectors and dot products
def dot(weights, clip):
    # Pair each feature with its own weight.
    assert len(weights) == len(clip)
    return sum(w * x for w, x in zip(weights, clip))

weights = [2, 1]
result = [dot(weights, [3, 1]), dot(weights, [1, 4])]
print(*result)
