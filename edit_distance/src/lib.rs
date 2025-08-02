
pub fn edit_distance(source: &str, target: &str) -> usize {

    let len1 = source.len();
    let len2 = target.len();

    let mut dp = vec![vec![0; len2 + 1]; len1 + 1];

    for i in 0..=len1 {
        dp[i][0] = i;
    }
    for j in 0..=len2 {
        dp[0][j] = j;
    }

    for (i, c1) in source.chars().enumerate() {
        for (j, c2) in target.chars().enumerate() {
            let cost = if c1 == c2 { 0 } else { 1 };
            dp[i + 1][j + 1] = std::cmp::min(
                std::cmp::min(
                    dp[i][j + 1] + 1, 
                    dp[i + 1][j] + 1  
                ),
                dp[i][j] + cost 
            );
        }
    }
    dp[len1][len2]
}

 