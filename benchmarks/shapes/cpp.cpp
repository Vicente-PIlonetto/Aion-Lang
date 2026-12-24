#include <cstdint>
#include <iostream>
#include <memory>
#include <vector>
struct Shape {
    virtual ~Shape() = default;
    virtual int64_t area() const = 0;
};
struct Square : Shape {
    int64_t side;
    explicit Square(int64_t side) : side(side) {}
    int64_t area() const override { return side * side; }
};
struct Box : Shape {
    int64_t width, height;
    Box(int64_t width, int64_t height) : width(width), height(height) {}
    int64_t area() const override { return width * height; }
};
int main() {
    std::vector<std::unique_ptr<Shape>> shapes;
    int64_t seed = 42;
    for (int64_t i = 0; i < 1000; i++) {
        seed = (seed * 1103515245 + 12345) % 2147483648;
        if (seed / 65536 % 2 == 0) shapes.push_back(std::make_unique<Square>(i % 10));
        else shapes.push_back(std::make_unique<Box>(i % 10, 3));
    }
    int64_t total = 0;
    for (int round = 0; round < 20000; round++)
        for (const auto &shape : shapes) total += shape->area();
    std::cout << total << "\n";
}
