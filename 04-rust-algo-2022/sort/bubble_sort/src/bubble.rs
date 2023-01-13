pub fn bubble_sort(mut list: Vec<i32>) -> Vec<i32> {
    let mut changes = true;

    while changes {
        changes = false;
        for i in 0..list.len() - 1 {
            if list[i] > list[i + 1] {
                let tmp = list[i];
                list[i] = list[i + 1];
                list[i + 1] = tmp;
                changes = true;
            }
        }
    }
    return list;
}
