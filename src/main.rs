use clap::Parser;
use regex::Regex;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

struct MdToHtml {
    title_bold1: Regex,
    title_bold2: Regex,
    title_bold3: Regex,
    bold: Regex,
    italic: Regex,
    code_block: Regex,
    link: Regex,
    reference: Regex,
    list: Regex,
}

impl MdToHtml {
    fn new() -> Self {
        MdToHtml {
            title_bold1: Regex::new(r"(?m)^# (.*?)$").unwrap(),
            title_bold2: Regex::new(r"(?m)^## (.*?)$").unwrap(),
            title_bold3: Regex::new(r"(?m)^### (.*?)$").unwrap(),
            bold: Regex::new(r"\*\*(.*?)\*\*").unwrap(),
            italic: Regex::new(r"\*(.*?)\*").unwrap(),
            code_block: Regex::new(r"(?s)```(.*?)```").unwrap(),
            link: Regex::new(r"\[(.*?)\]\((.*?)\)").unwrap(),
            reference: Regex::new(r"(?m)^>\s+(.+)$").unwrap(),
            list: Regex::new(r"(?m)^\s*[-+*]\s+(.*)$").unwrap(),
        }
    }

    fn render(&self, md: &str) -> String {
        let mut html = md.to_string();

        html = self
            .code_block
            .replace_all(&html, "<pre><code>$1</code></pre>")
            .to_string();

        html = self
            .title_bold1
            .replace_all(&html, "<h1>$1</h1>")
            .to_string();
        html = self
            .title_bold2
            .replace_all(&html, "<h2>$1</h2>")
            .to_string();
        html = self
            .title_bold3
            .replace_all(&html, "<h3>$1</h3>")
            .to_string();

        html = self.bold.replace_all(&html, "<b>$1</b>").to_string();
        html = self.italic.replace_all(&html, "<i>$1</i>").to_string();
        html = self
            .link
            .replace_all(&html, r#"<a href="$2">$1</a>"#)
            .to_string();
        html = self
            .reference
            .replace_all(&html, "<blockquote>$1</blockquote>")
            .to_string();

        html = self.list.replace_all(&html, "<li>$1</li>").to_string();

        html
    }
}

#[derive(Parser)]
struct Cli {
    #[arg(value_name = "MD_FILE_PATH")]
    md_file_path: PathBuf,

    #[arg(value_name = "OUTPUT_HTML_PATH", default_value = "output.html")]
    output_html_path: PathBuf,
}

fn main() {
    let cli = Cli::parse();

    let mut md_file = File::open(&cli.md_file_path).expect("Failed to read Md file..");
    let mut md_content = String::new();
    md_file
        .read_to_string(&mut md_content)
        .expect("Failed to read Md file..");

    let md_to_html = MdToHtml::new();
    let html_content = md_to_html.render(&md_content.as_str());
    std::fs::write(cli.output_html_path, html_content).expect("Failed to write output file..");
}
