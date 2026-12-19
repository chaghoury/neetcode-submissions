class Solution {
    public boolean hasDuplicate(int[] nums) {
        Set<Integer> alreadySeen = new HashSet<>(nums.length);

        for (int num : nums) {
            boolean distinctNum = alreadySeen.add(num);

            if (!distinctNum) {
                return true;
            }
        }

        return false;
    }
}