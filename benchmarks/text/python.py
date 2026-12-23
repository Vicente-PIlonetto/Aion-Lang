words = ["red", "green", "blue", "black", "white", "gray", "pink"]
parts = []
for i in range(300000):
    parts.append(f"{words[i % 7]}{i % 1000}")
text = " ".join(parts)
counts = {}
for word in text.split(" "):
    if word in counts:
        counts[word] += 1
    else:
        counts[word] = 1
print(len(text), len(counts), counts["red0"])
