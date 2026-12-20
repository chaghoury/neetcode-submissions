class Solution {

    private static Map<Character, Integer> toCounterMap(char[] characters) {
        Map<Character, Integer> counter = new HashMap<>();

        for (char character : characters) {
            counter.put(character, counter.getOrDefault(character, 0) + 1);
        }

        return counter;
    }

    public boolean isAnagram(String s, String t) {
        if (s.length() != t.length()) {
            return false;
        }

        Map<Character, Integer> sCounter = toCounterMap(s.toCharArray());
        Map<Character, Integer> tCounter = toCounterMap(t.toCharArray());

        return sCounter.equals(tCounter);
    }
}
