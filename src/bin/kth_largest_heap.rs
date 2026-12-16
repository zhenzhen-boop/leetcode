// RustでHeapを使うには、std::collectionsの中にあるBinaryHeapを使う
use std::collections::BinaryHeap;
// これはBinaryHeapが通常は最大ヒープなのに対して最小ヒープを実装するために用いる。
use core::cmp::Reverse;

struct KthLargest {
    k: usize,
    heap: BinaryHeap<Reverse<i32>>,
}

impl KthLargest {
    fn new(k: i32, nums: Vec<i32>) -> Self {
        // ただSelfとしただけでは変数を定義したことにはならない。
        // Self型の変数を明示しなくちゃいけない。
        let mut result = Self {
            k: k as usize, // k番目のものを取り出すとしている。
            heap: BinaryHeap::new(),
        };
        for num in nums {
            result.heap.push(Reverse(num));
        }
        while result.heap.len() > result.k {
            result.heap.pop();
        }
        return result;
    }

    fn add(&mut self, val: i32) -> i32 {
        // heapに値をpush
        self.heap.push(Reverse(val));

        // もしheapの長さがself.kより長ければ、heapのrootノードをさよなら
        if self.heap.len() > self.k {
            self.heap.pop();
        }

        return self.heap.peek().unwrap().0;
    }
}

struct Solution {}

impl Solution {
    fn main(nums: Vec<i32>, val: i32) -> i32 {
        let answer = KthLargest::add(&mut KthLargest::new(3, nums), val);
        return answer;
    }
}

fn main() {
    println!("{:?}", Solution::main([9, 8, 6, 5, 4, 3, 2, 1].to_vec(), 7))
}
