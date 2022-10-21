#include <iostream>
#include <vector>
#include <algorithm>

int solve(std::vector<int> nums)
{
    if (nums.size() == 0)
        return 0;
    std::sort(nums.begin(), nums.end());
    nums.erase(std::unique(nums.begin(), nums.end()), nums.end());
    int nums_len = nums.size();
    int max_len = 0;
    int curr_len = 1;
    for (int i = 1; i < nums_len; i++) {
        if (nums[i] == nums[i - 1] + 1) {
            curr_len += 1;
        } else {
            if (max_len < curr_len)
                max_len = curr_len;
            curr_len = 1;
        }
    }
    if (max_len < curr_len)
        max_len = curr_len;
    return max_len;
}

int main()
{
    std::cout << solve({}) << std::endl;
    std::cout << solve({100, 4, 200, 1, 3, 2}) << std::endl;
    std::cout << solve({0, 3, 7, 2, 5, 8, 4, 6, 0, 1}) << std::endl;
    std::cout << solve({1, 2, 0, 1}) << std::endl;
    return 0;
}
