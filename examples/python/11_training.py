# Training with gradient descent
rows = [(1, 2), (2, 4), (3, 6)]
w, rate = 0.0, 0.075
result = []
for _ in range(3):
    # Average the contributions to the gradient.
    gradient = 2 * sum(x*(w*x - y) for x, y in rows) / len(rows)
    w -= rate * gradient
    result.append(w)
print(*result)
