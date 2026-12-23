# Click-through rate
# Keep both counts as integers.
clicks, impressions = 3, 8
rate = clicks / impressions
# Compare whole groups, a fraction and a percentage.
result = [clicks // impressions, rate, 100 * rate]
print(*result)
