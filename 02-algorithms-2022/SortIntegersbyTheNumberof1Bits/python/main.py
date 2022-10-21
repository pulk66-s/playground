from typing import List

def solve(nums: List[int]) -> List[int]:
    bits = []
    for i in nums:
        nbBit = bin(i)[2:].count('1')
        while len(bits) <= nbBit:
            bits.append([])
        bits[nbBit].append(i)
    res = []
    for i in bits:
        res += sorted(i)
    return res

def main():
    print(solve([0,1,2,3,4,5,6,7,8]))
    print(solve([1024,512,256,128,64,32,16,8,4,2,1]))

if __name__ == "__main__":
    main()