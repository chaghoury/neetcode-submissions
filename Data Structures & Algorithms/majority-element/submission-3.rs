impl Solution {
    pub fn majority_element(nums: Vec<i32>) -> i32 {
        let mut counter: HashMap<i32, i32> = HashMap::with_capacity(nums.len());

        let mut majority_num = -1;

        for num in &nums {
            let count = counter.entry(*num).or_insert(0);
            *count += 1;

            if *count > (nums.len() / 2) as i32 {
                majority_num = *num;
                break;
            }
        }

        majority_num
    }
}
