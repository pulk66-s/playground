Problem:

You have an array of size n.
Example: [1,2,3]

You must return how many moves it takes to have all the numbers of the array equals ([1, 1, 1] but not [1, 1, 2])
You have some rules. You can only add 1 to the numbers, and you can only change n - 1 numbers.

=============================
# NAIVE SOLUTION

Solution for [1, 2, 3]:
[2, 3, 3]
[3, 4, 3]
[4, 4, 4]
You need 3 moves to have all the numbers equals. So the function must return 3.

Other examples:

base: [1, 2, 3, 4, 5, 6, 7]:\
[1, 2, 3, 4, 5, 6, 7]\
[2, 3, 4, 5, 6, 7, 7]\
[3, 4, 5, 6, 7, 8, 7]\
[4, 5, 6, 7, 8, 8, 8]\
[5, 6, 7, 8, 9, 9, 8]\
[6, 7, 8, 9, 10, 9, 9]\
[7, 8, 9, 10, 10, 10, 10]\
[8, 9, 10, 11, 11, 11, 10]\
[9, 10, 11, 12, 12, 11, 11]\
[10, 11, 12, 13, 12, 12, 12]\
[11, 12, 13, 13, 13, 13, 13]\
[12, 13, 14, 14, 14, 14, 13]\
[13, 14, 15, 15, 15, 14, 14]\
[14, 15, 16, 16, 15, 15, 15]\
[15, 16, 16, 17, 16, 16, 16]\
[16, 17, 17, 17, 17, 17, 17]\
[17, 18, 18, 18, 18, 18, 17]\
[18, 19, 19, 19, 19, 18, 18]\
[19, 20, 20, 20, 19, 19, 19]\
[20, 21, 21, 20, 20, 20, 20]\
[21, 22, 21, 21, 21, 21, 21]\
[22, 22, 22, 22, 22, 22, 22]\
21 changes

base: [5, 4, 3, 2, 1]\
[5, 4, 3, 2, 1]\
[5, 5, 4, 3, 2]\
[6, 5, 5, 4, 3]\
[6, 6, 6, 5, 4]\
[7, 7, 6, 6, 5]\
[8, 7, 7, 7, 6]\
[8, 8, 8, 8, 7]\
[9, 9, 9, 8, 8]\
[10, 10, 9, 9, 9]\
[11, 10, 10, 10, 10]\
[11, 11, 11, 11, 11]

Here is the logic:
you take the maximum of the array
If there is only one instance of the maximum, you add 1 to all the other numbers
If there is more than one instance of the maximum, you add 1 to all the numbers and because you must increment n - 1 numbers, you increment the rest of the numbers

Example for [5, 4, 3, 2, 1]:
max = 5
maxCount = 1 // the numbers of times the maximum appears in the array
maxCount == 1 so you add 1 to all the numbers except the maximum
res: [5, 5, 4, 3, 2]

max = 5
maxCount = 2
maxCount > 1 so you add 1 to all the numbers (and you complete by other 1 to the rest of the numbers)
res: [6, 5, 4, 3, 2]

repeat until all the numbers are equals


=============================
# BETTER SOLUTION

The optimized solution is to sort the array and then to add the difference between the first and the last number of the array to the rest of the numbers.

Example for array [5, 4, 3, 2, 1]:
sort the array: [1, 2, 3, 4, 5]
add the difference between the first and the last number of the array to the rest of the numbers
res: [1, 2, 3, 4, 5] + 4 = [5, 6, 7, 8, 5]

repeat:
sort the array: [5, 5, 6, 7, 8]
add the difference between the first and the last number of the array to the rest of the numbers
res: [5, 5, 6, 7, 8] + 3 = [8, 8, 9, 10, 8]

repeat:
sort the array: [8, 8, 8, 9, 10]
add the difference between the first and the last number of the array to the rest of the numbers
res: [8, 8, 8, 9, 10] + 2 = [10, 10, 10, 11, 10]

repeat:
sort the array: [10, 10, 10, 10, 11]
add the difference between the first and the last number of the array to the rest of the numbers
res: [10, 10, 10, 10, 11] + 1 = [11, 11, 11, 11, 11]

=============================
# OPTIMIZE SOLUTION

In the better solution, we took the differences between the starting min and the started max, so we needed to compute the result.
Now we can compute the result directly by calculus

We can notice in the previous solution that first we add 4 to the array, then 3, then 2, then 1.
and the result is the sum of the arithmetic progression 4 + 3 + 2 + 1 = 10.
When we are calculing the difference between the start minimum and the end maximum, we are just making this sum.\
So with this formula we can compute the result directly.
$$\sum_{i=1}^{n-1} i = a_i - k$$
where $n$ is the length of the array, $a_i$ is the element at the index $i$ of the array and $k$ is the minimum of the array.