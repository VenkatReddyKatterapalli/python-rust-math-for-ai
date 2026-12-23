# Conditional probability
# "both" counts impressions that came from returning viewers and got a click.
impressions, returning, clicks, both = 10, 4, 5, 3
assert 0 < both <= min(returning, clicks)
result = [clicks / impressions, both / returning, both / clicks]
print(*result)
