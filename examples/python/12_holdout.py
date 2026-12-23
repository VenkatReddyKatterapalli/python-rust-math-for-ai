# Testing on unseen clips
test_x, observed = [4, 5], [7, 9]
def mae(predicted):
    assert len(predicted) == len(observed)
    return sum(abs(p-y) for p, y in zip(predicted, observed)) / len(observed)

# Freeze the fitted weight before reading the test errors.
predicted = [1.946*x for x in test_x]
result = [*predicted, mae(predicted), mae([4, 4])]
print(*result)
