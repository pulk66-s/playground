fn solve(nums: Vec<i32>) -> Vec<i32> {
    let mut result = vec![];
    let mut bits = vec![];

    for num in nums {
        let mut bit_count = 0;
        let mut copy = num;
        while copy > 0 {
            if copy & 1 == 1 {
                bit_count += 1;
            }
            copy >>= 1;
        }
        while bits.len() <= bit_count {
            bits.push(vec![]);
        }
        bits[bit_count].push(num);
    }
    for mut bit in bits {
        bit.sort();
        result.append(&mut bit);
    }
    return result
}

fn main() {
    println!("{:?}", solve(vec![0,1,2,3,4,5,6,7,8]));
    println!("{:?}", solve(vec![1024,512,256,128,64,32,16,8,4,2,1]));
}
