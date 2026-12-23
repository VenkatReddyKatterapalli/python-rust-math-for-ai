# Derivatives and gradient checks
def loss(w):
    return (14 / 3) * (w - 2)**2

w, h = 1.0, 1e-4
# Compare the formula with a slope measured from two losses.
gradient = (28 / 3) * (w - 2)
estimate = (loss(w + h) - loss(w - h)) / (2 * h)
result = [gradient, estimate]
print(*result)
