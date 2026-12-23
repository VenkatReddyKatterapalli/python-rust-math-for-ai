# Matrix multiplication and batches
# Each inner list describes one clip.
clips = [[3, 1], [1, 4], [2, 2]]
weights, bias = [2, 1], -1
result = [a * weights[0] + h * weights[1] + bias
          for a, h in clips]
print(*result)
