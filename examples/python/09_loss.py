# Linear regression and squared error
rows = [(1, 2), (2, 4), (3, 6)]
def mse(w, data):
    # Large errors receive a larger penalty after squaring.
    return sum((w*x - y)**2 for x, y in data) / len(data)

result = [mse(w, rows) for w in [1, 2, 3]]
print(*result)
