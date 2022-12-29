fn is_multiple_of_3_or_5(n: u32) -> bool {
    return n % 3 == 0 || n % 5 == 0;
}

fn main() {
    let mut sum = 0;
    for i in 1..1000 {
        if is_multiple_of_3_or_5(i) {
            sum += i;
        }
    }
    println!("Sum: {}", sum);
}
