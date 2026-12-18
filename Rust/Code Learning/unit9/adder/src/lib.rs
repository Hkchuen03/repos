pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn add_two(left: i32) -> i32 {
    left + 2
}

/*
pub fn greeting(name: &str) -> String {
    String::from("Hello!")
}
    */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn internal() {
        assert_eq!(add_two(40), 42);
    }
/*
    #[test]
    fn greeting_contains_name() {
        let result = greeting("John");
        assert!(
            result.contains("John"),
            "there is no name on the sentence, actually {}",
            result            
        );
    }

    #[test]
    fn another() {
        panic!("let it fail");
    }

*/
}
