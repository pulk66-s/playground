fn find_largest_prime_factor(n: u64) -> u64 {
    let mut i = 2;
    let mut n = n;
    while i * i <= n {
        if n % i == 0 {
            n /= i;
        } else {
            i += 1;
        }
    }
    return n;
}

fn main() {
    let n = 600851475143;
    let res = find_largest_prime_factor(n);
    println!("{}", res);
}
