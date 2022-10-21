#include <iostream>
#include <vector>
#include <sstream>
#include <algorithm>

template <typename T>
std::ostream &operator<<(std::ostream& os, const std::vector<T> &v)
{
    os << "[";
    for (auto i : v)
        os << i << ", ";
    os << "]";
    return os;
}

std::vector<int> solve(const std::vector<int> &nums)
{
    std::vector<int> result = {};
    std::vector<std::vector<int>> bits = {};

    for (int i : nums) {
        int nbBits = 0;
        for (int j = i; j > 0; j >>= 1) {
            if (j & 1) {
                ++nbBits;
            }
        }
        while (bits.size() <= nbBits) {
            bits.push_back({});
        }
        bits[nbBits].push_back(i);
    }
    for (std::vector<int> &v : bits) {
        std::sort(v.begin(), v.end());
        result.insert(result.end(), v.begin(), v.end());
    }
    return result;
}

int main(void)
{
    std::cout << solve({0,1,2,3,4,5,6,7,8}) << std::endl;
    std::cout << solve({1024,512,256,128,64,32,16,8,4,2,1}) << std::endl;
    return (0);
}