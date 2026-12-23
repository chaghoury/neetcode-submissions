impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        let mut common_prefix = strs[0].clone();

        for str in strs.iter().skip(1) {
            while !common_prefix.is_empty() && !str.starts_with(&common_prefix) {
                common_prefix.pop();
            }
        }

        common_prefix
    }
}
