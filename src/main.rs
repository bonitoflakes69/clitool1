use clap::Parser;
use maud::{DOCTYPE, Markup, html};
use pulldown_cmark::{Options, Parser as MarkdownParser, html};
use std::{fs, path::PathBuf};
#[derive(Parser, Debug)]
struct args {
    // INPUT MARKDOWN FILE PATH
    #[arg(long, short)] // short = -n , long = --name "name"
    input: PathBuf,
    // OUTPUT MARKDOWN FILE PATH
    #[arg(long, short)]
    output: Option<PathBuf>,
}

fn render_html_page(content: &str) -> Markup {
    html! {
        (DOCTYPE)
        html
        {
            head
            {
                meta charset = "utf-8"
                title {"Markdown to HTML output"}
            }
            body
            {
                (maud::PreEscaped(content.to_string()))
            }

        }
    }
}
fn main() {
    let Args = args::parse();
    let markdown_input: String =
        fs::read_to_string(&Args.input).expect("Failed to read input file");
    let mut options: Options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);

    let parser = MarkdownParser::new_ext(&markdown_input, options);

    let mut html_output: String = String::new();
    html::push_html(&mut html_output, parser);

    let full_html_output = render_html_page(&html_output).into_string();

    match &Args.output {
        Some(path) => fs::write(path, full_html_output).expect("Failed to write output file"),
        None => println!("{}", full_html_output),
    }
}
