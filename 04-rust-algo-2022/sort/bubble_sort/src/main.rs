mod bubble;
use bubble::bubble_sort;

fn main() {
    let mut l = vec![4, 2, 3, 1];
    l = bubble_sort(l);
    println!("{:?}", l);
}
