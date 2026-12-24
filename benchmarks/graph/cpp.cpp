#include <cstdint>
#include <iostream>
#include <vector>
int main() {
    const int64_t count = 100000;
    int64_t seed = 42;
    std::vector<std::vector<int64_t>> edges;
    for (int64_t node = 0; node < count; node++) {
        std::vector<int64_t> ends;
        for (int i = 0; i < 5; i++) {
            seed = (seed * 1103515245 + 12345) % 2147483648;
            ends.push_back(seed % count);
        }
        edges.push_back(std::move(ends));
    }
    int64_t total = 0;
    for (int64_t start = 0; start < 10; start++) {
        std::vector<int64_t> distances(count, -1);
        distances[start] = 0;
        std::vector<int64_t> queue{start};
        for (size_t next = 0; next < queue.size(); next++) {
            int64_t node = queue[next];
            for (int64_t end : edges[node]) {
                if (distances[end] < 0) {
                    distances[end] = distances[node] + 1;
                    queue.push_back(end);
                }
            }
        }
        for (int64_t distance : distances) total += distance;
    }
    std::cout << total << "\n";
}
