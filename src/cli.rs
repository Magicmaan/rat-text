use std::env;

pub struct Cli {
    pub args: Vec<String>,
}

impl Cli {
    pub fn new() -> Self {
        let args: Vec<String> = env::args().collect();
        Self { args }
    }
}

pub mod tests {
    use super::*;

    #[test]
    fn test_cli() {
        let cli = Cli::new();
        assert!(cli.args.len() > 0);
    }
}
