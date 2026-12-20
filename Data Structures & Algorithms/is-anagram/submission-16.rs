impl Solution {
    fn to_counter_map(self, s: String) -> HashMap<char, i32> {
        const ALPHABET_SIZE: usize = 26;
        let mut counter = HashMap::with_capacity(ALPHABET_SIZE);

        for c in s.chars() {
            counter
                .entry(c)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }

        counter
    }

    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }

        let s_counter = Self.to_counter_map(s);
        let t_counter = Self.to_counter_map(t);

        let are_equal = s_counter == t_counter;

        are_equal
    }
}