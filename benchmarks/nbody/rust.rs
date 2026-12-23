#[derive(Clone, Copy)]
struct Body { x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64, mass: f64 }
fn body(x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64, mass: f64) -> Body {
    Body { x, y, z, vx, vy, vz, mass }
}
fn advance(bodies: &mut [Body], step: f64) {
    for i in 0..bodies.len() {
        for j in i + 1..bodies.len() {
            let (a, b) = (bodies[i], bodies[j]);
            let (dx, dy, dz) = (a.x - b.x, a.y - b.y, a.z - b.z);
            let square = dx * dx + dy * dy + dz * dz;
            let force = step / (square * square.sqrt());
            bodies[i].vx -= dx * b.mass * force;
            bodies[i].vy -= dy * b.mass * force;
            bodies[i].vz -= dz * b.mass * force;
            bodies[j].vx += dx * a.mass * force;
            bodies[j].vy += dy * a.mass * force;
            bodies[j].vz += dz * a.mass * force;
        }
    }
    for body in bodies {
        body.x += step * body.vx;
        body.y += step * body.vy;
        body.z += step * body.vz;
    }
}
fn main() {
    let mut bodies = vec![
        body(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 40.0),
        body(4.8, -1.1, -0.1, 0.6, 2.8, -0.02, 0.04),
        body(8.3, 4.1, -0.4, -1.0, 1.8, 0.008, 0.01),
        body(12.8, -15.1, -0.2, 1.0, 0.8, -0.01, 0.002),
        body(15.3, -25.9, 0.1, 0.9, 0.5, -0.03, 0.002),
    ];
    for _ in 0..500000 {
        advance(&mut bodies, 0.01);
    }
    println!("{}", (bodies[1].x * 1000000.0) as i64);
}
