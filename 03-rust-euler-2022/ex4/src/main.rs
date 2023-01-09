fn find_largest_palindrome() -> u32 {
    let mut x = 999;
    let mut y = 999;
    let mut max = 0;

    while x > 100 && y > 100 {
        let prod = x * y;
        let prod_str = prod.to_string();
        let mut prod_str_rev = prod_str.clone();
        prod_str_rev = prod_str_rev.chars().rev().collect();
        if prod_str == prod_str_rev {
            if prod > max {
                max = prod;
            }
        }
        if x == y {
            x -= 1;
            y = 999;
        } else {
            y -= 1;
        }
    }
    return max;
}

fn main() {
    let res = find_largest_palindrome();
    println!("{}", res);
}
