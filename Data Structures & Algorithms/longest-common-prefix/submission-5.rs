impl Solution {
    pub fn longest_common_prefix(strs: Vec<String>) -> String {
        let mut common_prefix = strs[0].clone();

        for i in 1..strs.len() {
            while !common_prefix.is_empty() && !strs[i].starts_with(&common_prefix) {
                common_prefix = common_prefix[..common_prefix.len() - 1].into();
            }
        }

        common_prefix
    }
}
