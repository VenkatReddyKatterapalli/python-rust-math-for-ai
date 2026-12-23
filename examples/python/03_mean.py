# Functions and the mean
def mean(times):
    # Make the nonempty input requirement explicit.
    assert len(times) > 0
    return sum(times) / len(times)

times = [4, 6, 8, 30]
result = [mean(times[:3]), mean(times)]
print(*result)
