use std::collections::HashSet;
impl Solution {
    pub fn has_duplicate(nums: Vec<i32>) -> bool {
        let n=nums.len();
        let seen: HashSet<i32> = nums.into_iter().collect();
        seen.len()!=n


    }
}
