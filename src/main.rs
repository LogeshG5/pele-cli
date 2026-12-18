use anyhow::{Context, Result};
use clap::Parser;
use rquickjs::{Context as JsContext, Function, Object, Runtime};
use std::fs;
use std::path::PathBuf;

/// Embed Pele's UMD bundle directly into the binary
const PELE_JS: &str = include_str!("../assets/pele.global.js");

/// Render Mermaid diagrams to SVG using obsidianmd/pele
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Path to the input Mermaid (.mmd) file
    #[arg(short, long)]
    input: PathBuf,

    /// Path to the output SVG (.svg) file
    #[arg(short, long)]
    output: PathBuf,

    /// Optional path to a custom CSS file to embed in the SVG
    #[arg(short, long)]
    css: Option<PathBuf>,
}

fn render_mermaid_with_pele(mermaid_src: &str) -> Result<String> {
    let rt = Runtime::new().context("Failed to create QuickJS runtime")?;
    let ctx = JsContext::full(&rt).context("Failed to create QuickJS context")?;

    ctx.with(|ctx| {
        // Load Pele into the global scope (`globalThis.pele`)
        ctx.eval::<(), _>(PELE_JS)
            .context("Failed to evaluate pele.global.js")?;

        let globals = ctx.globals();
        let pele: Object = globals
            .get("pele")
            .context("`pele` global object not found")?;
        let render_fn: Function = pele
            .get("render")
            .context("`pele.render` function not found")?;

        // Call `pele.render(mermaid_src)` -> returns `{ svg: "..." }`
        let result: Object = render_fn
            .call((mermaid_src,))
            .context("Failed to execute pele.render()")?;

        let svg: String = result
            .get("svg")
            .context("`svg` property missing from pele.render() result")?;

        Ok(svg)
    })
}

fn inject_css(svg: &str, css: &str) -> String {
    if let Some(pos) = svg.find('>') {
        let (head, tail) = svg.split_at(pos + 1);
        format!("{head}\n<style>\n{css}\n</style>{tail}")
    } else {
        svg.to_string()
    }
}

fn main() -> Result<()> {
    let args = Args::parse();

    let mermaid_input = fs::read_to_string(&args.input)
        .with_context(|| format!("Failed to read input file: {}", args.input.display()))?;

    let mut svg_output = render_mermaid_with_pele(&mermaid_input)?;

    if let Some(css_path) = &args.css {
        let css = fs::read_to_string(css_path)
            .with_context(|| format!("Failed to read CSS file: {}", css_path.display()))?;
        svg_output = inject_css(&svg_output, &css);
    }

    if let Some(parent) = args.output.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).with_context(|| {
                format!("Failed to create output directory: {}", parent.display())
            })?;
        }
    }

    fs::write(&args.output, svg_output)
        .with_context(|| format!("Failed to write output file: {}", args.output.display()))?;

    println!(
        "Rendered {} -> {}",
        args.input.display(),
        args.output.display()
    );

    Ok(())
}
