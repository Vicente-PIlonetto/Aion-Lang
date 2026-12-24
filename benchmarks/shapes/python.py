class Shape:
    def area(self):
        return 0


class Square(Shape):
    def __init__(self, side):
        self.side = side

    def area(self):
        return self.side * self.side


class Box(Shape):
    def __init__(self, width, height):
        self.width = width
        self.height = height

    def area(self):
        return self.width * self.height


shapes = []
seed = 42
for i in range(1000):
    seed = (seed * 1103515245 + 12345) % 2147483648
    shapes.append(Square(i % 10) if seed // 65536 % 2 == 0 else Box(i % 10, 3))
total = 0
for round in range(20000):
    for shape in shapes:
        total += shape.area()
print(total)
