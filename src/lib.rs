pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .split("\n")
        .filter(|val| val.contains(query))
        .collect()
}

pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .split("\n")
        .filter(|val| val.to_lowercase().contains(&query.to_lowercase()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = r#"
Rust:
safe, fast, productive.
Pick three.
Duct tape.
        "#;

        let got = search(query, contents);
        let want = vec!["safe, fast, productive."];

        assert_eq!(got, want)
    }

    #[test]
    fn case_insensitive() {
        let query = "RUST";
        let contents = r#"
Rust:
safe, fast, productive.
Pick three.
Trust me.
        "#;

        let got = search_case_insensitive(query, contents);
        let want = vec!["Rust:", "Trust me."];

        assert_eq!(got, want)
    }
}
