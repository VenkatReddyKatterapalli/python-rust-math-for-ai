# Counting with conditions
# Each value represents one view.
seconds = [4, 15, 21, 8, 17]
count = 0
for time in seconds:
    if time >= 15:
        count += 1
result = [count, count / len(seconds)]
print(*result)
