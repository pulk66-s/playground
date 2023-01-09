fn get_sum_of_squares(n: i32) -> i32 {
    let mut sum = 0;
    for i in 1..n + 1 {
        sum += i * i;
    }
    sum
}

fn get_square_of_sum(n: i32) -> i32 {
    let mut sum = 0;
    for i in 1..n + 1 {
        sum += i;
    }
    sum * sum
}

fn main() {
    let n = 100;
    let sum_of_squares = get_sum_of_squares(n);
    let square_of_sum = get_square_of_sum(n);
    let difference = square_of_sum - sum_of_squares;
    println!("result: {}", difference);
}
