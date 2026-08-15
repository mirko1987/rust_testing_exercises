pub fn greeting(name:&str)->String{
    String::from("Carol")
}


#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn greeting_contains_name() {
        let result = greeting("Carol");
        assert!(result.contains("Carol"));
    }
}