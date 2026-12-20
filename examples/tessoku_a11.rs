// A11 - Binary Search 1
// https://atcoder.jp/contests/tessoku-book/tasks/tessoku_book_k

use proconio::input;

fn main() {
    input! {
        n: usize,
        x: i64,
        a: [i64; n]
    }

    let mut left = 0;
    let mut right = n - 1;

    while left <= right {
        let mid = (right + left) / 2;

        if a[mid] == x {
            println!("{}", mid + 1);
            return
        } else if a[mid] < x {
            left = mid + 1;
        } else {
            right = mid - 1;
        }
    }
}
