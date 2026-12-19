impl Solution {
    pub fn has_duplicate(nums: Vec<i32>) -> bool {
        let mut already_seen = HashSet::with_capacity(nums.len());

        for num in nums {
            let distinct_num = already_seen.insert(num);
            if !distinct_num {
                return true;
            }
        }

        false
    }
}
