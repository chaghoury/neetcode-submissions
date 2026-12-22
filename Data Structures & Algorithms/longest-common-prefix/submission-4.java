class Solution {
    public String longestCommonPrefix(String[] strs) {
        String commonPrefix = strs[0];

        for (int i = 1; i < strs.length; i++) {
            if (commonPrefix.isEmpty()) {
                return "";
            }

            while (!commonPrefix.isEmpty() && !strs[i].startsWith(commonPrefix)) {
                commonPrefix = commonPrefix.substring(0, commonPrefix.length() - 1);
            }
        }

        return commonPrefix;
    }
}