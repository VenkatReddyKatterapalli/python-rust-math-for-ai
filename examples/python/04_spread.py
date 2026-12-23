# Variation in watch time
from math import sqrt
def spread(times):
    avg = sum(times) / len(times)
    # Square deviations so opposite signs cannot cancel.
    variance = sum((t - avg)**2 for t in times) / len(times)
    return sqrt(variance)

result = [spread([9, 11]), spread([2, 18])]
print(*result)
