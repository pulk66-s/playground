from typing import List

def solve(nums: List[int]) -> int:
    if nums == []:
        return 0
    sn = sorted(set(nums))
    nums_len = len(sn)
    max_len = 0
    curr_len = 1
    for i in range(1, nums_len):
        if sn[i] == sn[i-1] + 1:
            curr_len += 1
        else:
            if max_len < curr_len:
                max_len = curr_len
            curr_len = 1
    if max_len < curr_len:
        max_len = curr_len
    return max_len

def main():
    print(solve([]))
    print(solve([100, 4, 200, 1, 3, 2]))
    print(solve([0, 3, 7, 2, 5, 8, 4, 6, 0, 1]))
    print(solve([1, 2, 0, 1]))

if __name__ == "__main__":
    main()