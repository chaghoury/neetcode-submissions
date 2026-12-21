class Solution {
    public int[] twoSum(int[] nums, int target) {
        Map<Integer, Integer> existingNums = new HashMap<>();
        int[] results = new int[2];

        for (int i = 0; i < nums.length; i++) {
            int complement = target - nums[i];
            if (existingNums.containsKey(complement)) {
                results[0] = existingNums.get(complement);
                results[1] = i;

                return results;
            }

            existingNums.put(nums[i], i);
        }

        return results;
    }
}
