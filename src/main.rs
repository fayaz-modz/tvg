mod ir;
mod lsp;
mod registry;
mod render;
mod compiler;
mod layout;
mod spec;
mod ts_types;
mod fonts;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::time::Duration;
use anyhow::Result;
use notify::{RecursiveMode, Watcher, EventKind};
use rquickjs::context::EvalOptions;

#[derive(Parser, Debug)]
#[command(name = "tvg")]
#[command(about = "Typescript Vector Graphics Compiler")]
#[command(arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    #[arg(global = false)]
    file: Option<PathBuf>,

    #[arg(global = false)]
    output: Option<PathBuf>,

    #[arg(short, long, default_value = "2.0", global = true)]
    scale: f32,

    /// Skip downloading Google Fonts (use system/cached fonts only)
    #[arg(long, global = true)]
    no_download: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Watch {
        file: PathBuf,
        output: Option<PathBuf>,
    },
    Lsp,
}

fn compile_file(file: &PathBuf, output: &Option<PathBuf>, download_fonts: bool, scale: f32) -> Result<()> {
    let file_str = file.to_string_lossy().to_string();
    let source = std::fs::read_to_string(file).map_err(|e| anyhow::anyhow!("{}: {}", file_str, e))?;
    let js_code = compiler::parse_to_js(&source, Some(&file_str)).map_err(|e| anyhow::anyhow!("{}: {}", file_str, e))?;

    let prologue = registry::generate_js_prologue();
    let full_js = format!("{}\n\n{}", prologue, js_code);

    std::fs::write("debug.js", &full_js)?;

    let rt = rquickjs::Runtime::new()?;
    let ctx = rquickjs::Context::full(&rt)?;

    let json_string: String = ctx.with(|ctx| -> Result<String, anyhow::Error> {
        // Register console.log/warn/error
        let global = ctx.globals();
        let console = rquickjs::Object::new(ctx.clone())?;
        console.set("log", rquickjs::Function::new(ctx.clone(), |msg: rquickjs::Coerced<String>| -> Result<(), rquickjs::Error> {
            eprintln!("{}", msg.0);
            Ok(())
        })?)?;
        console.set("warn", rquickjs::Function::new(ctx.clone(), |msg: rquickjs::Coerced<String>| -> Result<(), rquickjs::Error> {
            eprintln!("{}", msg.0);
            Ok(())
        })?)?;
        console.set("error", rquickjs::Function::new(ctx.clone(), |msg: rquickjs::Coerced<String>| -> Result<(), rquickjs::Error> {
            eprintln!("{}", msg.0);
            Ok(())
        })?)?;
        global.set("console", console)?;

        let filename = file.to_string_lossy().to_string();
        let mut opts = EvalOptions::default();
        opts.filename = Some(filename.clone());
        let res: rquickjs::Value = match ctx.eval_with_options(full_js, opts) {
            Ok(v) => v,
            Err(e) => {
                let mut msg = String::new();
                let (exc_msg, stack) = match &e {
                    rquickjs::Error::Exception => {
                        let exc = ctx.catch();
                        if let Some(exc) = exc.as_exception() {
                            (exc.message(), exc.stack())
                        } else {
                            (None, None)
                        }
                    }
                    _ => (Some(format!("{:?}", e)), None),
                };

                // Parse the first frame in the stack to extract line:col
                let (err_line, err_col) = stack.as_deref().and_then(|s| {
                    // Find the first "(filename:line:col)" pattern
                    let paren = s.find('(')?;
                    let rest = &s[paren + 1..];
                    let close = rest.find(')')?;
                    let inner = &rest[..close];
                    // inner is like "examples/demo.tvg:124:14"
                    let parts: Vec<&str> = inner.rsplitn(3, ':').collect();
                    // parts = ["14", "124", "examples/demo.tvg"]
                    if parts.len() < 3 { return None; }
                    let col: usize = parts[0].parse().ok()?;
                    let line: usize = parts[1].parse().ok()?;
                    Some((line, col))
                }).unwrap_or((0, 0));

                if let Some(m) = &exc_msg {
                    msg.push_str(&format!("error: {m}"));
                }

                if err_line > 0 {
                    // Read debug.js to find the actual source line via // tvg:N or // tvgsrc:file:N comments
                    let mut src_line = err_line;
                    let mut src_filename = filename.clone();
                    if let Ok(debug_js) = std::fs::read_to_string("debug.js") {
                        let lines: Vec<&str> = debug_js.lines().collect();
                        // Scan backward from error line for the nearest // tvg:N or // tvgsrc:file:N comment
                        for i in (0..err_line).rev() {
                            let l = match lines.get(i) { Some(l) => l, None => break };
                            let trimmed = l.trim_start();
                            if trimmed.starts_with("// tvgsrc:") {
                                let rest = trimmed.trim_start_matches("// tvgsrc:");
                                if let Some(colon) = rest.rfind(':') {
                                    if let Ok(ln) = rest[colon + 1..].trim().parse::<usize>() {
                                        src_line = ln;
                                        src_filename = rest[..colon].to_string();
                                        break;
                                    }
                                }
                            } else if trimmed.starts_with("// tvg:") {
                                let num_str = trimmed.trim_start_matches("// tvg:").trim();
                                if let Ok(ln) = num_str.parse::<usize>() {
                                    src_line = ln;
                                    break;
                                }
                            }
                        }
                    }

                    // Read the actual source file to show the real code, not generated JS
                    let mut shown_line = String::new();
                    if let Ok(src_content) = std::fs::read_to_string(&src_filename) {
                        if let Some(line) = src_content.lines().nth(src_line - 1) {
                            shown_line = line.to_string();
                        }
                    }

                    msg.push_str(&format!("\n  --> {src_filename}:{src_line}:{err_col}\n   |"));
                    if !shown_line.is_empty() {
                        msg.push_str(&format!("\n{:>4} | {shown_line}", src_line));
                    }
                }

                if let Some(s) = &stack {
                    msg.push_str(&format!("\n\nStack:{s}"));
                }

                anyhow::bail!("{}: JS Error:\n{}", file_str, msg);
            }
        };
        let global = ctx.globals();
        let json: rquickjs::Object = global.get("JSON")?;
        let stringify: rquickjs::Function = json.get("stringify")?;
        let s: String = stringify.call((res,))?;
        Ok(s)
    })?;

    let val: serde_json::Value = serde_json::from_str(&json_string)?;
    let mut root_node = registry::lower_tree(&val);

    let mut scene = ir::Scene {
        root: root_node,
        animations: vec![],
    };

    let layout_result = layout::layout(&mut scene);
    root_node = scene.root;

    layout::resolve_line_arrow_positions(&mut root_node, &layout_result.bounds);

    let final_scene = ir::Scene {
        root: root_node,
        animations: vec![],
    };

    let svg_raw = render::svg::render_to_svg(&final_scene, "");

    // Resolve fonts: scan SVG for font families, optionally download Google Fonts
    let (style_block, font_paths) = fonts::ensure_fonts(&svg_raw, download_fonts);
    if !font_paths.is_empty() {
        println!("Using {} cached/downloaded font files", font_paths.len());
    }

    // Re-render with injected font styles
    let svg = render::svg::render_to_svg(&final_scene, &style_block);

    let out_file = output.clone().unwrap_or_else(|| {
        let mut p = file.clone();
        p.set_extension("svg");
        p
    });

    let ext = out_file.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" => {
            render::raster::svg_to_raster(&svg, &out_file, &font_paths, scale)?;
        }
        _ => {
            std::fs::write(&out_file, svg)?;
        }
    }
    println!("Wrote to {:?}  ", out_file);
    let _ = std::process::Command::new("file")
        .arg(&out_file)
        .status();
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Watch { file, output }) => {
            println!("Watching {:?} -> {:?} with scale {}", file, output, cli.scale);
            let download = !cli.no_download;
            let scale = cli.scale;

            // Initial compile
            if let Err(e) = compile_file(file, output, download, scale) {
                eprintln!("Compile error: {}", e);
            }

            let watch_file = file.clone();
            let watch_output = output.clone();
            let target_name = file.file_name().unwrap_or_default().to_os_string();
            let mut watcher = notify::recommended_watcher(
                move |res: notify::Result<notify::Event>| {
                    let Ok(event) = res else { return };
                    let is_target = event.paths.iter().any(|p| p.file_name() == Some(&target_name));
                    if !is_target { return; }
                    match event.kind {
                        EventKind::Create(_) | EventKind::Modify(_) => {
                            std::thread::sleep(Duration::from_millis(300));
                            let mut retries = 10;
                            let result = loop {
                                if watch_file.exists() {
                                    break compile_file(&watch_file, &watch_output, download, scale);
                                }
                                retries -= 1;
                                if retries == 0 { return; }
                                std::thread::sleep(Duration::from_millis(50));
                            };
                            println!("\nFile changed, recompiling...");
                            match result {
                                Ok(()) => println!("Watching {:?} for changes... (Ctrl+C to stop)", watch_file),
                                Err(e) => eprintln!("Compile error: {}", e),
                            }
                        }
                        _ => {}
                    }
                },
            )?;
            // Watch the parent directory to catch atomic saves (rename)
            let dir = file.parent().unwrap_or(std::path::Path::new("."));
            watcher.watch(dir, RecursiveMode::NonRecursive)?;

            // Block forever
            loop {
                std::thread::sleep(Duration::from_secs(60));
            }
        }
        Some(Commands::Lsp) => {
            tokio::runtime::Runtime::new()?.block_on(lsp::run());
        }
        None => {
            if let Some(file) = &cli.file {
                println!("Compiling {:?} -> {:?} with scale {}", file, cli.output, cli.scale);
                compile_file(file, &cli.output, !cli.no_download, cli.scale)?;
            } else {
                use clap::CommandFactory;
                let mut cmd = Cli::command();
                cmd.print_help()?;
                std::process::exit(1);
            }
        }
    }

    Ok(())
}
