impl Solution {
    pub fn get_concatenation(nums: Vec<i32>) -> Vec<i32> {
        // The number of times we want to repeat the original array
        const NUMBER_OF_REPEATS: usize = 2;

        // Create a new vector with the required capacity to hold the concatenated result
        let mut ans: Vec<i32> = vec![0; nums.len() * NUMBER_OF_REPEATS];

        // Fill the new vector by repeating the original array
        for i in 0..NUMBER_OF_REPEATS {
            // Copy the elements of the original array into the new vector
            for j in 0..nums.len() {
                // Calculate the correct index in the new vector and assign the value from the original array
                ans[j + (i * nums.len())] = nums[j];
            }
        }

        // Return the concatenated result
        ans
    }
}
