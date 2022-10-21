# RESUME
Given an unsorted array of integers nums, return the length of the longest consecutive elements sequence.
You must write an algorithm that runs in O(n) time.\
1 and 2 are considered consecutive.\
2 and 4 are not consecutive.\
2 and 2 are not consecutive.

## Example 1:

**Input:** nums = [100,4,200,1,3,2]\
**Output:** 4\
**Explanation:** The longest consecutive elements sequence is [1, 2, 3, 4]. Therefore its length is 4.

## Example 2:

**Input:** nums = [0,3,7,2,5,8,4,6,0,1]\
**Output:** 9

# SOLUTION

## Approach: Sorting
The first things that I thought was to take all the elements (without duplicates) and sort them. Then, I would iterate over the sorted array and count the longest consecutive sequence. This approach would take O(nlogn) time, which is not what we want.