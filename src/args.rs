pub struct Args { pub files: Vec<String> }
pub fn parse(a: &[String]) -> Args { Args { files: a.to_vec() } }
