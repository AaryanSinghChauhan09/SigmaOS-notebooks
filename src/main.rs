#![forbid(unsafe_code)]
//! sigmaos-notebooks — Notebooks for SigmaOS.
//! Jupyter launcher plus .ipynb analysis via `sigmaos_notebooks`.

use sigmaos_notebooks::{parse_notebook, CellType};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{exit, Command};

const CANDIDATES: &[&str] = &["jupyter", "jupyter-lab", "jupyter-notebook"];

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn pick() -> Option<PathBuf> {
    CANDIDATES.iter().find_map(|c| which(c))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-notebooks <command> [args]");
    eprintln!("commands:");
    eprintln!("  list      candidate applications and install status");
    eprintln!("  launch    launch first available app (args after -- pass through)");
    eprintln!("  status    detection status");
    eprintln!("  info <file.ipynb>     notebook metadata and cell counts");
    eprintln!("  cells <file.ipynb>    list cells with type and line counts");
    eprintln!("  code <file.ipynb>     print concatenated code-cell source");
    eprintln!("  markdown <file.ipynb> print concatenated markdown-cell source");
    exit(2);
}

fn load_notebook(path: &str) -> Result<sigmaos_notebooks::Notebook, String> {
    let text = fs::read_to_string(path)
        .map_err(|e| format!("cannot read {path}: {e}"))?;
    parse_notebook(&text).map_err(|e| e.to_string())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    match args[0].as_str() {
        "list" => {
            for c in CANDIDATES {
                match which(c) {
                    Some(p) => println!("  = {c} ({})", p.display()),
                    None => println!("  - {c}"),
                }
            }
        }
        "status" => match pick() {
            Some(p) => println!("sigmaos-notebooks: ready — {}", p.display()),
            None => {
                eprintln!(
                    "sigmaos-notebooks: no backing application found; install one of: {}",
                    CANDIDATES.join(", ")
                );
                exit(1);
            }
        },
        "launch" => {
            let rest: Vec<String> = args
                .iter()
                .skip_while(|a| a.as_str() != "--")
                .skip(1)
                .cloned()
                .collect();
            match pick() {
                Some(p) => match Command::new(&p).args(&rest).status() {
                    Ok(s) => exit(s.code().unwrap_or(1)),
                    Err(e) => {
                        eprintln!("sigmaos-notebooks: failed to launch {}: {e}", p.display());
                        exit(1);
                    }
                },
                None => {
                    eprintln!("sigmaos-notebooks: no backing application found");
                    exit(1);
                }
            }
        }
        "info" | "cells" | "code" | "markdown" => {
            if args.len() != 2 {
                eprintln!("usage: sigmaos-notebooks {} <file.ipynb>", args[0]);
                exit(2);
            }
            let result = load_notebook(&args[1]).and_then(|nb| {
                match args[0].as_str() {
                    "info" => {
                        let (code, md, raw) = nb.counts();
                        println!("file: {}", args[1]);
                        println!("nbformat: {}.{}", nb.nbformat, nb.nbformat_minor);
                        println!("cells: {} total ({} code, {} markdown, {} raw)", nb.cells.len(), code, md, raw);
                        println!("lines: {}", nb.line_count());
                    }
                    "cells" => {
                        for (i, c) in nb.cells.iter().enumerate() {
                            let kind = match c.cell_type {
                                CellType::Code => "code",
                                CellType::Markdown => "markdown",
                                CellType::Raw => "raw",
                            };
                            println!(
                                "[{}] {}  {} lines{}",
                                i,
                                kind,
                                c.source.lines().count(),
                                c.execution_count
                                    .map(|n| format!("  exec={n}"))
                                    .unwrap_or_default()
                            );
                        }
                    }
                    "code" => print!("{}", nb.code_source()),
                    "markdown" => print!("{}", nb.source_of(CellType::Markdown)),
                    _ => unreachable!(),
                }
                Ok(())
            });
            if let Err(e) = result {
                eprintln!("sigmaos-notebooks: {e}");
                exit(1);
            }
        }
        other => {
            eprintln!("sigmaos-notebooks: unknown command: {other}");
            usage();
        }
    }
}
