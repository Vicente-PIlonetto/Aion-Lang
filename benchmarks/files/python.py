import os

lines = [str(i * 7 % 100003) for i in range(300000)]
with open("numbers.txt", "w") as file:
    file.write("\n".join(lines))
total = 0
with open("numbers.txt") as file:
    for line in file:
        total += int(line)
os.remove("numbers.txt")
print(total)
