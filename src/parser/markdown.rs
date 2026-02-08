use markdown::{ParseOptions, mdast::Node, to_mdast};

pub struct MarkdownParser {}

impl MarkdownParser {
    pub fn parse(&self, text: &str) -> Option<Node> {
        let result = to_mdast(text, &ParseOptions::gfm());
        match result {
            Ok(node) => Some(node),
            Err(e) => {
                println!("Error parsing markdown: {}", e);
                None
            }
        }
    }
}

pub mod test {
    use super::*;

    #[test]
    fn test_markdown_parser() {
        let parser = MarkdownParser {};
        let text = "# Hello World\nThis is a *markdown* parser.";
        let ast = parser.parse(text);
        println!("{:#?}", ast);
        assert!(ast.is_some());
    }
}
