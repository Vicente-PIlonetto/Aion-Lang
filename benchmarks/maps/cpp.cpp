#include <cstdint>
#include <iostream>
#include <unordered_map>
int main() {
    std::unordered_map<int64_t, int64_t> counts;
    int64_t seed = 42;
    for (int i = 0; i < 1000000; i++) {
        seed = (seed * 1103515245 + 12345) % 2147483648;
        counts[seed % 200000]++;
    }
    int64_t most = 0;
    for (const auto &[key, count] : counts) most = count > most ? count : most;
    std::cout << counts.size() << " " << most << "\n";
}
