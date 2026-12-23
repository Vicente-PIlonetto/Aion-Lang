package main

import (
	"fmt"
	"math"
)

type body struct{ x, y, z, vx, vy, vz, mass float64 }

func advance(bodies []body, step float64) {
	for i := range bodies {
		for j := i + 1; j < len(bodies); j++ {
			a, b := &bodies[i], &bodies[j]
			dx, dy, dz := a.x-b.x, a.y-b.y, a.z-b.z
			square := float64(dx*dx) + float64(dy*dy) + float64(dz*dz)
			force := step / (square * math.Sqrt(square))
			a.vx -= dx * b.mass * force
			a.vy -= dy * b.mass * force
			a.vz -= dz * b.mass * force
			b.vx += dx * a.mass * force
			b.vy += dy * a.mass * force
			b.vz += dz * a.mass * force
		}
	}
	for i := range bodies {
		a := &bodies[i]
		a.x += step * a.vx
		a.y += step * a.vy
		a.z += step * a.vz
	}
}

func main() {
	bodies := []body{
		{0, 0, 0, 0, 0, 0, 40.0},
		{4.8, -1.1, -0.1, 0.6, 2.8, -0.02, 0.04},
		{8.3, 4.1, -0.4, -1.0, 1.8, 0.008, 0.01},
		{12.8, -15.1, -0.2, 1.0, 0.8, -0.01, 0.002},
		{15.3, -25.9, 0.1, 0.9, 0.5, -0.03, 0.002},
	}
	for n := 0; n < 500000; n++ {
		advance(bodies, 0.01)
	}
	fmt.Println(int64(bodies[1].x * 1000000))
}
