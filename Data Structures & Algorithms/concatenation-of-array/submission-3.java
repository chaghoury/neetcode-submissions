class Solution {
    private static final Integer NUMBER_OF_REPETITIONS = 2;

    public int[] getConcatenation(int[] nums) {
        int[] ans = new int[nums.length * NUMBER_OF_REPETITIONS];

        for (int i = 0; i < NUMBER_OF_REPETITIONS; i++) {
            for (int j = 0; j < nums.length; j++) {
                ans[j + (i * nums.length)] = nums[j];
            }
        }

        return ans;    
    }
}