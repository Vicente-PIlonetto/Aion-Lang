from math import sqrt


class Body:
    __slots__ = ("x", "y", "z", "vx", "vy", "vz", "mass")

    def __init__(self, *values):
        self.x, self.y, self.z, self.vx, self.vy, self.vz, self.mass = values


def advance(bodies, step):
    for i in range(len(bodies)):
        for j in range(i + 1, len(bodies)):
            a, b = bodies[i], bodies[j]
            dx, dy, dz = a.x - b.x, a.y - b.y, a.z - b.z
            square = dx * dx + dy * dy + dz * dz
            force = step / (square * sqrt(square))
            a.vx -= dx * b.mass * force
            a.vy -= dy * b.mass * force
            a.vz -= dz * b.mass * force
            b.vx += dx * a.mass * force
            b.vy += dy * a.mass * force
            b.vz += dz * a.mass * force
    for a in bodies:
        a.x += step * a.vx
        a.y += step * a.vy
        a.z += step * a.vz


bodies = [
    Body(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 40.0),
    Body(4.8, -1.1, -0.1, 0.6, 2.8, -0.02, 0.04),
    Body(8.3, 4.1, -0.4, -1.0, 1.8, 0.008, 0.01),
    Body(12.8, -15.1, -0.2, 1.0, 0.8, -0.01, 0.002),
    Body(15.3, -25.9, 0.1, 0.9, 0.5, -0.03, 0.002),
]
for _ in range(500000):
    advance(bodies, 0.01)
print(int(bodies[1].x * 1000000))
