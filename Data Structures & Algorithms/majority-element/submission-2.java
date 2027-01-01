class Solution {

    private static Map<Integer, Integer> toCounterMap(int[] nums) {
        Map<Integer, Integer> counter = new HashMap<>();

        for (int num : nums) {
            counter.put(num, counter.getOrDefault(num, 0) + 1);
        }

        return counter;
    }

    public int majorityElement(int[] nums) {
        int m = nums.length / 2;
        Map<Integer, Integer> counter = toCounterMap(nums);

        for (Map.Entry<Integer, Integer> entry : counter.entrySet()) {
            if (entry.getValue() > m) {
                return entry.getKey();
            }
        }

        return -1;
    }
}