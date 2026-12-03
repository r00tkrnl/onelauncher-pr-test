pub fn greet(name: &str) -> String {
    format!("hello {name}")
}

pub fn shout(name: &str) -> String {
    format!("HELLO {}!", name.to_uppercase())
}

#[cfg(test)]
mod tests {
    use super::{greet, shout};

    #[test]
    fn greets() {
        assert_eq!(greet("world"), "hello world");
    }

    #[test]
    fn shouts() {
        assert_eq!(shout("world"), "HELLO WORLD!");
    }
}
