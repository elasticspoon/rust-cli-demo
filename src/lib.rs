pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .split("\n")
        .filter(|val| val.contains(query))
        .map(|val| val.trim())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_result() {
        let query = "duct";
        let contents = r#"
            Rust:
            safe, fast, productive.
            Pick three.
        "#;

        let got = search(query, contents);
        let want = vec!["safe, fast, productive."];

        assert_eq!(got, want)
    }
}
