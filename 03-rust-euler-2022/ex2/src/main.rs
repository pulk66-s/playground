fn gen_fibonacci(max: u32) -> Vec<u32> {
    let mut fib = vec![1, 2];
    while fib[fib.len() - 1] < max {
        let next = fib[fib.len() - 1] + fib[fib.len() - 2];
        fib.push(next);
    }
    return fib;
}

fn main() {
    let list = gen_fibonacci(4000000);
    let mut sum = 0;
    for i in list {
        if i % 2 == 0 {
            sum += i;
        }
    }
    println!("{}", sum);
}
