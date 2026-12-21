impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut existing_nums: HashMap<i32, i32> = HashMap::with_capacity(nums.len());
        let mut results = vec![0; 2];

        for i in 0..nums.len() {
            let complement = target - nums[i];

            if let Some(&j) = existing_nums.get(&complement) {
                results[0] = j;
                results[1] = i as i32;
                
                return results;
            }

            existing_nums.insert(nums[i], i as i32);
        }

        results
    }
}
